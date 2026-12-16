//! One thread for every analysis of pe-content (the reading pane's folds, the list's snippets, what an agent reads).
//!
//! pe-content matches each line against well over a hundred patterns, many of them a run of up to 200 of any
//! character followed by a word, which the regex engine matches with a lazily built automaton that it keeps for each
//! pattern and for each thread that used it, as long as the program runs. Run from the workers of every account at
//! once, as snippets are while mail is downloaded, that came to some 60 MB a thread, kept. On one thread the
//! automata are built once. The callers wait for their turn, a few milliseconds a message.
//!
//! Someone waits for the reading pane, nobody for a snippet, so the thread has two lanes: a job of [`Lane::Now`]
//! goes before every snippet queued while mail downloads, and waits for at most the one being worked out.

use std::collections::VecDeque;
use std::sync::mpsc::sync_channel;
use std::sync::{Condvar, Mutex, MutexGuard};

type Job = Box<dyn FnOnce() + Send>;

/// Which jobs go first
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Lane {
    /// Someone waits for it: the reading pane, an agent
    Now,
    /// Work in the background: snippets
    Later,
}

#[derive(Default)]
struct Queue {
    now: VecDeque<Job>,
    later: VecDeque<Job>,
    /// None before the thread is started, false when it could not be
    started: Option<bool>,
}

impl Queue {
    fn next(&mut self) -> Option<Job> {
        self.now.pop_front().or_else(|| self.later.pop_front())
    }
}

static QUEUE: Mutex<Queue> = Mutex::new(Queue {
    now: VecDeque::new(),
    later: VecDeque::new(),
    started: None,
});
static READY: Condvar = Condvar::new();

fn queue() -> MutexGuard<'static, Queue> {
    QUEUE.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// `job` run on the analysis thread in `lane`, the caller waiting for it; None when it panicked (hostile mail must
/// not take the app down). Never call it from a job: the thread would wait for itself.
pub(crate) fn run<R: Send + 'static>(lane: Lane, job: impl FnOnce() -> R + Send + 'static) -> Option<R> {
    let (done, result) = sync_channel(1);
    let job: Job = Box::new(move || {
        let _ = done.send(std::panic::catch_unwind(std::panic::AssertUnwindSafe(job)).ok());
    });
    let mut queue = queue();
    if *queue.started.get_or_insert_with(start) {
        match lane {
            Lane::Now => queue.now.push_back(job),
            Lane::Later => queue.later.push_back(job),
        }
        drop(queue);
        READY.notify_one();
    } else {
        // no thread could be started: here, as before
        drop(queue);
        job();
    }
    result.recv().ok().flatten()
}

/// Starts the analysis thread; false when it could not be
fn start() -> bool {
    std::thread::Builder::new()
        .name("pe-content".into())
        .spawn(|| {
            loop {
                let mut queue = queue();
                let job = loop {
                    match queue.next() {
                        Some(job) => break job,
                        None => queue = READY.wait(queue).unwrap_or_else(|poisoned| poisoned.into_inner()),
                    }
                };
                drop(queue);
                job();
            }
        })
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;
    use std::time::Duration;

    #[test]
    fn jobs_run_on_one_thread_and_a_panic_is_none() {
        let threads: Vec<_> = (0..8)
            .map(|_| std::thread::spawn(|| run(Lane::Later, || std::thread::current().id()).unwrap()))
            .map(|caller| caller.join().unwrap())
            .collect();
        assert!(threads.iter().all(|id| *id == threads[0]));
        assert_ne!(threads[0], std::thread::current().id());
        assert_eq!(run(Lane::Now, || -> u32 { panic!("hostile") }), None);
        // the thread is still there after a panic
        assert_eq!(run(Lane::Now, || 7), Some(7));
    }

    #[test]
    fn a_job_someone_waits_for_goes_before_the_background() {
        // the thread held by one job while forty snippets and then the reading pane queue up behind it
        let (release, held) = channel::<()>();
        let (running, started) = channel::<()>();
        let blocker = std::thread::spawn(move || {
            run(Lane::Later, move || {
                running.send(()).unwrap();
                held.recv().unwrap()
            })
        });
        started.recv().unwrap();
        let order = std::sync::Arc::new(Mutex::new(Vec::new()));
        let background: Vec<_> = (0..40)
            .map(|i| {
                let order = order.clone();
                std::thread::spawn(move || run(Lane::Later, move || order.lock().unwrap().push(i)))
            })
            .collect();
        while queue().later.len() < 40 {
            std::thread::sleep(Duration::from_millis(1));
        }
        let pane = {
            let order = order.clone();
            std::thread::spawn(move || run(Lane::Now, move || order.lock().unwrap().push(usize::MAX)))
        };
        while queue().now.is_empty() {
            std::thread::sleep(Duration::from_millis(1));
        }
        release.send(()).unwrap();
        for caller in background.into_iter().chain([pane]) {
            caller.join().unwrap().unwrap();
        }
        blocker.join().unwrap().unwrap();
        assert_eq!(order.lock().unwrap()[0], usize::MAX, "{:?}", order.lock().unwrap());
    }
}
