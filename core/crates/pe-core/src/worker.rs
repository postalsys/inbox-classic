//! The workers of an account: the main one runs the commands the windows send, one at a time, on the account's
//! IMAP connection, connecting when there is none, and applies what the server reports meanwhile; the reader,
//! on a connection of its own, only downloads the messages the user opens, so one opened during a long sync (the
//! first of a new account) comes at once and not after it.

use std::collections::{BTreeSet, HashMap};

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use pe_imap::{Client, Credentials, ErrorKind, Event as ImapEvent};
use pe_net::Trust;
use pe_store::{AccountId, FolderId, Store};
use pe_sync::{
    Change, apply_event, copy_messages, expunge_messages, fetch_source, imap_config, move_message, set_flag,
    smtp_config, sync_folders,
};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, error::TryRecvError};

use pe_i18n::{Text, tr, tr_args};

use crate::status::{SignInReason, Status};
use crate::{Event, EventSink, FailureKind, Secrets};

mod background;
mod download;
mod large;
mod reactions;
mod reader;
mod senders;
mod transfer;
mod upload;

pub(crate) use background::{Nudges, nudge};
pub(crate) use download::Opened;
pub(crate) use large::Partials;
pub(crate) use reader::Opening;

pub(crate) use reader::{Synced, tell_woke, watch_sleep};

#[derive(Debug)]
pub(crate) enum Command {
    Sync,
    /// Messages of a folder fetched into the list again (reaction emails shown as emails)
    FetchUids {
        folder: FolderId,
        uids: Vec<u64>,
    },
    FetchSource {
        folder: FolderId,
        uid: u64,
        /// When the window asked, for the timing of the open
        asked: std::time::Instant,
    },
    /// The server's BODYSTRUCTURE of a message, for the Message Inspector: kept in [`Context::structures`], then
    /// [`Event::StructureFetched`]
    FetchStructure {
        folder: FolderId,
        uid: u64,
    },
    /// The reader connects once the main worker's first sync is done, so the first message opened does not wait for
    /// a connection (the main worker takes no notice)
    Connect,
    /// The background worker can not have a connection of its own: the main worker does a slice of its work
    /// between its commands, and says whether there is more
    Background {
        reply: tokio::sync::oneshot::Sender<bool>,
    },
    /// Answered once the commands before it are done (`Core::sync_barrier`): the worker runs its commands in order
    Barrier {
        reply: tokio::sync::oneshot::Sender<()>,
    },
    /// A folder synced: an upload put a message in it (upload.rs)
    SyncFolder {
        folder: FolderId,
    },
    /// An upload the uploader could not do, done by the main worker (upload.rs)
    Upload {
        upload: Box<upload::Upload>,
    },
    SetFlag {
        folder: FolderId,
        uids: Vec<u64>,
        flag: &'static str,
        on: bool,
    },
    /// Flags added and taken away in one go (a flag's colour)
    SetFlags {
        folder: FolderId,
        uids: Vec<u64>,
        add: Vec<&'static str>,
        remove: Vec<&'static str>,
    },
    /// `removed` are the rows taken out of the store, put back when the server does not do it
    Move {
        folder: FolderId,
        uids: Vec<u64>,
        to: FolderId,
        removed: Vec<pe_store::MessageInfo>,
    },
    /// a copy of messages into another folder of the account
    Copy {
        folder: FolderId,
        uids: Vec<u64>,
        to: FolderId,
    },
    /// messages archived: into the Archive folder (made when there is none), on Gmail with their labels taken off;
    /// `removed` as for [`Command::Move`]
    Archive {
        folder: FolderId,
        uids: Vec<u64>,
        removed: Vec<pe_store::MessageInfo>,
    },
    /// messages deleted for good; `removed` as for [`Command::Move`]
    Expunge {
        folder: FolderId,
        uids: Vec<u64>,
        removed: Vec<pe_store::MessageInfo>,
    },
    /// A message from a file into a folder, read
    Append {
        folder: FolderId,
        raw: Vec<u8>,
        date: Option<i64>,
    },
    CreateFolder {
        parent: Option<FolderId>,
        name: String,
    },
    RenameFolder {
        folder: FolderId,
        path: String,
    },
    DeleteFolder {
        folder: FolderId,
    },
    /// Into the Outbox, and sent from there; not before `not_before` when it is given (seconds since the Unix epoch)
    Send {
        outgoing: Box<crate::Outgoing>,
        not_before: Option<i64>,
        /// The user's, waiting to be taken back (Undo Send)
        undoable: bool,
        /// The keys it is signed or encrypted with (protect_out.rs), found when Send was pressed
        keys: Option<Arc<crate::protect_out::OutgoingKeys>>,
    },
    SendOutbox,
    /// Edit > Undo: messages back to the folders they came from (selection.rs)
    UndoMoves {
        moves: Vec<crate::selection::UndoMove>,
    },
    /// The messages waiting in the store to go from this account to folders of others (transfer.rs)
    Transfer,
    /// Into the Drafts folder, in place of the earlier copy; `outgoing` has its Message-ID
    SaveDraft {
        outgoing: Box<crate::Outgoing>,
        /// Saved without being asked: a copy that could not be saved is told to the window only
        automatic: bool,
        /// With Encrypt on: the sender's own key, the draft is encrypted to
        keys: Option<Arc<crate::protect_out::OutgoingKeys>>,
    },
    /// The message rules run over the messages already in `folder` (an Inbox): all of them, or the one rule `rule`
    ApplyRules {
        folder: FolderId,
        rule: Option<pe_store::RuleId>,
    },
    /// Out of the Drafts folder: the copy the automatic saving made of a message closed without saving
    RemoveDraft {
        message_id: String,
        /// An AI agent's discard: skipped once the user saved the draft ([`pe_store::Store::draft_taken`])
        agent: bool,
    },
}

/// What a command the store took back had asked, for the words of [`Event::ActionUndone`]
#[derive(Debug, Clone, Copy)]
enum Undone {
    /// Moved to this folder (deleted into Deleted Items, junk)
    Moved(FolderId),
    /// Deleted for good
    Deleted,
    Archived,
    Flag {
        flag: &'static str,
        on: bool,
    },
}

/// A failed command, for [`Event::Failed`]
struct Failure {
    kind: FailureKind,
    message: String,
    /// Told to the user already ([`Event::ActionUndone`]): nothing more to say
    told: bool,
    /// The account's sign-in was refused, and why: what [`Worker::reset_after`] makes the account's state. None for a
    /// failure that says nothing of the account's sign-in (an SMTP server that refused it is the Outbox's)
    sign_in: Option<SignInReason>,
}

impl From<pe_imap::Error> for Failure {
    fn from(error: pe_imap::Error) -> Self {
        let (kind, sign_in) = match error.kind() {
            ErrorKind::Network | ErrorKind::Closed => (FailureKind::Network, None),
            ErrorKind::Security => (FailureKind::Security, None),
            // IMAP turned off for the mailbox (pe_imap counts it as a refused sign-in) needs the mailbox's settings
            ErrorKind::Authentication if error.is_imap_disabled() => {
                (FailureKind::Authentication, Some(SignInReason::ImapOff))
            }
            ErrorKind::Authentication => (FailureKind::Authentication, Some(SignInReason::Refused)),
            _ => (FailureKind::Other, None),
        };
        // a sign-in the server refused for its own temporary reasons ("User is authenticated but not connected") is a
        // connection that failed, in the server's words
        let detail = match &error {
            pe_imap::Error::AuthenticationFailed { text, .. } if kind == FailureKind::Network => text.clone(),
            _ => error.to_string(),
        };
        Failure {
            sign_in,
            ..Failure::said(kind, detail)
        }
    }
}

impl Failure {
    /// A failure told to the user already ([`Event::ActionUndone`]): nothing more to say
    fn told() -> Failure {
        Failure {
            kind: FailureKind::Other,
            message: String::new(),
            told: true,
            sign_in: None,
        }
    }

    /// A failure in words for the status bar: a refused sign-in and a broken connection said plainly, with the
    /// server's or the system's own words after it, the rest as they came
    fn said(kind: FailureKind, detail: String) -> Failure {
        // "Connection refused (os error 111)": the number says nothing to anyone reading it
        let detail = match detail.rfind(" (os error ") {
            Some(at) if detail.ends_with(')') => detail[..at].to_string(),
            _ => detail,
        };
        // the network's own errors are the system's words ("Connection refused"); those of the IMAP and SMTP clients
        // say what happened already ("the connection is closed")
        let system_words = detail.starts_with(char::is_uppercase);
        let text = match kind {
            FailureKind::Authentication => Some(Text::FailureAuthentication),
            FailureKind::Network if system_words => Some(Text::FailureNetwork),
            _ => None,
        };
        let message = match text {
            Some(text) => {
                // "authentication failed: <the server's words>": the server's words alone after ours
                let reason = detail.strip_prefix("authentication failed: ").unwrap_or(&detail);
                tr_args(text, &[("reason", reason.into())])
            }
            None => detail,
        };
        Failure {
            kind,
            message,
            told: false,
            sign_in: None,
        }
    }
}

/// A login with a sign-in app's token that the mail server refused: most likely the app's scopes do not give mail
/// access, which is easy to get wrong when filling one in
fn scope_hint(failure: Failure, account: &pe_store::Account) -> Failure {
    let from_app = matches!(
        crate::SignInWith::of_auth_kind(&account.settings.auth),
        Some(crate::SignInWith::App(_))
    );
    if failure.kind != FailureKind::Authentication || !from_app {
        return failure;
    }
    Failure {
        message: tr_args(
            Text::ErrorAppScopes,
            &[("reason", failure.message.trim_end_matches('.').into())],
        ),
        ..failure
    }
}

impl From<pe_sync::Error> for Failure {
    fn from(error: pe_sync::Error) -> Self {
        match error {
            pe_sync::Error::Imap(error) => error.into(),
            other => Failure {
                told: false,
                sign_in: None,
                kind: FailureKind::Other,
                message: other.to_string(),
            },
        }
    }
}

/// A failure of the SMTP server: a sign-in it refused (`sign_in` None) is the Outbox's, told as the reason its
/// messages wait, not the account being signed out (its IMAP sign-in may work)
impl From<pe_smtp::Error> for Failure {
    fn from(error: pe_smtp::Error) -> Self {
        let kind = match error.kind() {
            pe_smtp::ErrorKind::Network => FailureKind::Network,
            pe_smtp::ErrorKind::Security => FailureKind::Security,
            pe_smtp::ErrorKind::Authentication => FailureKind::Authentication,
            _ => FailureKind::Other,
        };
        Failure::said(kind, error.to_string())
    }
}

impl From<crate::ComposeError> for Failure {
    fn from(error: crate::ComposeError) -> Self {
        Failure {
            told: false,
            sign_in: None,
            kind: FailureKind::Other,
            message: error.to_string(),
        }
    }
}

impl From<pe_store::Error> for Failure {
    fn from(error: pe_store::Error) -> Self {
        pe_sync::Error::Store(error).into()
    }
}

type Outcome = Result<(), Failure>;

/// The largest message downloaded for the one-time code of its notification
const CODE_SOURCE_LIMIT: u64 = 1024 * 1024;

impl Worker {
    /// The settings a message of this account goes out with: from its own address, or the other one it names
    fn sender(&self, store: &Store, outgoing: &crate::Outgoing) -> Result<pe_store::AccountSettings, Failure> {
        let settings = store.account(self.account)?.settings;
        let others = store.account_addresses(self.account)?;
        Ok(crate::compose::sender(settings, &others, outgoing.from.as_deref())?)
    }
}

