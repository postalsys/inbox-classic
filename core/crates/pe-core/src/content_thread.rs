//! One thread for every analysis of pe-content (the reading pane's folds, the list's snippets, what an agent reads).
//!
//! pe-content matches each line against well over a hundred patterns, many of them a run of up to 200 of any
//! character followed by a word, which the regex engine matches with a lazily built automaton that it keeps for each
//! pattern and for each thread that used it, as long as the program runs. Run from the workers of every account at
//! once, as snippets are while mail is downloaded, that came to some 60 MB a thread, kept. On one thread the
//! automata are built once. The callers wait for their turn, a few milliseconds a message.

use std::sync::Mutex;
use std::sync::mpsc::{Sender, channel, sync_channel};

type Job = Box<dyn FnOnce() + Send>;

/// The analysis thread's queue, started with the first job
static QUEUE: Mutex<Option<Sender<Job>>> = Mutex::new(None);

/// `job` run on the analysis thread, the caller waiting for it; None when it panicked (hostile mail must not take
/// the app down). Never call it from a job: the thread would wait for itself.
pub(crate) fn run<R: Send + 'static>(job: impl FnOnce() -> R + Send + 'static) -> Option<R> {
    let (done, result) = sync_channel(1);
    let job: Job = Box::new(move || {
        let _ = done.send(std::panic::catch_unwind(std::panic::AssertUnwindSafe(job)).ok());
    });
    // no thread could be started, or it is gone: here, as before
    let unsent = match queue() {
        Some(queue) => queue.send(job).err().map(|returned| returned.0),
        None => Some(job),
    };
    if let Some(job) = unsent {
        job();
    }
    result.recv().ok().flatten()
}

/// The queue of the analysis thread, which is started when there is none
fn queue() -> Option<Sender<Job>> {
    let mut queue = QUEUE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(sender) = queue.as_ref() {
        return Some(sender.clone());
    }
    let (sender, jobs) = channel::<Job>();
    std::thread::Builder::new()
        .name("pe-content".into())
        .spawn(move || {
            for job in jobs {
                job();
            }
        })
        .ok()?;
    *queue = Some(sender.clone());
    Some(sender)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jobs_run_on_one_thread_and_a_panic_is_none() {
        let threads: Vec<_> = (0..8)
            .map(|_| std::thread::spawn(|| run(|| std::thread::current().id()).unwrap()))
            .map(|caller| caller.join().unwrap())
            .collect();
        assert!(threads.iter().all(|id| *id == threads[0]));
        assert_ne!(threads[0], std::thread::current().id());
        assert_eq!(run(|| -> u32 { panic!("hostile") }), None);
        // the thread is still there after a panic
        assert_eq!(run(|| 7), Some(7));
    }
}