/// Builds a message from an account with `compose` (its attachments read now, off the threads that run the network),
/// signed or encrypted with `keys` when it has them
async fn build(
    settings: pe_store::AccountSettings,
    outgoing: crate::Outgoing,
    time: i64,
    compose: fn(&pe_store::AccountSettings, &crate::Outgoing, i64) -> Result<pe_smtp::Message, crate::ComposeError>,
    keys: Option<Arc<crate::protect_out::OutgoingKeys>>,
) -> Result<pe_smtp::Built, Failure> {
    tokio::task::spawn_blocking(move || {
        let built = compose(&settings, &outgoing, time).map(|message| pe_smtp::build(&message))?;
        match keys {
            Some(keys) => crate::protect_out::protect(built, &keys, time),
            None => Ok(built),
        }
    })
    .await
    .map_err(|_| Failure {
        told: false,
        sign_in: None,
        kind: FailureKind::Other,
        message: tr(Text::ErrorNotBuilt),
    })?
    .map_err(Failure::from)
}

/// Seconds since the Unix epoch
pub(crate) fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

/// A send that did not go: the reason, and that the message waits in the Outbox
fn kept(failure: Failure, waiting: usize) -> Failure {
    let note = tr_args(Text::ErrorOutboxWaits, &[("count", waiting.into())]);
    Failure {
        message: format!("{} ({note})", failure.message),
        ..failure
    }
}

/// The access token of an OAuth account and when it runs out, shared by its two workers so a token is refreshed once,
/// not by each (a provider that rotates refresh tokens would take the second refresh as a replay)
pub(crate) type SharedToken = Arc<tokio::sync::Mutex<Option<(String, i64)>>>;

/// Empties the [`SharedToken`] slot `token` when it still holds `used`, the access token a sign-in was refused or not
/// served with: one another worker made since is kept
fn let_go(token: &mut Option<(String, i64)>, used: Option<&str>) {
    if token.as_ref().is_some_and(|(kept, _)| Some(kept.as_str()) == used) {
        *token = None;
    }
}

/// The servers' BODYSTRUCTUREs the Message Inspector and Copy BODYSTRUCTURE asked for, by message: fetched by the
/// reader, read by the window; and the Copy BODYSTRUCTUREs waiting for theirs
#[derive(Clone, Default)]
pub(crate) struct Structures(Arc<std::sync::Mutex<StructuresKept>>);

#[derive(Default)]
pub(crate) struct StructuresKept {
    wires: HashMap<(FolderId, u64), crate::inspect::Wire>,
    copies: std::collections::HashSet<(FolderId, u64)>,
}

/// How many messages' BODYSTRUCTUREs are kept: the older are fetched again when asked for
const STRUCTURES_KEPT: usize = 64;

impl Structures {
    fn kept(&self) -> std::sync::MutexGuard<'_, StructuresKept> {
        self.0.lock().unwrap_or_else(|p| p.into_inner())
    }

    pub(crate) fn get(&self, folder: FolderId, uid: u64) -> crate::inspect::Wire {
        self.kept().wires.get(&(folder, uid)).cloned().unwrap_or_default()
    }

    pub(crate) fn insert(&self, folder: FolderId, uid: u64, wire: crate::inspect::Wire) {
        let mut kept = self.kept();
        if kept.wires.len() >= STRUCTURES_KEPT && !kept.wires.contains_key(&(folder, uid)) {
            // the fetches under way stay: their windows wait for them
            kept.wires.retain(|_, wire| *wire == crate::inspect::Wire::Fetching);
        }
        kept.wires.insert((folder, uid), wire);
    }

    /// The copy it was of is gone (Download Message Again)
    pub(crate) fn forget(&self, folder: FolderId, uid: u64) {
        self.kept().wires.remove(&(folder, uid));
    }

    pub(crate) fn wait_to_copy(&self, folder: FolderId, uid: u64) {
        self.kept().copies.insert((folder, uid));
    }

    /// Whether a Copy BODYSTRUCTURE waited for this message's, no longer waiting
    pub(crate) fn take_copy(&self, folder: FolderId, uid: u64) -> bool {
        self.kept().copies.remove(&(folder, uid))
    }
}

/// The [`SharedToken`] of every account: a worker that connects to another account for once (a draft to remove, a
/// message moved between accounts) uses that account's, so the token is still refreshed once
pub(crate) type Tokens = Arc<std::sync::Mutex<std::collections::HashMap<AccountId, SharedToken>>>;

/// The value of `account` in a map shared by the workers, made when it has none yet
pub(crate) fn shared_of<T: Default>(map: &std::sync::Mutex<HashMap<AccountId, Arc<T>>>, account: AccountId) -> Arc<T> {
    map.lock()
        .unwrap_or_else(|p| p.into_inner())
        .entry(account)
        .or_default()
        .clone()
}

/// The token `account` uses, made when it has none yet
pub(crate) fn token_of(tokens: &Tokens, account: AccountId) -> SharedToken {
    shared_of(tokens, account)
}

/// What a worker does: everything but opening messages, or only that
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    Main,
    Reader,
    /// What the user does not wait for: conversations and the search text of stored mail (background.rs)
    Background,
}

impl Role {
    /// The longest a read from the server may take on this worker's connections, when shorter than the default
    fn response_limit(self) -> Option<Duration> {
        match self {
            // the user waits for everything the reader does, its sign-in too
            Role::Reader => Some(reader::RESPONSE_LIMIT),
            Role::Main | Role::Background => None,
        }
    }
}

/// How long the server may take to start answering a command the user waits for, on a connection made before
pub(crate) const ANSWER_LIMIT: Duration = Duration::from_secs(8);
/// How long a connection made for some work (the background worker's, a second reader's, the uploader's) stays open
/// without it
pub(crate) const IDLE_FOR: Duration = Duration::from_secs(5 * 60);
/// How long after a server refused one more connection the reader and the background worker do without one
const LIMITED_FOR: Duration = Duration::from_secs(15 * 60);
/// How long the reader and the background worker wait for the main worker's first sync before they connect anyway
const FIRST_SYNC_WAIT: Duration = Duration::from_secs(60);

/// What every worker of the core shares
#[derive(Clone)]
pub(crate) struct Context {
    pub(crate) path: PathBuf,
    pub(crate) secrets: Secrets,
    pub(crate) trust: Trust,
    pub(crate) oauth: crate::OAuthProviders,
    pub(crate) tokens: Tokens,
    pub(crate) events: EventSink,
    /// How long opening messages took (timing.rs)
    pub(crate) timings: crate::timing::Timings,
    /// A new number each time the computer woke from sleep: every connection is made again
    pub(crate) wake: tokio::sync::watch::Receiver<u64>,
    /// The accounts synced once, which their readers wait for before connecting
    pub(crate) synced: Arc<Synced>,
    /// Wakes the background workers: new mail was stored
    pub(crate) nudges: Arc<Nudges>,
    /// The messages opened since the app started, kept whatever the limit of downloaded messages
    pub(crate) opened: Opened,
    /// The opens under way, which background work steps aside for, and the size of what each reader downloads now
    pub(crate) opening: Arc<Opening>,
    /// The text shown first of the large messages being downloaded (large.rs)
    pub(crate) partials: Partials,
    /// The servers' BODYSTRUCTUREs the Message Inspector asked for
    pub(crate) structures: Structures,
    /// The messages taken back in the store when the server refused an action, for the window to select
    pub(crate) restored: crate::selection::Restored,
    /// The certificates read so far, shared with the core: the background pass decrypts with the user's keys
    pub(crate) pgp_certs: Arc<crate::keys::CertCache>,
    /// Whether each account is signed in and can connect (status.rs)
    pub(crate) status: Arc<Status>,
    /// How far the first downloads of new folders are (first_download.rs)
    pub(crate) first_downloads: Arc<crate::first_download::FirstDownloads>,
}

pub(crate) struct Worker {
    account: AccountId,
    role: Role,
    ctx: Context,
    access_token: SharedToken,
    connection: Option<(Client, UnboundedReceiver<ImapEvent>)>,
    /// A server event that woke the Inbox from IDLE, applied first with the rest
    held: Option<ImapEvent>,
    /// The UIDNEXT of the Inbox the last wait synced it for (Wake::Behind)
    behind: Option<u64>,
    /// A command ran since the last wait: what the server has to tell since then comes with a NOOP
    worked: bool,
    /// The Gmail labels archived messages lost, by Message-ID, for Undo to put back
    archived_labels: HashMap<String, Vec<String>>,
    /// The user's keys the background pass decrypts with, read once a pass ([`Worker::decrypt_stored`])
    decrypt_ring: Option<Arc<crate::protect::KeyRing>>,
    /// The main worker, for a reader the server refuses a connection of its own: the opens go there
    pub(crate) fallback: Option<UnboundedSender<Command>>,
    /// The main worker's own commands, kept without keeping it running: what its uploader sends back (upload.rs)
    pub(crate) main: Option<tokio::sync::mpsc::WeakUnboundedSender<Command>>,
    /// The main worker's uploader, made with the first upload
    uploader: Option<upload::Uploader>,
    /// A second reader, made when a click comes during a large download, closed when idle
    pub(crate) spare: bool,
    /// When the server last refused a connection because too many are open
    limited: Option<Instant>,
    /// When the server last took a connection and closed it, or refused one more
    connect_failed: Option<Instant>,
    /// When the connection last did something (the reader's keep-alive and answer limit)
    last_used: Instant,
    /// The wake number (Context::wake) when the connection was made: one made before a later wake is dropped
    wake_seen: u64,
    /// How many connections this worker made, which tells whether one was made just now
    connections_made: u64,
    /// The last sign-in was made with a password or an access token made just now ([`Worker::signed_in`])
    fresh_sign_in: bool,
    /// The access token of the last sign-in, the one [`Worker::forget_token`] lets go
    signed_in_with: Option<String>,
    /// The server's host, for the timing of opens
    host: String,
    /// The messages opened whose search text is being read on the blocking pool, oldest first: their index rows are
    /// written when it is read ([`Worker::index_parsed`]), not before the next open (reader.rs)
    parsing: std::collections::VecDeque<Parsing>,
    /// How far the background walk through stored mail for reactions went: the row id it goes on below, 0 once
    /// through (worker/reactions.rs)
    reactions_walk: i64,
}

/// A message opened (its id in the store) and its search text being read off the async threads
type Parsing = (i64, tokio::task::JoinHandle<Option<pe_store::IndexText>>);

/// What ended a wait on the Inbox
enum Wake {
    /// A command came, or the core is closing (None)
    Command(Option<Command>),
    /// The server said something changed
    Server,
    /// The IDLE period ran out, to be renewed
    Period,
    /// The Inbox has mail the store does not: it came between its sync and the wait
    Behind,
    /// A message in the Outbox waited for now
    Due,
    /// The computer woke from sleep: the connection is gone, and mail may have come meanwhile
    Slept,
}

impl Worker {
    pub(crate) fn new(account: AccountId, role: Role, ctx: Context) -> Self {
        Worker {
            account,
            role,
            access_token: token_of(&ctx.tokens, account),
            ctx,
            connection: None,
            held: None,
            behind: None,
            worked: false,
            archived_labels: HashMap::new(),
            decrypt_ring: None,
            fallback: None,
            main: None,
            uploader: None,
            spare: false,
            limited: None,
            connect_failed: None,
            last_used: Instant::now(),
            wake_seen: 0,
            connections_made: 0,
            fresh_sign_in: false,
            signed_in_with: None,
            reactions_walk: i64::MAX,
            host: String::new(),
            parsing: std::collections::VecDeque::new(),
        }
    }

    pub(crate) async fn run(mut self, mut commands: UnboundedReceiver<Command>) {
        // its own connection to the store, opened here and not on the thread that asked for work
        let mut store = match Store::open(&self.ctx.path) {
            Ok(store) => store,
            Err(error) => return self.fail(error.into()),
        };
        match self.role {
            Role::Reader => return self.read(&mut store, &mut commands).await,
            Role::Background => return self.background(&mut store, &mut commands).await,
            Role::Main => {}
        }
        while let Some(command) = self.next_command(&mut store, &mut commands).await {
            let sync = matches!(command, Command::Sync);
            if sync {
                self.emit(Event::SyncStarted { account: self.account });
            }
            // a refusal that comes while the sync is under way is newer than its success
            let since = sync.then(|| self.ctx.status.refusals(self.account));
            self.worked = true;
            let mut outcome = self.handle(&mut store, command).await;
            if outcome.is_ok() {
                outcome = self.apply_server_events(&mut store).await;
            }
            let failure = outcome.as_ref().err().map(|failure| failure.kind);
            if sync && failure.is_none() {
                reader::mark_synced(&self.ctx.synced, self.account);
            }
            if let Err(failure) = outcome {
                self.fail(failure);
            }
            if let Some(since) = since {
                self.sync_state(failure, since);
            }
            // after the failure and the changes it found, so the window knows the sync is done
            if sync {
                self.emit(Event::SyncFinished {
                    account: self.account,
                    failure,
                });
            }
        }
        self.log_out().await;
    }

    /// What a sync that ended with `failure` says of the account: synced without one, or one more sync that could not
    /// connect (a refused sign-in said so already, in [`Worker::reset_after`]). `since` is how many refusals there
    /// were when it began ([`Status::refusals`](crate::status::Status::refusals)).
    fn sync_state(&self, failure: Option<FailureKind>, since: u64) {
        match failure {
            None => self.ctx.status.synced(self.account, since),
            Some(FailureKind::Network | FailureKind::Security) => self.ctx.status.unreachable(self.account),
            Some(_) => {}
        }
    }

    /// Archives messages already out of the store's `folder`: on Gmail their labels taken off (kept for Undo), elsewhere
    /// moved into the Archive folder, made first when the account has none
    async fn archive(
        &mut self,
        store: &mut Store,
        folder: FolderId,
        uids: &[u64],
        removed: &[pe_store::MessageInfo],
    ) -> Outcome {
        let account = self.account;
        let client = self.client(store).await?;
        if pe_sync::has_labels(client, store, account)? {
            let lost = pe_sync::archive_labels(client, store, folder, uids).await?;
            for (uid, labels) in lost {
                if let Some(id) = removed.iter().find(|m| m.uid == uid).and_then(|m| m.message_id.clone()) {
                    self.archived_labels.insert(id, labels);
                }
            }
            // they stay in All Mail, which is not downloaded ahead: their sources go
            return Ok(store.adopt_moved_sources(folder, folder, uids, &[])?);
        }
        let (path, made) = pe_sync::archive_folder(client, store, account).await?;
        let path = path.map_err(|refusal| Failure {
            told: false,
            sign_in: None,
            kind: FailureKind::Other,
            message: crate::folder_refusal(&refusal),
        })?;
        if made {
            self.sync_folder_list(store).await?;
        }
        let Some(to) = store.find_folder(self.account, &path)? else {
            return Err(Failure {
                told: false,
                sign_in: None,
                kind: FailureKind::Other,
                message: tr(Text::NotArchivedHere),
            });
        };
        let became = pe_sync::move_message(self.client(store).await?, store, folder, uids, to.id).await?;
        // the messages show up in the Archive, with their sources when they were downloaded
        let synced = self.sync_one(store, to.id).await;
        store.adopt_moved_sources(folder, to.id, uids, &became)?;
        synced
    }

    /// Takes back an archive on Gmail: the labels the messages lost put back on them in All Mail, found there by
    /// their Message-IDs (the Inbox's label alone, or the label of the folder they came from, when this worker does
    /// not know them, as after a restart)
    async fn unarchive_labels(&mut self, store: &mut Store, m: &crate::selection::UndoMove) -> Outcome {
        let Some(all) = store.special_folder(self.account, "\\All")? else {
            return Ok(());
        };
        let fallback = pe_sync::folder_label(&store.folder(m.from)?.info.path);
        let labelled: Vec<(String, Vec<String>)> = m
            .message_ids
            .iter()
            .map(|id| {
                let labels = self
                    .archived_labels
                    .remove(id)
                    .unwrap_or_else(|| vec![fallback.clone()]);
                (id.clone(), labels)
            })
            .collect();
        pe_sync::restore_labels(self.client(store).await?, store, all.id, &labelled).await?;
        self.sync_one(store, m.from).await
    }

    /// Moves messages back where they came from, found by their Message-IDs in the folders they went to: after the
    /// move this takes back, which this worker ran before, and the sync of those folders that came with it. A folder
    /// the store does not show them in yet is synced first.
    async fn undo_moves(&mut self, store: &mut Store, moves: Vec<crate::selection::UndoMove>) -> Outcome {
        for mut m in moves {
            if m.archived {
                let account = self.account;
                if pe_sync::has_labels(self.client(store).await?, store, account)? {
                    self.unarchive_labels(store, &m).await?;
                    continue;
                }
                // back from the Archive folder, as a move is taken back
                match store.special_folder(self.account, "\\Archive")? {
                    Some(archive) => m.to = archive.id,
                    None => continue,
                }
            }
            let mut uids = store.uids_of_message_ids(m.to, &m.message_ids)?;
            if uids.len() < m.message_ids.len() {
                self.sync_one(store, m.to).await?;
                uids = store.uids_of_message_ids(m.to, &m.message_ids)?;
            }
            if uids.is_empty() {
                continue;
            }
            if let Some(flag) = m.flag {
                store.set_flag_many(m.to, &uids, flag, false)?;
                set_flag(self.client(store).await?, store, m.to, &uids, flag, false).await?;
            }
            if store.folder(m.from)?.account_id != self.account {
                // back to another account: through the transfers, as the move there went
                store.start_transfers(m.to, &uids, m.from, false)?;
                self.emit(Event::FolderChanged {
                    account: self.account,
                    folder: m.to,
                });
                self.transfer(store).await?;
                continue;
            }
            let mut removed = Vec::with_capacity(uids.len());
            for &uid in &uids {
                if let Some(message) = store.message(m.to, uid)? {
                    removed.push(message.info);
                }
            }
            // their sources go with them, as a move's do
            store.remove_moving_messages(m.to, &uids)?;
            self.emit(Event::FolderChanged {
                account: self.account,
                folder: m.to,
            });
            let moved = match self.client(store).await {
                Ok(client) => move_message(client, store, m.to, &uids, m.from)
                    .await
                    .map_err(Failure::from),
                Err(failure) => Err(failure),
            };
            let became = self.restore_on_failure(store, m.to, &removed, Undone::Moved(m.from), moved)?;
            let synced = self.sync_one(store, m.from).await;
            store.adopt_moved_sources(m.to, m.from, &uids, &became)?;
            synced?;
        }
        Ok(())
    }

    /// Downloads the sources of `refs` (of this account) into the store, for files made of them
    /// ([`crate::Core::export_messages`]), on a connection of this worker's own that it closes after. Returns the
    /// messages that could not be had, with why.
    pub(crate) async fn fetch_sources(&mut self, refs: &[pe_store::MessageRef]) -> Vec<(pe_store::MessageRef, String)> {
        let mut store = match Store::open(&self.ctx.path) {
            Ok(store) => store,
            Err(error) => return refs.iter().map(|r| (*r, error.to_string())).collect(),
        };
        let mut failed = Vec::new();
        for r in refs {
            let outcome = match self.client(&mut store).await {
                Ok(client) => fetch_source(client, &mut store, r.folder, r.uid)
                    .await
                    .map(|_| ())
                    .map_err(Failure::from),
                Err(failure) => Err(failure),
            };
            match outcome {
                Ok(()) => {}
                // the server is not reachable, or does not take the sign-in: the rest would fail the same way
                Err(failure) if failure.kind != FailureKind::Other => {
                    let at = refs.iter().position(|x| x == r).unwrap_or(0);
                    failed.extend(refs[at..].iter().map(|x| (*x, failure.message.clone())));
                    break;
                }
                Err(failure) => failed.push((*r, failure.message)),
            }
        }
        self.log_out().await;
        failed
    }

    /// New mail was stored: the background worker has work
    fn more_background_work(&self) {
        background::nudge(&self.ctx.nudges, self.account);
    }

    /// Whether the server refused this worker a connection since `at` (said it has too many, or closed it without
    /// saying why, as some do then): the main worker, connected already, does the work
    fn refused_since(&self, at: Instant) -> bool {
        self.role != Role::Main && self.connect_failed.is_some_and(|failed| failed >= at)
    }

    /// Whether the server refused one more connection less than [`LIMITED_FOR`] ago
    fn limited_lately(&self) -> bool {
        self.limited.is_some_and(|at| at.elapsed() < LIMITED_FOR)
    }

    /// Until the main worker's first sync is done, [`FIRST_SYNC_WAIT`] at most: what the reader and the background
    /// worker wait for before they connect
    fn first_sync(&self) -> impl std::future::Future<Output = ()> + use<> {
        let mut synced = self.ctx.synced.subscribe();
        let account = self.account;
        async move {
            let _ = tokio::time::timeout(FIRST_SYNC_WAIT, synced.wait_for(|done| done.contains(&account))).await;
        }
    }

    /// Ends the connection, when there is one
    async fn log_out(&mut self) {
        if let Some((mut client, _)) = self.connection.take() {
            let _ = client.logout().await;
        }
    }

    /// Whether the account needs the user to sign in: what nobody asked for (the reader's first connection, the
    /// background work) waits for that rather than trying a refused password again
    fn signed_out(&self) -> bool {
        self.ctx.status.signed_out(self.account)
    }

    /// The access token of the last sign-in is no good: the next connect of any worker refreshes it. Where another
    /// worker holds the token (refreshing it, or reading it), it is let go once that is done, in the background.
    fn forget_token(&self) {
        match self.access_token.try_lock() {
            Ok(mut token) => let_go(&mut token, self.signed_in_with.as_deref()),
            Err(_) => {
                let (shared, used) = (self.access_token.clone(), self.signed_in_with.clone());
                tokio::spawn(async move { let_go(&mut *shared.lock().await, used.as_deref()) });
            }
        }
    }

    /// [`Worker::forget_token`], waiting for another worker that holds the token, so the next connect does not use it
    async fn forget_token_now(&self) {
        let_go(&mut *self.access_token.lock().await, self.signed_in_with.as_deref());
    }

    /// The next command. Meanwhile, while connected, the Inbox is watched (IDLE, or NOOP where the server has no IDLE),
    /// so new mail comes in as it arrives and not only with the next sync. Without a connection it just waits: the
    /// next sync connects again.
    async fn next_command(&mut self, store: &mut Store, commands: &mut UnboundedReceiver<Command>) -> Option<Command> {
        loop {
            // a message in the Outbox that waits for its time goes when it comes, whatever else waits
            let due = store
                .outbox_next_due(self.account)
                .ok()
                .flatten()
                .map(|at| Duration::from_secs(u64::try_from(at - unix_now()).unwrap_or(0)));
            if due == Some(Duration::ZERO) {
                if let Err(failure) = self.send_outbox(store).await {
                    self.fail(failure);
                }
                // what did not go (offline, refused) stays in the Outbox as any other: Send/Recv tries again
                let _ = store.clear_not_before(self.account, unix_now());
                continue;
            }
            let inbox = self
                .connection
                .as_ref()
                .filter(|(client, _)| !client.is_closed())
                .and_then(|_| store.find_folder(self.account, "INBOX").ok().flatten());
            let Some(inbox) = inbox else {
                match due {
                    Some(due) => match tokio::time::timeout(due, commands.recv()).await {
                        Ok(command) => return command,
                        Err(_) => continue,
                    },
                    None => return commands.recv().await,
                }
            };
            match self.watch(&inbox, commands, due).await {
                Ok(Wake::Command(command)) => return command,
                Ok(Wake::Due) => continue,
                // on a new connection (client() drops the one of before): what came to the Inbox meanwhile
                Ok(Wake::Slept) => {
                    if let Err(failure) = self.sync_one(store, inbox.id).await {
                        self.fail(failure);
                    }
                }
                Ok(Wake::Behind) => {
                    if let Err(failure) = self.sync_one(store, inbox.id).await {
                        self.fail(failure);
                    }
                }
                Ok(Wake::Server | Wake::Period) => {
                    if let Err(failure) = self.apply_server_events(store).await {
                        self.fail(failure);
                    }
                }
                // the connection is gone now (fail drops it): waiting goes on without one
                Err(failure) => self.fail(failure),
            }
        }
    }

    /// Waits on the Inbox until a command comes, the server reports a change or the IDLE period ends
    /// (or `due`, when a message of the Outbox waits that long)
    async fn watch(
        &mut self,
        inbox: &pe_store::Folder,
        commands: &mut UnboundedReceiver<Command>,
        due: Option<Duration>,
    ) -> Result<Wake, Failure> {
        let wake_up = &mut self.ctx.wake;
        let Some((client, events)) = self.connection.as_mut() else {
            return Ok(Wake::Period);
        };
        if client
            .selected()
            .is_none_or(|selected| selected.path != inbox.info.path)
        {
            client.select(&inbox.info.path).await?;
        } else if std::mem::take(&mut self.worked) {
            // what came since the last command: a server tells it with the next one, not when IDLE starts
            client.noop().await?;
        }
        if !events.is_empty() {
            return Ok(Wake::Server);
        }
        // what came while the Inbox was selected for other work is in the counts of SELECT, not in an event; once for
        // each UIDNEXT, should a sync not bring the store to it
        let next = client.selected().and_then(|selected| selected.uid_next);
        if next.is_some() && next != inbox.state.uid_next && next != self.behind {
            self.behind = next;
            return Ok(Wake::Behind);
        }
        let mut wake = Wake::Period;
        let mut held = None;
        let stop = async {
            let until_due = async {
                match due {
                    Some(due) => tokio::time::sleep(due).await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                command = commands.recv() => wake = Wake::Command(command),
                event = events.recv() => {
                    held = event;
                    wake = Wake::Server;
                }
                () = until_due => wake = Wake::Due,
            }
        };
        // after a sleep the connection is gone, whatever the socket says: left as it is, not ended with DONE, which
        // would wait minutes for an answer that never comes
        let slept = tokio::select! {
            idled = client.idle(stop) => {
                idled?;
                false
            }
            Ok(()) = wake_up.changed() => true,
        };
        if slept {
            self.connection = None;
            return Ok(match wake {
                Wake::Command(command) => Wake::Command(command),
                _ => Wake::Slept,
            });
        }
        self.held = held;
        Ok(wake)
    }

    /// One batch of conversations for mail stored before they were kept: messages put into theirs from what the store
    /// has, else the References of the newest ones fetched (one folder's, one FETCH) and joined by. How many messages
    /// that was (0: all are done). The windows hear of the folders whose conversations changed.
    async fn thread_stored(&mut self, store: &mut Store) -> Result<usize, Failure> {
        let threaded = store.thread_unthreaded(self.account, crate::THREAD_BATCH)?;
        if threaded > 0 {
            self.emit(Event::FoldersChanged { account: self.account });
            return Ok(threaded);
        }
        let batch = store.messages_without_references(self.account, crate::THREAD_BATCH)?;
        let Some(&(_, folder, _)) = batch.first() else {
            return Ok(0);
        };
        let uids: Vec<u64> = batch.iter().map(|(_, _, uid)| *uid).collect();
        let fetched = pe_sync::fetch_references(self.client(store).await?, store, folder, &uids).await?;
        let joined = store.transaction(|store| {
            let mut joined = false;
            for (message, _, uid) in &batch {
                let references = fetched
                    .iter()
                    .find(|(found, _)| found == uid)
                    .map(|(_, refs)| refs.as_slice())
                    .unwrap_or_default();
                joined |= store.set_references(*message, references)?;
            }
            Ok(joined)
        })?;
        if joined {
            self.emit(Event::FoldersChanged { account: self.account });
        }
        Ok(batch.len())
    }

    /// Fetches the text parts of the newest messages `pending` gives (those the search index does not have the text
    /// of, or then those indexed before the store kept snippets), and indexes them; how many messages that was (0: none
    /// is left). A message with no text part is indexed without text.
    async fn index_texts(&mut self, store: &mut Store, pending: &PendingTexts) -> Result<usize, Failure> {
        // the newest message's folder, so a batch selects one folder
        let batch = pending(store, self.account, crate::search::TEXT_BATCH)?;
        let Some(&(_, folder, _)) = batch.first() else {
            return Ok(0);
        };
        let messages: Vec<(i64, u64)> = batch
            .iter()
            .filter(|(_, f, _)| *f == folder)
            .map(|(message, _, uid)| (*message, *uid))
            .collect();
        let uids: Vec<u64> = messages.iter().map(|(_, uid)| *uid).collect();
        let mut refused = Vec::new();
        let texts = match self.fetch_texts(store, folder, &uids).await {
            Ok(texts) => texts,
            // the server refused the batch: one at a time, so one message it will not give does not hold up the rest
            // for ever (it is marked, and left out of the batches after)
            Err(failure) if failure.kind == FailureKind::Other && uids.len() > 1 => {
                let mut texts = Vec::new();
                for (message, uid) in &messages {
                    match self.fetch_texts(store, folder, &[*uid]).await {
                        Ok(found) => texts.extend(found),
                        // passed over in the background from now on, as a message not downloaded ahead is
                        Err(failure) if failure.kind == FailureKind::Other => {
                            store.mark_fetch_failed(*message)?;
                            refused.push(*message);
                        }
                        Err(failure) => return Err(failure),
                    }
                }
                texts
            }
            Err(failure) => return Err(failure),
        };
        // read before the transaction, which holds the store, and on the blocking pool: decoding and finding what
        // the sender wrote would hold an async thread the syncs and the opens need
        let read = messages.clone();
        let indexed: Vec<(i64, pe_store::IndexText)> = tokio::task::spawn_blocking(move || {
            read.iter()
                .filter(|(message, _)| !refused.contains(message))
                .map(|(message, uid)| {
                    let body = texts
                        .iter()
                        .find(|(found, _)| found == uid)
                        .map(|(_, parts)| crate::search::parts_text(parts))
                        .unwrap_or_default();
                    let snippet = crate::snippet::of(&body);
                    let text = pe_store::IndexText {
                        body,
                        snippet,
                        ..Default::default()
                    };
                    (*message, text)
                })
                .collect()
        })
        .await
        .map_err(|error| Failure::said(FailureKind::Other, error.to_string()))?;
        store.transaction(|store| {
            for (message, text) in &indexed {
                store.set_indexed(*message, text)?;
            }
            Ok(())
        })?;
        Ok(messages.len())
    }

    /// The text parts of messages of a folder, for the search
    async fn fetch_texts(
        &mut self,
        store: &mut Store,
        folder: FolderId,
        uids: &[u64],
    ) -> Result<Vec<(u64, Vec<pe_sync::TextPart>)>, Failure> {
        let client = self.client(store).await?;
        Ok(pe_sync::fetch_texts(client, store, folder, uids, crate::search::PART_LIMIT).await?)
    }

    fn emit(&self, event: Event) {
        (self.ctx.events)(event);
    }

    /// What a failure leaves no good: the connection (the next command connects again), a refused access token, and
    /// the account's sign-in when it was refused, which its state says from now on. Whether that changed the state.
    fn reset_after(&mut self, failure: &Failure) -> bool {
        if failure.kind != FailureKind::Other {
            self.connection = None;
        }
        // the account's last error, for its tooltip, its bar, its properties and the log
        if !failure.told && failure.kind != FailureKind::Other && !failure.message.is_empty() {
            self.ctx.status.error(self.account, &failure.message);
        }
        if failure.kind == FailureKind::Authentication {
            self.forget_token();
        }
        match &failure.sign_in {
            Some(reason) => self.ctx.status.refused(self.account, reason.clone()),
            None => false,
        }
    }

    /// Tells the windows of a failure ([`Event::Failed`], for the status bar), after the account's state took a
    /// refused sign-in in ([`Event::AccountStateChanged`], whose `prompt` asks for the dialog). A refusal that changed
    /// nothing of the state (the same password refused again) is not told again.
    fn fail(&mut self, failure: Failure) {
        let changed = self.reset_after(&failure);
        if failure.told || (failure.sign_in.is_some() && !changed) {
            return;
        }
        // the status bar's words for the account while it is connected
        if failure.sign_in.is_none() {
            self.ctx.status.failed(self.account, failure.message.clone());
        }
        self.emit(Event::Failed {
            account: self.account,
            kind: failure.kind,
            message: failure.message,
        });
    }

    async fn handle(&mut self, store: &mut Store, command: Command) -> Outcome {
        match command {
            Command::Sync => {
                // not signed in: the sync tries the sign-in first, and the Outbox goes once it worked
                let signed_out = self.signed_out();
                if signed_out {
                    self.sync_all(store).await?;
                }
                // what waits in the Outbox goes first; a send that fails does not stop the sync
                if let Err(failure) = self.send_outbox(store).await {
                    self.fail(failure);
                }
                // and messages left on their way to another account
                if let Err(failure) = self.transfer(store).await {
                    self.fail(failure);
                }
                if signed_out {
                    return Ok(());
                }
                self.sync_all(store).await
            }
            Command::Transfer => self.transfer(store).await,
            Command::SendOutbox => self.send_outbox(store).await,
            // the reader's (Core::open_message), here when the server refused the reader a connection of its own
            Command::FetchSource { folder, uid, asked } => {
                if let Err(failure) = self.open_message(store, folder, uid, asked).await {
                    self.message_failed(folder, uid, failure);
                }
                self.index_all_parsed(store).await
            }
            Command::FetchStructure { folder, uid } => {
                self.fetch_structure(store, folder, uid).await;
                Ok(())
            }
            Command::Connect => Ok(()),
            Command::SyncFolder { folder } => self.sync_one(store, folder).await,
            Command::Upload { upload } => {
                // boxed: not part of every command's future
                let outcome = Box::pin(self.upload(store, &upload)).await;
                self.uploaded(&upload, &outcome);
                outcome?;
                self.sync_one(store, upload.folder()).await
            }
            Command::Background { reply } => {
                let _ = reply.send(self.background_slice(store).await);
                Ok(())
            }
            Command::Barrier { reply } => {
                let _ = reply.send(());
                Ok(())
            }
            Command::SetFlag { folder, uids, flag, on } => {
                self.set_flag_or_take_back(store, folder, &uids, flag, on).await
            }
            Command::FetchUids { folder, uids } => {
                let client = self.client(store).await?;
                pe_sync::fetch_uids(client, store, folder, &uids).await?;
                // their first words and search text, as for new mail
                self.more_background_work();
                self.emit(Event::FolderChanged {
                    account: self.account,
                    folder,
                });
                Ok(())
            }
            Command::SetFlags {
                folder,
                uids,
                add,
                remove,
            } => {
                self.change_flags_or_take_back(store, folder, &uids, &add, &remove, Undone::Flag { flag: "", on: true })
                    .await
            }
            Command::Move {
                folder,
                uids,
                to,
                removed,
            } => {
                let moved = match self.client(store).await {
                    Ok(client) => move_message(client, store, folder, &uids, to)
                        .await
                        .map_err(Failure::from),
                    Err(failure) => Err(failure),
                };
                let became = self.restore_on_failure(store, folder, &removed, Undone::Moved(to), moved)?;
                // the message shows up in the folder it went to, with its source when it was downloaded
                let synced = self.sync_one(store, to).await;
                store.adopt_moved_sources(folder, to, &uids, &became)?;
                synced
            }
            Command::UndoMoves { moves } => self.undo_moves(store, moves).await,
            Command::Archive { folder, uids, removed } => {
                let archived = self.archive(store, folder, &uids, &removed).await;
                self.restore_on_failure(store, folder, &removed, Undone::Archived, archived)
            }
            Command::Copy { folder, uids, to } => {
                copy_messages(self.client(store).await?, store, folder, &uids, to).await?;
                // the copy shows up in the folder it went to
                self.sync_one(store, to).await
            }
            Command::Expunge { folder, uids, removed } => {
                let expunged = match self.client(store).await {
                    Ok(client) => expunge_messages(client, store, folder, &uids)
                        .await
                        .map_err(Failure::from),
                    Err(failure) => Err(failure),
                };
                self.restore_on_failure(store, folder, &removed, Undone::Deleted, expunged)?;
                // gone for good: their sources too
                Ok(store.adopt_moved_sources(folder, folder, &uids, &[])?)
            }
            Command::Append { folder, raw, date } => {
                let path = store.folder(folder)?.info.path;
                self.client(store).await?.append(&path, &raw, &["\\Seen"], date).await?;
                self.sync_one(store, folder).await
            }
            Command::CreateFolder { parent, name } => {
                let client = self.client(store).await?;
                let namespace = client.namespace().cloned();
                let path = pe_sync::new_folder_path(store, self.account, parent, &name, namespace.as_ref())?.map_err(
                    |refusal| Failure {
                        told: false,
                        sign_in: None,
                        kind: FailureKind::Other,
                        message: crate::folder_refusal(&refusal),
                    },
                )?;
                pe_sync::create_folder(self.client(store).await?, &path).await?;
                self.sync_folder_list(store).await?;
                if let Some(folder) = store.find_folder(self.account, &path)? {
                    self.emit(Event::FolderCreated {
                        account: self.account,
                        folder: folder.id,
                    });
                }
                Ok(())
            }
            Command::RenameFolder { folder, path } => {
                pe_sync::rename_folder(self.client(store).await?, store, folder, &path).await?;
                self.sync_folder_list(store).await
            }
            Command::DeleteFolder { folder } => {
                pe_sync::delete_folder(self.client(store).await?, store, folder).await?;
                self.sync_folder_list(store).await
            }
            Command::Send {
                outgoing,
                not_before,
                undoable,
                keys,
            } => self.send(store, *outgoing, not_before, undoable, keys).await,
            Command::SaveDraft {
                outgoing,
                automatic,
                keys,
            } => self.save_draft(store, *outgoing, automatic, keys).await,
            Command::ApplyRules { folder, rule } => {
                let uids = store.uids(folder)?;
                // the rule chosen runs even while it is turned off: it was asked for
                let rules: Vec<pe_store::Rule> = store
                    .rules()?
                    .into_iter()
                    .filter(|r| rule.is_none_or(|id| r.id == id))
                    .map(|r| pe_store::Rule { enabled: true, ..r })
                    .collect();
                Box::pin(self.apply_rules(store, folder, &uids, &rules)).await?;
                Ok(())
            }
            Command::RemoveDraft { message_id, agent } => {
                if agent && store.draft_taken(&message_id)? {
                    return Ok(());
                }
                let account = self.account;
                self.remove_draft_of(store, account, &message_id).await;
                Ok(())
            }
        }
    }

    /// Sets or clears `flag` of the messages `uids` of `folder` on the server, as the store has them already
    /// ([`Worker::change_flags_or_take_back`])
    async fn set_flag_or_take_back(
        &mut self,
        store: &mut Store,
        folder: FolderId,
        uids: &[u64],
        flag: &'static str,
        on: bool,
    ) -> Result<(), Failure> {
        let (add, remove): (&[&str], &[&str]) = if on { (&[flag], &[]) } else { (&[], &[flag]) };
        self.change_flags_or_take_back(store, folder, uids, add, remove, Undone::Flag { flag, on })
            .await
    }

    /// Flags added to messages of a folder on the server and others taken away, as the store has them already and
    /// owes them ([`Store::change_flags_owed`]): no longer owed once the server did it; taken back in the store when
    /// it refused, with `undone` saying so; still owed when the connection failed, and sent again before the folder's
    /// next sync ([`Worker::pay_owed`])
    async fn change_flags_or_take_back(
        &mut self,
        store: &mut Store,
        folder: FolderId,
        uids: &[u64],
        add: &[&str],
        remove: &[&str],
        undone: Undone,
    ) -> Result<(), Failure> {
        let changed = match self.client(store).await {
            Ok(client) => pe_sync::change_flags(client, store, folder, uids, add, remove)
                .await
                .map_err(Failure::from),
            Err(failure) => Err(failure),
        };
        match changed {
            Ok(()) => Ok(store.paid(folder, uids, add, remove)?),
            Err(failure) if failure.kind == FailureKind::Other => {
                let flags: Vec<&str> = add.iter().chain(remove).copied().collect();
                store.forgive(folder, uids, &flags)?;
                store.change_flags_many(folder, uids, remove, add)?;
                self.emit(Event::FolderChanged {
                    account: self.account,
                    folder,
                });
                Err(self.undone(store, folder, uids.len(), undone, failure))
            }
            other => other,
        }
    }

    /// What the server still owes of `folder` ([`Store::owed`]: changes made while the connection failed or there
    /// was none) sent before it is synced, so the sync starts from the user's changes
    async fn pay_owed(&mut self, store: &mut Store, folder: FolderId) -> Outcome {
        let mut ways: std::collections::BTreeMap<(String, bool), Vec<u64>> = std::collections::BTreeMap::new();
        for owed in store.owed(folder)? {
            ways.entry((owed.flag, owed.on)).or_default().push(owed.uid);
        }
        for ((flag, on), uids) in ways {
            let seen = flag.eq_ignore_ascii_case("\\Seen");
            let undone = Undone::Flag {
                flag: if seen { "\\Seen" } else { "" },
                on,
            };
            let (add, remove): (&[&str], &[&str]) = if on { (&[&flag], &[]) } else { (&[], &[&flag]) };
            self.change_flags_or_take_back(store, folder, &uids, add, remove, undone)
                .await?;
        }
        Ok(())
    }

    /// The rows taken out of the store for a command back in it, with their sources, when the command failed
    /// (offline, refused), so they are not lost from view while they are still on the server; [`Event::ActionUndone`]
    /// says so and why. A refusal is told by that alone; a failure of the connection is told as before too.
    fn restore_on_failure<T>(
        &mut self,
        store: &mut Store,
        folder: FolderId,
        removed: &[pe_store::MessageInfo],
        undone: Undone,
        outcome: Result<T, Failure>,
    ) -> Result<T, Failure> {
        let Err(failure) = outcome else {
            return outcome;
        };
        store.add_messages(folder, removed)?;
        let uids: Vec<u64> = removed.iter().map(|m| m.uid).collect();
        store.restore_moved_sources(folder, &uids)?;
        // selected again where they are, as what Undo brings back is
        self.ctx
            .restored
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(crate::selection::Back::There(folder, uids));
        self.emit(Event::FolderChanged {
            account: self.account,
            folder,
        });
        Err(self.undone(store, folder, removed.len(), undone, failure))
    }

    /// Tells the windows that the store took back what a command asked of `count` messages of `folder`, as the server
    /// did not do it: [`Event::ActionUndone`] with why. The failure to pass on: none to tell when the server refused
    /// ([`Failure::told`]), the connection's when it failed.
    fn undone(&self, store: &Store, folder: FolderId, count: usize, undone: Undone, failure: Failure) -> Failure {
        let name = |id: FolderId| {
            store
                .folder(id)
                .map(|f| crate::text::folder_name(&f.info))
                .unwrap_or_default()
        };
        let (text, to) = match undone {
            Undone::Moved(to) => (Text::UndoneMove, Some(to)),
            Undone::Deleted => (Text::UndoneDelete, None),
            Undone::Archived => (Text::UndoneArchive, None),
            Undone::Flag { flag, on } if flag.eq_ignore_ascii_case("\\Seen") => {
                (if on { Text::UndoneRead } else { Text::UndoneUnread }, None)
            }
            Undone::Flag { .. } => (Text::UndoneFlags, None),
        };
        let reason = failure.message.trim_end_matches('.').to_string();
        let said = crate::text::undone_text(
            text,
            count as u64,
            &to.map(name).unwrap_or_default(),
            &name(folder),
            &reason,
        );
        self.emit(Event::ActionUndone {
            account: self.account,
            folder,
            count: count as u64,
            text: said,
        });
        match failure.kind {
            FailureKind::Other => Failure::told(),
            _ => failure,
        }
    }

    /// Builds a message (its attachments read now), puts it in the Outbox and sends the Outbox
    async fn send(
        &mut self,
        store: &mut Store,
        outgoing: crate::Outgoing,
        not_before: Option<i64>,
        undoable: bool,
        keys: Option<Arc<crate::protect_out::OutgoingKeys>>,
    ) -> Outcome {
        let time = unix_now();
        let recipients = [outgoing.to.as_str(), outgoing.cc.as_str()]
            .iter()
            .filter(|list| !list.trim().is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(", ");
        let subject = outgoing.subject.clone();
        let draft = outgoing.message_id.as_deref().and_then(crate::compose::draft_id);
        let draft_account = outgoing.draft_account.unwrap_or(self.account);
        let message_id = outgoing.message_id.clone();
        let settings = self.sender(store, &outgoing)?;
        let built = build(settings, outgoing, time, crate::compose::message, keys).await?;
        store.queue(
            &pe_store::Queued {
                id: 0,
                account_id: self.account,
                envelope_from: built.envelope.from,
                envelope_to: built.envelope.to,
                subject,
                recipients,
                created: time,
                problem: None,
                not_before,
                message_id,
                undoable,
            },
            &built.raw,
        )?;
        self.emit(Event::OutboxChanged { account: self.account });
        // the Outbox has it now: its draft goes, whether it goes now or waits there
        if let Some(message_id) = draft {
            self.remove_draft_of(store, draft_account, &message_id).await;
        }
        self.send_outbox(store).await
    }

    /// Removes the drafts with `message_id` from the Drafts of `account`, this one or another (From changed after the
    /// draft was saved; a connection of that account's own, for this once), after the message is safe here. A
    /// failure is told, not passed on: what was asked for is done.
    async fn remove_draft_of(&mut self, store: &mut Store, account: AccountId, message_id: &str) {
        let outcome = if account == self.account {
            self.remove_drafts(store, message_id).await
        } else {
            self.sibling(account).remove_drafts(store, message_id).await
        };
        if let Err(failure) = outcome {
            self.fail(Failure {
                told: false,
                sign_in: None,
                kind: failure.kind,
                message: tr_args(Text::ErrorDraftNotRemoved, &[("reason", (&failure.message).into())]),
            });
        }
    }

    /// A worker for another account, for one piece of work on a connection of its own
    fn sibling(&self, account: AccountId) -> Worker {
        Worker::new(account, Role::Main, self.ctx.clone())
    }

    /// Saves a draft in the Drafts folder, in place of the copy saved before, through the uploader (upload.rs), which
    /// says how that went to the window it came from ([`Event::DraftSaved`])
    async fn save_draft(
        &mut self,
        store: &mut Store,
        outgoing: crate::Outgoing,
        automatic: bool,
        keys: Option<Arc<crate::protect_out::OutgoingKeys>>,
    ) -> Outcome {
        let message_id = outgoing.message_id.clone().unwrap_or_default();
        // an agent's draft the user saved after the agent's own check passed: the user's save is the one kept
        if outgoing.agent.is_some() && store.draft_taken(&message_id)? {
            return Ok(());
        }
        match self.draft_upload(store, outgoing, keys).await {
            Ok(upload) => {
                self.upload_apart(upload);
                Ok(())
            }
            Err(failure) => {
                self.emit(Event::DraftSaved {
                    account: self.account,
                    message_id,
                    problem: Some(failure.message.clone()),
                });
                // saved without being asked: the window says it, the main window has nothing to tell
                if automatic { Ok(()) } else { Err(failure) }
            }
        }
    }

    /// A draft built for the Drafts folder
    async fn draft_upload(
        &mut self,
        store: &mut Store,
        outgoing: crate::Outgoing,
        keys: Option<Arc<crate::protect_out::OutgoingKeys>>,
    ) -> Result<upload::Upload, Failure> {
        let drafts = crate::compose::drafts_folder(store, self.account)?.ok_or_else(|| Failure {
            told: false,
            sign_in: None,
            kind: FailureKind::Other,
            message: tr(Text::ErrorNoDrafts),
        })?;
        let message_id = outgoing.message_id.clone().unwrap_or_default();
        let moved_from = outgoing.draft_account.filter(|from| *from != self.account);
        let time = unix_now();
        let settings = self.sender(store, &outgoing)?;
        // an agent's draft says so in Drafts alone
        let agent = outgoing.agent.clone();
        let built = build(settings, outgoing, time, crate::compose::draft_message, keys).await?;
        let raw = match agent {
            Some(agent) => crate::compose::with_agent_header(built.raw, &agent),
            None => built.raw,
        };
        Ok(upload::Upload::Draft {
            drafts: drafts.id,
            raw,
            message_id,
            time,
            moved_from,
        })
    }

    /// Removes the drafts of a message sent: after a save of theirs that the uploader has yet to do, in its queue
    async fn remove_drafts(&mut self, store: &mut Store, message_id: &str) -> Outcome {
        let Some(drafts) = crate::compose::drafts_folder(store, self.account)? else {
            return Ok(());
        };
        if self.uploader.as_ref().is_some_and(|uploader| !uploader.is_closed()) {
            self.upload_apart(upload::Upload::RemoveDrafts {
                drafts: drafts.id,
                message_id: message_id.to_string(),
            });
            return Ok(());
        }
        let client = self.client(store).await?;
        pe_sync::remove_drafts(client, store, drafts.id, message_id).await?;
        self.sync_one(store, drafts.id).await
    }

    /// A message went out, but something after it did not work
    fn sent_but(&self, problem: String) {
        self.emit(Event::Failed {
            account: self.account,
            kind: FailureKind::Other,
            message: tr_args(Text::ErrorSentBut, &[("problem", (&problem).into())]),
        });
    }

    /// Sends what the Outbox has for this account, oldest first: each one the server takes leaves the Outbox and gets
    /// its copy in Sent. One it refuses stays with the reason; when the network fails the rest wait for the next try.
    async fn send_outbox(&mut self, store: &mut Store) -> Outcome {
        // a message that waits for its time is left for then (next_command wakes for it)
        let queued = store.outbox_due(self.account, unix_now())?;
        if queued.is_empty() {
            return Ok(());
        }
        // the Outbox of an account that is not signed in waits for the sign-in, as Compose's note says; the Outbox's
        // rows say why ([`crate::Core::outbox`])
        if self.signed_out() {
            return Ok(());
        }
        let account = store.account(self.account)?;
        let mut smtp = match self.smtp_connect(store, &account).await {
            Ok(smtp) => smtp,
            Err(failure) => {
                for message in &queued {
                    store.set_problem(message.id, &failure.message)?;
                }
                self.emit(Event::OutboxChanged { account: self.account });
                return Err(kept(failure, queued.len()));
            }
        };
        let mut failed = None;
        for message in queued {
            // deleted from the Outbox meanwhile
            let Some(raw) = store.queued_raw(message.id)? else {
                continue;
            };
            let envelope = pe_smtp::Envelope {
                from: message.envelope_from,
                to: message.envelope_to,
            };
            match smtp.send(&envelope, &raw).await {
                Ok(_) => {
                    // sent: whatever happens next, the others still go and this one is not counted as failed
                    let unqueued = store.unqueue(message.id);
                    // an answer to an invitation now counts as the user's (agents/invitations.rs)
                    if let Some(message_id) = &message.message_id {
                        let _ = store.invitation_reply_sent(message_id, unix_now());
                    }
                    self.emit(Event::MessageSent {
                        account: self.account,
                        subject: message.subject.clone(),
                    });
                    // a request to leave a mailing list by mail counts once it went (list_bar.rs)
                    if store
                        .unsubscribe_mail_sent(self.account, &envelope.to, unix_now())
                        .unwrap_or(false)
                    {
                        self.emit(Event::ListsChanged);
                    }
                    self.emit(Event::OutboxChanged { account: self.account });
                    if let Err(error) = unqueued {
                        self.sent_but(tr_args(
                            Text::ErrorSentStillInOutbox,
                            &[("error", (&error.to_string()).into())],
                        ));
                    }
                    if let Err(failure) = self.save_sent(store, raw, message.created) {
                        self.sent_but(tr_args(Text::ErrorSentNoCopy, &[("reason", (&failure.message).into())]));
                    }
                }
                Err(error) => {
                    let network = error.is_temporary() && matches!(error.kind(), pe_smtp::ErrorKind::Network);
                    let failure = Failure::from(error);
                    store.set_problem(message.id, &failure.message)?;
                    self.emit(Event::OutboxChanged { account: self.account });
                    failed = Some(failure);
                    // the connection is gone: the others wait for the next try
                    if network {
                        break;
                    }
                }
            }
        }
        smtp.quit().await;
        match failed {
            Some(failure) => Err(kept(failure, store.outbox_count(Some(self.account))?)),
            None => Ok(()),
        }
    }

    /// A connection to the SMTP server, signed in ([`Worker::signed_in`])
    async fn smtp_connect(
        &mut self,
        store: &mut Store,
        account: &pe_store::Account,
    ) -> Result<pe_smtp::Client, Failure> {
        let trust = self.ctx.trust.clone();
        let connect = |credentials| {
            let mut config = smtp_config(account, credentials);
            config.trust = trust.clone();
            pe_smtp::Client::connect(config)
        };
        let refused = |error: &pe_smtp::Error| error.kind() == pe_smtp::ErrorKind::Authentication;
        match self.signed_in(store, account, connect, refused).await {
            Ok(smtp) => Ok(smtp),
            Err(SignInError::Credentials(failure)) => Err(failure),
            Err(SignInError::Server(error)) => Err(scope_hint(Failure::from(error), account)),
        }
    }

    /// What `connect` makes with the account's credentials (an IMAP or SMTP connection, signed in). An access token
    /// kept from before that the server refuses (`refused`) is made again from the refresh token, once, before the
    /// refusal counts: a server may end a token's time early, or a sign-in elsewhere may have revoked it, while the
    /// refresh token is still good.
    async fn signed_in<T, E, F>(
        &mut self,
        store: &mut Store,
        account: &pe_store::Account,
        mut connect: impl FnMut(Credentials) -> F,
        refused: impl Fn(&E) -> bool,
    ) -> Result<T, SignInError<E>>
    where
        F: std::future::Future<Output = Result<T, E>>,
    {
        let oauth = matches!(account.settings.auth, pe_store::Auth::OAuth2(_));
        let (mut retried, mut waited) = (false, false);
        loop {
            let (credentials, fresh) = self
                .credentials(store, account)
                .await
                .map_err(SignInError::Credentials)?;
            self.fresh_sign_in = fresh;
            self.signed_in_with = match &credentials {
                Credentials::OAuth2 { access_token, .. } => Some(access_token.clone()),
                _ => None,
            };
            match connect(credentials).await {
                Err(error) if !fresh && !retried && refused(&error) => {
                    // whatever is kept: the next try is made with a token made for it, which counts as fresh
                    *self.access_token.lock().await = None;
                    retried = true;
                }
                // an access token made just now and refused ("AUTHENTICATE failed."): the provider may not know it
                // everywhere yet. Once more after a while, with the same token, before the account needs a sign-in
                Err(error) if fresh && oauth && !waited && refused(&error) => {
                    (retried, waited) = (true, true);
                    tokio::time::sleep(self.ctx.status.sign_in_retry).await;
                }
                connected => return connected.map_err(SignInError::Server),
            }
        }
    }

    /// The copy of a message sent, in Sent Items, through the uploader (upload.rs)
    fn save_sent(&mut self, store: &Store, raw: Vec<u8>, date: i64) -> Outcome {
        if let Some(sent) = store.special_folder(self.account, "\\Sent")? {
            self.upload_apart(upload::Upload::Sent {
                sent: sent.id,
                raw,
                date,
            });
        }
        Ok(())
    }

    /// How to log in, for IMAP and SMTP: the password, or for an OAuth account an access token made from its refresh
    /// token; and whether they are fresh: false for an access token kept from before, which the server may refuse
    /// though the refresh token is still good (revoked, its time cut short)
    async fn credentials(
        &mut self,
        store: &mut Store,
        account: &pe_store::Account,
    ) -> Result<(Credentials, bool), Failure> {
        // nothing to sign in with: the user gives a password or signs in again
        let no_secret = |text: Text| Failure {
            told: false,
            sign_in: Some(SignInReason::Refused),
            kind: FailureKind::Authentication,
            message: tr(text),
        };
        let user = account.settings.username.clone();
        let pe_store::Auth::OAuth2(provider) = &account.settings.auth else {
            let password = self
                .ctx
                .secrets
                .get(self.account)
                .ok_or_else(|| no_secret(Text::ErrorNoPassword))?;
            return Ok((Credentials::Password { user, password }, true));
        };
        let now = pe_oauth::now();
        // held while refreshing, so the other worker waits for this token rather than refreshing too
        let shared = self.access_token.clone();
        let mut access_token = shared.lock().await;
        if let Some((token, expires_at)) = &*access_token
            && *expires_at > now
        {
            let credentials = Credentials::OAuth2 {
                user,
                access_token: token.clone(),
            };
            return Ok((credentials, false));
        }
        let provider = self
            .ctx
            .oauth
            .resolve(provider, store, &self.ctx.secrets)
            .ok_or_else(|| Failure {
                told: false,
                sign_in: None,
                kind: FailureKind::Other,
                message: tr_args(
                    Text::ErrorProviderMissing,
                    &[("provider", (&provider.to_string()).into())],
                ),
            })?;
        // an access token is for the provider's own servers only
        let settings = &account.settings;
        if !settings.imap_host.eq_ignore_ascii_case(&provider.imap.host)
            || !settings.smtp_host.eq_ignore_ascii_case(&provider.smtp.host)
        {
            return Err(Failure {
                told: false,
                sign_in: None,
                kind: FailureKind::Other,
                message: tr(Text::ErrorProviderServers),
            });
        }
        // a new sign-in may come while a refresh is under way (reauthorize): then its refresh token is the one to use,
        // and the old one's answer neither refuses the account nor writes over it
        let mut tries = 0;
        let (tokens, refresh_token, generation) = loop {
            tries += 1;
            let generation = self.ctx.secrets.generation(self.account);
            let refresh_token = self
                .ctx
                .secrets
                .get(self.account)
                .ok_or_else(|| no_secret(Text::ErrorNoSignIn))?;
            match pe_oauth::refresh(&provider, &refresh_token).await {
                Ok(tokens) => break (tokens, refresh_token, generation),
                Err(_) if tries < 2 && self.ctx.secrets.generation(self.account) != generation => continue,
                Err(error) => {
                    let sign_in = match &error {
                        _ if !error.needs_sign_in() => None,
                        pe_oauth::OAuthError::NeedsAdmin(_) => Some(SignInReason::AdminConsent),
                        _ => Some(SignInReason::Refused),
                    };
                    return Err(Failure {
                        told: false,
                        // the provider did not answer the question: the refresh token is kept, tried again later
                        kind: match sign_in {
                            Some(_) => FailureKind::Authentication,
                            None => FailureKind::Network,
                        },
                        sign_in,
                        message: error.to_string(),
                    });
                }
            }
        };
        if let Some(new) = tokens.refresh_token.as_deref().filter(|new| *new != refresh_token) {
            // the provider rotated it: the old one may stop working; kept unless a new sign-in came meanwhile
            if let Err(error) = self.ctx.secrets.set_unless_changed(self.account, new, generation) {
                self.emit(Event::Failed {
                    account: self.account,
                    kind: FailureKind::Other,
                    message: tr_args(Text::ErrorSignInNotSaved, &[("error", (&error.to_string()).into())]),
                });
            }
        }
        *access_token = Some((tokens.access_token.clone(), tokens.expires_at));
        let credentials = Credentials::OAuth2 {
            user,
            access_token: tokens.access_token,
        };
        Ok((credentials, true))
    }

    async fn sync_all(&mut self, store: &mut Store) -> Outcome {
        self.sync_folders_and(store, |_| true).await
    }

    /// The folder tree from the server ([`Event::FoldersChanged`] when it changed), then the folders `which` picks.
    /// One folder the server refuses does not stop the others.
    async fn sync_folders_and(&mut self, store: &mut Store, which: impl Fn(&pe_store::Folder) -> bool) -> Outcome {
        let account = self.account;
        let before: Vec<_> = store.folders(account)?.into_iter().map(|f| f.info).collect();
        // the folder tree first, before any message: a new account shows its folders (and its Inbox in All Inboxes)
        // at once
        let folders = sync_folders(self.client(store).await?, store, account).await?;
        if folders.iter().map(|f| &f.info).ne(before.iter()) {
            self.emit(Event::FoldersChanged { account });
        }
        self.first_downloads_start(store, &folders).await;
        let outcome = self.sync_each(store, &folders, which).await;
        if self.ctx.first_downloads.account_ended(account) {
            self.emit(Event::DownloadProgress { account, folder: 0 });
        }
        outcome
    }

    /// Syncs the selectable `folders` `which` picks, in their order. One folder the server refuses does not stop the
    /// others.
    async fn sync_each(
        &mut self,
        store: &mut Store,
        folders: &[pe_store::Folder],
        which: impl Fn(&pe_store::Folder) -> bool,
    ) -> Outcome {
        let account = self.account;
        for folder in folders.iter().filter(|f| f.info.selectable && which(f)) {
            match self.sync_one(store, folder.id).await {
                Err(failure) if failure.kind == FailureKind::Other => {
                    self.ctx.first_downloads.refused(folder.id);
                    self.emit(Event::Failed {
                        account,
                        kind: failure.kind,
                        message: tr_args(
                            Text::ErrorInFolder,
                            &[
                                ("folder", (&folder.info.path).into()),
                                ("reason", (&failure.message).into()),
                            ],
                        ),
                    })
                }
                result => result?,
            }
        }
        Ok(())
    }

    /// Before the folders of a sync: when some of them have not been downloaded the first time, how many messages
    /// each has (STATUS), for the account's progress in the status bar ([`Event::DownloadProgress`]). A STATUS the
    /// server refuses leaves that folder's total unknown; a folder it refused this run is not asked again.
    async fn first_downloads_start(&mut self, store: &mut Store, folders: &[pe_store::Folder]) {
        let downloads = self.ctx.first_downloads.clone();
        let waiting: Vec<&pe_store::Folder> = folders
            .iter()
            .filter(|f| !pe_sync::first_download_done(f) && !downloads.was_refused(f.id))
            .collect();
        if waiting.is_empty() {
            return;
        }
        let mut totals = Vec::with_capacity(waiting.len());
        if let Ok(client) = self.client(store).await {
            for folder in waiting {
                match client.status(&folder.info.path).await {
                    Ok(status) => totals.extend(status.messages.map(|count| (folder.id, count))),
                    Err(pe_imap::Error::Refused { .. }) => {}
                    // the connection is gone: the sync of the folders says so
                    Err(_) => break,
                }
            }
        }
        downloads.account_started(self.account, totals);
        self.emit(Event::DownloadProgress {
            account: self.account,
            folder: 0,
        });
    }

    /// The folder tree from the server, after a folder was made, renamed or deleted: the new folders synced too
    async fn sync_folder_list(&mut self, store: &mut Store) -> Outcome {
        self.sync_folders_and(store, |folder| folder.state.uid_validity.is_none())
            .await
    }

    /// [`pe_sync::sync_folder`] of `folder`, its first download told to the windows as it goes: each batch stored as a
    /// `FolderChanged`, so the list fills, and how far it is as a [`Event::DownloadProgress`], also once it ended
    async fn sync_told(&mut self, store: &mut Store, folder: FolderId) -> Result<pe_sync::Report, Failure> {
        let (account, events, downloads) = (self.account, self.ctx.events.clone(), self.ctx.first_downloads.clone());
        let mut stored = None;
        let mut told = |progress: pe_sync::Progress| {
            downloads.progress(account, folder, progress);
            if stored.is_some_and(|done| progress.done > done) {
                events(Event::FolderChanged { account, folder });
            }
            stored = Some(progress.done);
            events(Event::DownloadProgress { account, folder });
        };
        let synced = match self.client(store).await {
            Ok(client) => pe_sync::sync_folder_with(client, store, folder, &mut told)
                .await
                .map_err(Failure::from),
            Err(failure) => Err(failure),
        };
        if self.ctx.first_downloads.folder_ended(folder) {
            self.emit(Event::DownloadProgress { account, folder });
        }
        synced
    }

    async fn sync_one(&mut self, store: &mut Store, folder: FolderId) -> Outcome {
        self.pay_owed(store, folder).await?;
        let before = store.folder(folder)?;
        let report = self.sync_told(store, folder).await?;
        if report != pe_sync::Report::default() {
            self.emit(Event::FolderChanged {
                account: self.account,
                folder,
            });
        }
        if report.added > 0 {
            self.more_background_work();
        }
        // new unread mail, above the UIDs the store knew: not with the first sync of the folder, nor after a reset,
        // which would call every message new
        if report.added > 0
            && !report.reset
            && let Some(next) = before.state.uid_next
        {
            // reactions first: taken out of the lists, announced as reactions, never moved by a rule
            let reacted = if crate::sender_cards_shown(&before.info) {
                let new = store.uids_from(folder, next)?;
                Box::pin(self.take_reactions(store, folder, &new)).await?
            } else {
                Vec::new()
            };
            // the message rules, on the Inbox's new mail read or not; what they keep quiet is not announced
            let rules = store.rules()?;
            let quiet =
                if before.info.path.eq_ignore_ascii_case("INBOX") && rules.iter().any(|r| r.applies_to(self.account)) {
                    let new = store.uids_from(folder, next)?;
                    Box::pin(self.apply_rules(store, folder, &new, &rules)).await?
                } else {
                    Vec::new()
                };
            let mut fresh = crate::watch::arrived(&before.info, store.unseen_from(folder, next)?);
            fresh.announced.retain(|m| !quiet.contains(&m.info.uid));
            self.read_ignored(store, folder, &fresh.read).await?;
            if let Some(newest) = fresh.announced.first() {
                let from = newest.info.sender().to_string();
                let count = fresh.announced.len();
                let watched = newest.mark == pe_store::ThreadMark::Watch;
                // an encrypted message says so, not its outer subject (often "..."), and has no code to offer
                let encrypted = newest.info.protection == pe_store::Protection::Encrypted;
                let subject = if encrypted {
                    pe_i18n::tr(pe_i18n::Text::ListEncrypted)
                } else {
                    newest.info.subject.clone()
                };
                let (title, mut text) = crate::text::new_mail_words(count, &from, &subject, watched);
                // a one-time code of a fresh message, named first when the app asks for it
                if !encrypted && let Some(code) = self.code_of_new(store, folder, newest).await {
                    text = crate::otp::notification_text(&code, &text);
                }
                self.emit(Event::NewMail {
                    account: self.account,
                    folder,
                    uid: newest.info.uid,
                    count,
                    from,
                    subject,
                    watched,
                    title,
                    text,
                });
            }
            // the newest reaction, as its own notification: a click opens the message it is for
            if let Some(newest) = reacted.last() {
                self.announce_reaction(newest, reacted.len());
            }
        }
        Ok(())
    }

    /// Runs `rules` over the messages `uids` of the Inbox `folder`: their text fetched first when a rule looks for
    /// words in it, then the flags set and the messages sent away, as the user's own commands would. Returns the UIDs
    /// not to announce as new mail.
    async fn apply_rules(
        &mut self,
        store: &mut Store,
        folder: FolderId,
        uids: &[u64],
        rules: &[pe_store::Rule],
    ) -> Result<Vec<u64>, Failure> {
        let rules: Vec<pe_store::Rule> = rules.iter().filter(|r| r.applies_to(self.account)).cloned().collect();
        if rules.is_empty() || uids.is_empty() {
            return Ok(Vec::new());
        }
        let needs_text = rules
            .iter()
            .any(|r| pe_store::Query::parse(&r.query, unix_now()).needs_text());
        if needs_text {
            self.index_new(store, folder, uids).await?;
        }
        let plans = crate::rules::plan(store, self.account, folder, uids, &rules)?;
        if plans.is_empty() {
            return Ok(Vec::new());
        }
        let quiet: Vec<u64> = plans.iter().filter(|(_, p)| p.quiet).map(|(uid, _)| *uid).collect();
        let pick = |want: &dyn Fn(&crate::rules::Plan) -> bool| -> Vec<u64> {
            plans.iter().filter(|(_, p)| want(p)).map(|(uid, _)| *uid).collect()
        };
        // the flags first, which the server keeps on the messages as they move
        let (junk_on, junk_off) = crate::junk_keywords(true);
        let junked = pick(&|p| matches!(p.away, Some(crate::rules::Away::Junk(_))));
        for (uids, add, remove) in [
            (pick(&|p| p.read), vec!["\\Seen"], vec![]),
            (pick(&|p| p.flag), vec!["\\Flagged"], vec![]),
            (junked, vec![junk_on], vec![junk_off]),
        ] {
            let changed = store.change_flags_owed(folder, &uids, &add, &remove)?;
            if !changed.is_empty() {
                let command = Command::SetFlags {
                    folder,
                    uids: changed,
                    add,
                    remove,
                };
                Box::pin(self.handle(store, command)).await?;
            }
        }
        // then where each goes, a command per destination
        let mut aways: Vec<crate::rules::Away> = plans.iter().filter_map(|(_, p)| p.away).collect();
        aways.sort();
        aways.dedup();
        for away in aways {
            let uids: Vec<u64> = plans
                .iter()
                .filter(|(_, p)| p.away == Some(away))
                .map(|(uid, _)| *uid)
                .collect();
            let removed = uids
                .iter()
                .filter_map(|&uid| store.message(folder, uid).ok().flatten().map(|m| m.info))
                .collect::<Vec<_>>();
            store.remove_moving_messages(folder, &uids)?;
            let command = match away {
                crate::rules::Away::Archive => Command::Archive { folder, uids, removed },
                crate::rules::Away::Move(to) | crate::rules::Away::Junk(to) | crate::rules::Away::Delete(to) => {
                    Command::Move {
                        folder,
                        uids,
                        to,
                        removed,
                    }
                }
            };
            Box::pin(self.handle(store, command)).await?;
        }
        self.emit(Event::FolderChanged {
            account: self.account,
            folder,
        });
        self.emit(Event::RulesApplied {
            account: self.account,
            count: plans.len(),
        });
        Ok(quiet)
    }

    /// Indexes the text of messages just arrived, for a rule that looks for words in it (the background does the rest
    /// later)
    async fn index_new(&mut self, store: &mut Store, folder: FolderId, uids: &[u64]) -> Result<(), Failure> {
        // a batch at a time, as the background does, and only what it has not indexed yet
        for chunk in uids.chunks(crate::search::TEXT_BATCH) {
            let wanted = chunk.to_vec();
            let pending = move |store: &Store, _: AccountId, _: usize| store.unindexed(folder, &wanted);
            self.index_texts(store, &pending).await?;
        }
        Ok(())
    }

    /// The one-time code of a message just arrived, for its notification: only when the app turned that on, for a fresh
    /// message outside Junk E-mail, Sent Items and Drafts, whose domain the provider says signed it (as the card asks).
    /// Its source (up to [`CODE_SOURCE_LIMIT`]) is downloaded for that; when the server does not answer in a few seconds
    /// it is announced without the code.
    async fn code_of_new(
        &mut self,
        store: &mut Store,
        folder: FolderId,
        newest: &pe_store::Message,
    ) -> Option<crate::otp::Code> {
        if !crate::otp::in_notifications() {
            return None;
        }
        let place = store.folder(folder).ok()?;
        if !crate::sender_cards_shown(&place.info) {
            return None;
        }
        let at = newest.info.internal_date.or(newest.info.date)?;
        if unix_now() - at > crate::otp::FRESH_FOR_NOTIFICATIONS {
            return None;
        }
        // a large message is not downloaded for its notification: one-time codes come in small ones
        if newest.info.size.is_some_and(|size| size > CODE_SOURCE_LIMIT) {
            return None;
        }
        let trusted = crate::authres::verifiers(store, self.account).ok()?;
        let uid = newest.info.uid;
        let client = self.client(store).await.ok()?;
        // never cut short once it is coming, which would leave the rest of the answer on the connection; a server that
        // does not start answering in time loses the connection, made again for the next command
        client.limit_next_answer(ANSWER_LIMIT);
        let source = fetch_source(client, store, folder, uid).await.ok()?;
        let message = pe_mime::parser::parse(&source).ok()?;
        crate::otp::of(&message, &trusted)
    }

    /// New mail of ignored conversations marked read, in the store and on the server, as Mark Read does
    async fn read_ignored(&mut self, store: &mut Store, folder: FolderId, uids: &[u64]) -> Outcome {
        if uids.is_empty() {
            return Ok(());
        }
        let changed = store.set_flag_many_owed(folder, uids, "\\Seen", true)?;
        if changed.is_empty() {
            return Ok(());
        }
        self.emit(Event::FolderChanged {
            account: self.account,
            folder,
        });
        self.set_flag_or_take_back(store, folder, &changed, "\\Seen", true)
            .await
    }

    /// Applies the changes the server reported during the last command; folders that only a
    /// sync can bring up to date are synced
    async fn apply_server_events(&mut self, store: &mut Store) -> Outcome {
        let mut resync = BTreeSet::new();
        loop {
            let event = if let Some(event) = self.held.take() {
                event
            } else {
                let Some((_, events)) = self.connection.as_mut() else {
                    return Ok(());
                };
                match events.try_recv() {
                    Ok(event) => event,
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        self.connection = None;
                        break;
                    }
                }
            };
            match apply_event(store, self.account, &event)? {
                Change::None => {}
                Change::Updated(folder) => self.emit(Event::FolderChanged {
                    account: self.account,
                    folder,
                }),
                Change::NeedsSync(folder) => {
                    resync.insert(folder);
                }
            }
        }
        for folder in resync {
            self.sync_one(store, folder).await?;
        }
        Ok(())
    }

    /// The connection, made when there is none, the server closed it, or it is from before the computer slept
    async fn client(&mut self, store: &mut Store) -> Result<&mut Client, Failure> {
        let wake = *self.ctx.wake.borrow_and_update();
        if self
            .connection
            .as_ref()
            .is_some_and(|(client, _)| client.is_closed() || wake != self.wake_seen)
        {
            self.connection = None;
        }
        if self.connection.is_none() {
            // read at each connect, so changed settings are used from the next connection on
            let account = store.account(self.account)?;
            let since = self.ctx.status.refusals(self.account);
            let connected = match self.connect(store, &account).await {
                Ok(client) => client,
                // nothing to sign in with, or the provider did not give an access token
                Err(SignInError::Credentials(failure)) => return Err(failure),
                Err(SignInError::Server(error)) => return Err(self.not_connected(error, &account).await),
            };
            self.ctx.status.connected(self.account, since);
            self.connection = Some(connected);
            self.wake_seen = wake;
            self.connections_made += 1;
            self.host = account.settings.imap_host;
        }
        Ok(&mut self.connection.as_mut().expect("connected").0)
    }

    /// What a connection the server did not give means: one that took the connection and then closed it, or said it
    /// has too many, lets the main worker (connected already) do this worker's work; one that can not be reached fails
    /// here at once
    async fn not_connected(&mut self, error: pe_imap::Error, account: &pe_store::Account) -> Failure {
        if error.is_connection_limit() || matches!(error, pe_imap::Error::Closed(_)) {
            self.connect_failed = Some(Instant::now());
            if error.is_connection_limit() {
                self.limited = self.connect_failed;
            }
        }
        let unreachable = error.is_mailbox_unreachable();
        let failure = Failure::from(error);
        if unreachable {
            return self.mailbox_unreachable(failure).await;
        }
        scope_hint(failure, account)
    }

    /// Exchange's "authenticated but not connected": a connection that failed, the next one made with a fresh token
    /// (the access token is let go); IMAP turned off only once it lasted ([`Status::mailbox_unreachable`])
    async fn mailbox_unreachable(&mut self, failure: Failure) -> Failure {
        self.forget_token_now().await;
        if !self.ctx.status.mailbox_unreachable(self.account, self.fresh_sign_in) {
            return failure;
        }
        Failure {
            kind: FailureKind::Authentication,
            sign_in: Some(SignInReason::ImapOff),
            ..failure
        }
    }

    /// A new IMAP connection, signed in ([`Worker::signed_in`])
    async fn connect(
        &mut self,
        store: &mut Store,
        account: &pe_store::Account,
    ) -> Result<(Client, UnboundedReceiver<ImapEvent>), SignInError<pe_imap::Error>> {
        let trust = self.ctx.trust.clone();
        let limit = self.role.response_limit();
        let connect = |credentials| {
            let mut config = imap_config(account, credentials);
            config.trust = trust.clone();
            if let Some(limit) = limit {
                config.timeouts.response = config.timeouts.response.min(limit);
            }
            Client::connect(config)
        };
        // IMAP turned off is no token to make again
        let refused = |error: &pe_imap::Error| error.kind() == ErrorKind::Authentication && !error.is_imap_disabled();
        self.signed_in(store, account, connect, refused).await
    }
}

/// Why [`Worker::signed_in`] did not sign in: no credentials to sign in with, or the server's answer
enum SignInError<E> {
    Credentials(Failure),
    Server(E),
}

/// Which messages [`Worker::index_texts`] fetches the text of: the store's `messages_to_index` or
/// `messages_without_snippet` for an account, a batch at most
pub(crate) type PendingTexts = dyn Fn(&Store, AccountId, usize) -> pe_store::Result<Vec<(i64, FolderId, u64)>> + Sync;

#[cfg(test)]
mod failure_tests {
    use super::*;

    #[test]
    fn failures_are_said_plainly() {
        let said = |kind, detail: &str| Failure::said(kind, detail.into()).message;
        assert_eq!(
            said(FailureKind::Authentication, "authentication failed: Login failed"),
            "the server did not accept the sign-in (Login failed)"
        );
        assert_eq!(
            said(FailureKind::Network, "Connection refused (os error 111)"),
            "the connection to the server failed (Connection refused)"
        );
        assert_eq!(
            said(FailureKind::Network, "the connection is closed"),
            "the connection is closed"
        );
        assert_eq!(said(FailureKind::Other, "the server refused X"), "the server refused X");
    }

    #[test]
    fn a_refused_smtp_sign_in_is_the_outboxs_not_the_accounts() {
        let refused = Failure::from(pe_smtp::Error::AuthenticationUnavailable);
        assert_eq!((refused.kind, refused.sign_in), (FailureKind::Authentication, None));
    }

    #[test]
    fn what_imap_says_of_a_refused_sign_in() {
        let login = |code: Option<&str>, text: &str| {
            Failure::from(pe_imap::Error::AuthenticationFailed {
                code: code.map(Into::into),
                text: text.into(),
            })
        };
        let refused = login(None, "Invalid credentials");
        assert_eq!(
            (refused.kind, refused.sign_in),
            (FailureKind::Authentication, Some(SignInReason::Refused))
        );
        assert_eq!(
            login(None, "Your account is not enabled for IMAP use.").sign_in,
            Some(SignInReason::ImapOff)
        );
        // said in a BYE too
        let bye = Failure::from(pe_imap::Error::Closed(Some(
            "IMAP access is disabled for your domain.".into(),
        )));
        assert_eq!(
            (bye.kind, bye.sign_in),
            (FailureKind::Authentication, Some(SignInReason::ImapOff))
        );
        // a busy server refuses no sign-in: a connection that failed, the account's token kept
        let busy = login(Some("UNAVAILABLE"), "Try later");
        assert_eq!((busy.kind, busy.sign_in), (FailureKind::Network, None));
        // nor does Exchange's back end that can not be reached, said as a connection that failed, in its words
        pe_i18n::set_language("en");
        let away = login(None, "User is authenticated but not connected.");
        assert_eq!((away.kind, away.sign_in), (FailureKind::Network, None));
        assert_eq!(
            away.message,
            "the connection to the server failed (User is authenticated but not connected.)"
        );
    }
}
