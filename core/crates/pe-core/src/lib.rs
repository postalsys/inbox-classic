//! The mail engine the C API wraps: accounts and their passwords, one sync worker per account,
//! and what the windows show, the folder tree, the message list and the message view.
//!
//! Each worker owns an IMAP connection and a connection to the store of its own; the windows read
//! through another one. SQLite in WAL mode lets them read while a worker writes. Work the
//! windows start runs on the workers and reports back as [`Event`]s, on a worker thread.
#![forbid(unsafe_code)]

mod activity;
pub mod agents;
pub mod appearance;
pub mod attachment_words;
mod authres;
pub mod autocrypt;
pub mod bimi;
pub mod book;
mod bounce;
pub mod calendar;
pub mod calendar_reply;
pub mod card_keys;
pub mod card_pictures;
mod compose;
pub mod compose_keys;
mod connections;
mod content_thread;
mod contentline;
pub mod conversation;
pub mod details;
mod export;
mod first_download;
mod fold;
pub mod inspect;
pub mod keys;
pub mod layout;
pub mod list_bar;
mod list_load;
mod list_view;
pub mod log;
mod lookup;
pub mod mailto;
pub mod omarchy;
pub mod opening;
pub mod otp;
pub mod pictures;
pub mod previews;
pub mod protect;
mod protect_out;
pub mod reactions;
mod reads;
mod requests;
mod rules;
mod search;
mod secrets;
mod selection;
pub mod senders;
pub mod setup;
mod shown;
mod sign_in_apps;
mod snippet;
mod status;
pub mod sync;
mod targets;
mod text;
pub mod timing;
pub mod transit;
pub mod tree;
mod undo_send;
pub mod unsubscribe;
pub mod updates;
pub mod vcard;
mod view;
mod watch;
mod worker;

use std::collections::HashMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub use list_view::{
    FIND_PAUSE_MS, LIST_DIM, LIST_GATHER_MS, LIST_LOADING_MS, LIST_PAGE, ListLoad, ListView, Reselect, Reselected,
    Reselection,
};
use pe_i18n::{Text, tr, tr_args};
use pe_net::Trust;
use pe_store::{Account, AccountId, AccountSettings, Folder, FolderId, Message, Sort, Store};
pub use pe_store::{Ahead, DEFAULT_LIMIT_MB, FlagColor};
pub use pe_store::{MessageRef, Scope, Search, Show, ThreadMark};
pub use selection::{Action, MarkRead, Selected, Summary, color_name};
pub use targets::{TargetKind, TargetRow};

use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

pub use compose::{ComposeError, Draft, DraftKind, Outgoing, address_label, autosave_wait};
use connections::Connection;
pub use export::{Exported, write_file};
pub use first_download::FirstDownload;
pub use lookup::{FindOutcome, PublishOutcome};
/// The words of the windows in the language in use
pub use pe_i18n as i18n;
/// The rules of the folder tree the windows show: how deep a folder is, and which stay as they are
pub use pe_sync::{is_special as is_fixed_folder, tree_depths};
use requests::Requests;
pub use secrets::PasswordStore;
use secrets::Secrets;
use sign_in_apps::{Discoveries, with_provider};
pub use sign_in_apps::{
    SecretChange, SignInAppEntry, SignInAppForm, SignInWith, builtin_name, builtin_off_text, register_hint,
};
pub use status::{
    AccountState, AccountStatus, AccountsSummary, CANNOT_CONNECT_AFTER, Prompt, SignInReason, StatusAction, TreeMark,
    backoff,
};
pub use text::{
    DOWNLOAD_LIMITS_MB, ReaderState, SEND_DELAYS, TEXT_SIZE_MEDIUM, TEXT_ZOOMS, account_label, account_shown_name,
    account_title, account_titles, default_account_name, download_limit_index, download_limit_text, downloading_text,
    folder_kind, folder_name, format_size, grouped, initials, list_counts, messages, protection_words, quoted_subject,
    reader_page, retry_note, saved_text, send_delay_index, send_delay_text, sentence, thread_count,
};
pub use view::{AttachmentView, MessageView, PartView, Protection, ProtectionView};
use worker::{Command, Role, Worker};

/// The stack of each of the core's worker threads
const WORKER_STACK: usize = 8 * 1024 * 1024;

/// The version of the core, which the About boxes show
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Which of an account's workers
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Main,
    /// The reader, ready before the first click
    Reader,
    /// A second reader, for a click during a large download
    Spare,
    Background,
}

impl Kind {
    fn role(self) -> Role {
        match self {
            Kind::Main => Role::Main,
            Kind::Reader | Kind::Spare => Role::Reader,
            Kind::Background => Role::Background,
        }
    }
}

/// The workers of the accounts (or their readers): the commands they take, and the task to stop
type Workers = Mutex<HashMap<AccountId, (UnboundedSender<Command>, tokio::task::AbortHandle)>>;

/// What the engine tells the windows. Delivered on a worker thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    SyncStarted {
        account: AccountId,
    },
    /// Settings sync read what the other computers wrote: the window answers with
    /// [`Core::settings_sync_continue`] and its app preferences
    SettingsSyncReady,
    /// Settings sync's state changed ([`Core::settings_sync_state`]), or a sync brought news for the window
    /// ([`Core::settings_sync_news`]), or a probe has its answer ([`Core::settings_sync_probe`])
    SettingsSyncChanged,
    SyncFinished {
        account: AccountId,
        /// What kept the sync from finishing (told by a `Failed` before), None when it did: the account is online
        failure: Option<FailureKind>,
    },
    /// The folder list of an account changed
    FoldersChanged {
        account: AccountId,
    },
    /// The messages of a folder, or their flags, changed
    FolderChanged {
        account: AccountId,
        folder: FolderId,
    },
    /// The first download of a folder of `account` went on, began or ended (`folder` 0: of the account, as its sync
    /// began or ended): the windows read [`Core::list_download`] for the list shown, [`Core::download_status_text`]
    /// for the status bar and the folder tree's marks again (first_download.rs). A batch stored comes with a
    /// `FolderChanged` too.
    DownloadProgress {
        account: AccountId,
        folder: FolderId,
    },
    /// The server's BODYSTRUCTURE of `folder`/`uid` the Message Inspector asked for is here, or could not be
    /// fetched: an open inspector of it takes it in ([`Core::refresh_inspection`]), a Copy BODYSTRUCTURE waiting for
    /// it copies it ([`Core::body_structure_to_copy`])
    StructureFetched {
        folder: FolderId,
        uid: u64,
    },
    /// The source of a message is in the store, [`Core::message_view`] can show it; for a large message, its text
    /// first ([`Core::message_downloading`] says so), the rest read from the store once it is there
    MessageReady {
        folder: FolderId,
        uid: u64,
    },
    /// The message opened ([`Core::open_message`]) could not be downloaded: `kind` and `message` say why. Opening it
    /// again tries again
    MessageFailed {
        folder: FolderId,
        uid: u64,
        kind: FailureKind,
        message: String,
    },
    /// The logo `request` ([`Core::logo_start`]) is drawn, or there was none: [`Core::logo_result`]
    LogoReady {
        request: u64,
    },
    /// The picture `request` of a row of the list ([`Core::picture_start`]) is drawn, or there was none:
    /// [`Core::picture_result`]
    PictureReady {
        request: u64,
    },
    /// The one-click unsubscribe `request` ([`Core::unsubscribe`]) is done, or failed for `problem`
    Unsubscribed {
        request: u64,
        problem: Option<String>,
    },
    /// A mailing list was asked to let the user go, or a request failed: the bars over the messages shown read
    /// [`Core::list_bar`] again
    ListsChanged,
    /// New unread mail came in the Inbox of `account` (`count` messages), or in a watched conversation in another folder
    /// of the user's ([`Core::mark_conversations`]), `uid` the newest, from `from` about `subject`
    NewMail {
        account: AccountId,
        folder: FolderId,
        uid: u64,
        count: usize,
        from: String,
        subject: String,
        /// The newest is in a watched conversation (Watch Conversation): announced even from a folder other than the
        /// Inbox, and the notification says so
        watched: bool,
        /// The notification's title and text, in the language in use: the apps show them as they are
        title: String,
        text: String,
    },
    /// The message rules sorted `count` messages of an account's new mail (or of its Inbox, applied there now)
    RulesApplied {
        account: AccountId,
        count: usize,
    },
    /// A message the user sent waits `seconds` in the Outbox before it goes, to be taken back ([`Core::undo_send`])
    SendWaiting {
        account: AccountId,
        subject: String,
        seconds: u64,
    },
    /// A message was sent, and is in the Sent folder when the account has one
    MessageSent {
        account: AccountId,
        subject: String,
    },
    /// The draft with `message_id` ([`Core::save_draft`]) is in the Drafts folder on the server, or was not saved
    /// for `problem`
    DraftSaved {
        account: AccountId,
        message_id: String,
        problem: Option<String>,
    },
    /// The servers of an address were looked up: [`Core::autoconfig_result`]
    AutoconfigDone {
        request: u64,
    },
    /// A check for a new version is done: [`Core::update_check_result`]
    UpdateChecked {
        request: u64,
    },
    /// OpenPGP keys were looked up, and what was found is in the key book already: [`Core::pgp_find_result`] gives
    /// the words to the window that asked. `learned` addresses got a key (used, or waiting for the user's decision):
    /// the windows that show keys read them again
    KeysFound {
        request: u64,
        learned: usize,
    },
    /// An own key was published: [`Core::pgp_publish_result`]
    KeyPublished {
        request: u64,
    },
    /// A sign-in in the browser finished: [`Core::sign_in_result`]
    SignInDone {
        request: u64,
    },
    /// The issuer of a sign-in app was checked: [`Core::sign_in_app_check_result`]
    SignInAppChecked {
        request: u64,
    },
    /// The view of a message is built: [`Core::message_view_result`]
    ViewReady {
        request: u64,
    },
    /// Something more came of the previews `request` of a message's attachment `attachment` (its description, a
    /// page, a refusal, or the end): [`Core::preview_file`]
    PreviewReady {
        request: u64,
        attachment: usize,
    },
    /// The picture a document server asked for ([`Core::preview_ask`]) is there, or will not be: answer the web view
    /// with [`Core::preview_answer`]
    PreviewAnswered {
        ask: u64,
    },
    /// The printout of a message with previews is made ([`Core::print_start`]): [`Core::print_result`] gives it
    PrintReady {
        request: u64,
    },
    /// The files a view showed as "Preparing…" (not described in time, [`MessageView::preparing`]) are described now:
    /// the window showing the view whose `preview_token` is `token` builds it again, keeping its scroll as after
    /// [`Core::preview_show`]. Said once a view, never for one whose previews ended ([`Core::previews_end`])
    PreviewsPrepared {
        token: String,
    },
    /// The app ended while a file's preview was drawn (it may have been a hostile file), so PDF previews are now off:
    /// [`Core::previews_notice`] says why and how to turn them on again
    PdfPreviewsOff,
    /// A message went into the Outbox, left it, or got a reason why it did not go
    OutboxChanged {
        account: AccountId,
    },
    /// What `account` shows of its sign-in and connection changed ([`Core::account_status`]): it needs a sign-in now
    /// or no longer, for another reason, or it can not connect or can again. The windows read its status, the status
    /// bar's text ([`Core::accounts_status_text`]) and the folder tree again. It comes before the `Failed` of the
    /// same refusal.
    AccountStateChanged {
        account: AccountId,
        /// The app shows its one dialog for the state now ([`AccountStatus::prompt`]), and while in the background a
        /// notification ([`AccountStatus::notification_title`]): the first time each kind of refusal comes since the
        /// account was last signed in or given a new password or sign-in. The only place the dialog comes from:
        /// `Failed` with `Authentication` is for the status bar alone.
        prompt: bool,
    },
    /// Work for an account failed; `kind` says what to do about it
    Failed {
        account: AccountId,
        kind: FailureKind,
        message: String,
    },
    /// An AI agent needs the user to answer: [`Core::agent_ask`] says what, [`Core::agent_answer`] answers
    AgentAsk {
        request: u64,
    },
    /// What agents did changed ([`Core::agent_log`])
    AgentLogChanged,
    /// Work under way, for the status bar: messages going to another account, how far it is ("Moving 3 of 12 messages
    /// to Archive...") and at the end what was done ("Moved 12 messages to Archive"); a large message opened, how far
    /// it is ("Downloading 4.2 MB of 15.0 MB") and that it is all here ("Downloaded 15.0 MB")
    Transferring {
        text: String,
    },
    /// A folder made with [`Core::create_folder`] is there, for a window waiting for it to choose it
    FolderCreated {
        account: AccountId,
        folder: FolderId,
    },
    /// Accounts were added other than through the account form (an import of a setup file): the folder list and
    /// every list of accounts read them again
    AccountsChanged,
    /// Settings changed other than through their window (an import of a setup file): the settings, trusted senders,
    /// sign-in apps and message rules read again
    SettingsChanged,
    /// The address book changed other than through its window (an import of a setup file)
    AddressBookChanged,
    /// The OpenPGP keys changed other than through their window (an import of a setup file)
    KeysChanged,
    /// A list loaded in the background ([`Core::list_load`]) is read: [`Core::list_load_result`]
    ListReady {
        request: u64,
    },
    /// A page of a list read in the background ([`Core::list_load_page`]): [`Core::list_load_result`]
    ListPageReady {
        request: u64,
    },
    /// The server did not do what the user asked of `count` messages of `folder` (a move, a delete, Mark All Read),
    /// so the store took the change back: the rows are as they were, and `text` says what and why, for a bar over the
    /// list
    ActionUndone {
        account: AccountId,
        folder: FolderId,
        count: u64,
        text: String,
    },
    /// What the user asked of messages in the background ([`Core::act_start`], [`Core::mark_read_start`]) is done in
    /// the store and handed to the server: `said` is what the status bar says, or why it was refused
    Acted {
        request: u64,
        said: std::result::Result<String, String>,
    },
    /// A draft or an attachment read off the window thread is there ([`Core::draft_start`],
    /// [`Core::attachment_start`] and their kin): [`Core::draft_result`], [`Core::attachment_result`],
    /// [`Core::open_attachment_result`]
    ReadDone {
        request: u64,
    },
}

/// What a failure asks of the user
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureKind {
    /// Not reachable now, try again later
    Network,
    /// TLS failed: a certificate or a missing STARTTLS to show
    Security,
    /// The password or token was refused, or there is none
    Authentication,
    /// The server refused something, or the local store failed
    Other,
}

#[derive(Debug)]
pub enum Error {
    Store(pe_store::Error),
    /// The account, folder or message is not there
    NotFound,
    /// The engine is shutting down
    Closed,
    /// A message that can not be sent as it is
    Compose(ComposeError),
    /// Something the system did not allow (a listener for a sign-in)
    Unavailable(String),
    /// A folder name or a folder that can not be used
    Folder(pe_sync::FolderRefusal),
    /// What was entered can not be used, and why
    Invalid(String),
    /// A sign-in app the accounts with these addresses sign in with
    InUse(Vec<String>),
    /// A sign-in app that is turned off for new accounts
    TurnedOff,
}

/// Why a folder name can not be, in words
pub(crate) fn folder_refusal(refusal: &pe_sync::FolderRefusal) -> String {
    match refusal {
        pe_sync::FolderRefusal::BadName => tr(Text::ErrorFolderName),
        pe_sync::FolderRefusal::Separator(separator) => {
            tr_args(Text::ErrorFolderSeparator, &[("separator", separator.into())])
        }
        pe_sync::FolderRefusal::Special => tr(Text::ErrorFolderSpecial),
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Store(error) => f.write_str(&tr_args(Text::ErrorStore, &[("error", (&error.to_string()).into())])),
            Error::NotFound => f.write_str(&tr(Text::ErrorNotFound)),
            Error::Closed => f.write_str(&tr(Text::ErrorClosed)),
            Error::Compose(error) => write!(f, "{error}"),
            Error::Unavailable(reason) => write!(f, "{reason}"),
            Error::Folder(refusal) => f.write_str(&folder_refusal(refusal)),
            Error::Invalid(reason) => f.write_str(reason),
            Error::InUse(accounts) => f.write_str(&tr_args(
                Text::ErrorInUse,
                &[("accounts", (&accounts.join(", ")).into())],
            )),
            Error::TurnedOff => f.write_str(&tr(Text::ErrorTurnedOff)),
        }
    }
}

impl std::error::Error for Error {}

impl From<pe_store::Error> for Error {
    fn from(error: pe_store::Error) -> Self {
        Error::Store(error)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

/// How long Print Conversation waits for the messages it downloads
const PRINT_WAIT: std::time::Duration = std::time::Duration::from_secs(60);

pub(crate) type EventSink = Arc<dyn Fn(Event) + Send + Sync>;

/// How many changes of folders a listener that falls behind may miss before it is told it missed some
const MAIL_CHANGES: usize = 256;

/// A change of the mail of an account, as [`Core::mail_changes`] tells it
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MailChange {
    /// The folder list of an account changed
    Folders(AccountId),
    /// The messages of a folder of an account, or their flags, changed
    Folder(AccountId, FolderId),
}

impl MailChange {
    fn of(event: &Event) -> Option<MailChange> {
        match event {
            Event::FoldersChanged { account } => Some(MailChange::Folders(*account)),
            Event::FolderChanged { account, folder } => Some(MailChange::Folder(*account, *folder)),
            _ => None,
        }
    }

    /// The account whose mail changed
    pub fn account(self) -> AccountId {
        match self {
            MailChange::Folders(account) | MailChange::Folder(account, _) => account,
        }
    }
}

/// The OAuth providers the engine signs in with: the built-in ones (with the client IDs of this build), or the
/// ones of [`Options::oauth_providers`] in their place
#[derive(Clone, Default)]
pub(crate) struct OAuthProviders(Arc<Vec<pe_oauth::Provider>>);

impl OAuthProviders {
    pub(crate) fn provider(&self, kind: pe_oauth::ProviderKind) -> pe_oauth::Provider {
        match self.0.iter().find(|p| p.kind == kind) {
            Some(provider) => provider.clone(),
            None => pe_oauth::Provider::builtin(kind),
        }
    }
}

/// How [`Core::reauthorize`] ended
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reauthorized {
    /// The account has the new sign-in, and syncs with it
    SignedIn,
    /// The browser signed in to another address: the account's state says so, nothing else changed
    OtherAddress,
}

/// What Next Unread does next, see [`Core::next_unread_step`]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NextUnread {
    /// Select this message of the list
    Message(MessageRef),
    /// Ask `question`, and on yes show `folder` and take the step again from its top
    Ask { folder: FolderId, question: String },
    /// No unread mail anywhere else
    None,
}

/// How many messages the worker threads, or fetches the References of, at a time in the background
pub(crate) const THREAD_BATCH: usize = 200;

/// A folder's path as the server names it (modified UTF-7) as the user reads it, each level decoded (`/` between
/// levels, as ImapKit and most servers separate them)
pub fn folder_path_decoded(path: &str) -> String {
    path.split('/').map(pe_imap::utf7::decode).collect::<Vec<_>>().join("/")
}

/// Newest first by date, the list's order out of the box
pub(crate) const NEWEST_FIRST: Sort = Sort {
    field: pe_store::SortField::Date,
    ascending: false,
};

/// What the main window selects when it opens, see [`Core::start_message`]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Start {
    /// All Inboxes rather than one folder
    pub all_inboxes: bool,
    /// The folder of the message, or the first account's Inbox when there is none
    pub folder: FolderId,
    /// The newest message, `None` when the list is empty
    pub uid: Option<u64>,
}

/// Whether the folder tree has All Inboxes above the accounts: with two or more of them
pub fn all_inboxes_shown(accounts: usize) -> bool {
    accounts >= 2
}

/// How the engine works with servers and passwords
#[derive(Clone, Default)]
pub struct Options {
    /// The certificates servers are checked against: the platform's, or `Trust::Pinned` ones for test servers
    /// and a self-hosted server whose certificate the user accepted (all accounts)
    pub trust: Trust,
    /// Where passwords are kept between runs; tests use [`PasswordStore::Memory`], so they never write to the
    /// Credential Manager of the user running them
    pub passwords: PasswordStore,
    /// OAuth providers in place of the built-in ones of the same kind (tests, a mock provider)
    pub oauth_providers: Vec<pe_oauth::Provider>,
    /// Where OpenPGP keys are looked up and published, in place of keys.openpgp.org and the domains' own directories
    /// (tests)
    pub pgp_servers: Option<pe_keys::Servers>,
    /// How long an OAuth account waits before its one more try when the server refused an access token made just now
    /// (None: 30 seconds; tests make it short)
    pub sign_in_retry: Option<std::time::Duration>,
}

pub struct Core {
    path: PathBuf,
    /// The store the windows read and change
    store: Mutex<Store>,
    /// Taken when closing
    runtime: Option<tokio::runtime::Runtime>,
    /// The worker of each account: where its commands go, and how to stop it in the middle of one
    workers: Workers,
    /// The readers of the accounts: their own connections that download the messages opened (`worker::Role::Reader`)
    readers: Workers,
    /// The background workers of the accounts: conversations and search text on connections of their own
    /// (`worker::Role::Background`)
    backgrounds: Workers,
    /// Wakes the background workers when new mail was stored
    nudges: Arc<worker::Nudges>,
    /// The messages opened since the app started
    opened: worker::Opened,
    /// The opens under way, and what each reader downloads now
    opening: Arc<worker::Opening>,
    /// The text shown first of the large messages being downloaded
    partials: worker::Partials,
    /// The servers' BODYSTRUCTUREs the Message Inspector asked for (inspect.rs)
    structures: worker::Structures,
    /// The second readers: a click during a large download goes to one (`worker::Worker::spare`)
    spares: Workers,
    /// The access token of each OAuth account, which its worker and its reader share
    tokens: worker::Tokens,
    /// How long opening messages took
    timings: timing::Timings,
    /// A new number each time the computer woke from sleep (or [`Core::woke`] was called): connections are made again
    wake: Arc<tokio::sync::watch::Sender<u64>>,
    /// The accounts whose main worker finished a sync, for their readers to connect after
    synced: Arc<worker::Synced>,
    secrets: Secrets,
    /// Settings sync (sync/run.rs)
    sync: sync::run::Runner,
    /// The OpenPGP certificates read from the store, each read once (keys.rs)
    pgp_certs: Arc<keys::CertCache>,
    /// Whether each key in use can encrypt, for the Address Book's key marks (keys.rs)
    pgp_marks: keys::MarkCache,
    trust: Trust,
    events: EventSink,
    /// Set when closing: no event is delivered after
    closed: Arc<AtomicBool>,
    /// The questions of AI agents waiting for the user (agents.rs)
    agent_asks: Mutex<agents::Asks>,
    /// The tickets of AI agents' dry runs of changes of many messages, by their ids (agents/bulk.rs)
    agent_tickets: Mutex<std::collections::HashMap<String, agents::Ticket>>,
    /// Grows each time what programs may do changes (agents.rs `agent_changes`)
    agent_changes: tokio::sync::watch::Sender<u64>,
    /// The folders whose mail changed, as the events tell the windows (agents' subscriptions, [`Core::mail_changes`])
    mail_changes: tokio::sync::broadcast::Sender<MailChange>,
    /// The attachments of the messages shown lately and the files written to open them (opening.rs)
    attachment_files: Arc<opening::Files>,
    /// Lookups of servers; None when the address has no domain
    autoconfig: Requests<Option<pe_autoconfig::Settings>>,
    /// Checks for a new version (updates.rs)
    updates: Requests<updates::Answer>,
    /// Where they ask in place of GitHub: tests
    updates_url: Mutex<Option<String>>,
    /// Lookups of OpenPGP keys and what they came to, learned once they end (lookup.rs)
    pgp_lookups: Requests<lookup::FindOutcome>,
    pgp_publishes: Requests<lookup::PublishOutcome>,
    /// The addresses whose keys are being looked up, each with its lookup: the compose window's "Looking for a key"
    pgp_looking: Mutex<HashMap<String, u64>>,
    pgp_servers: Mutex<Option<pe_keys::Servers>>,
    /// BIMI logos being drawn, as pixels once done
    logos: Requests<Option<Vec<u8>>>,
    /// The pictures of the list's rows being drawn, as pixels once done
    pictures: Requests<Option<Vec<u8>>>,
    /// The logos being downloaded, by their row: rows asking at once share one download
    logo_downloads: LogoDownloads,
    /// Message views built off the window thread: parsing, folding and sanitizing a large message takes a while
    views: Requests<Option<MessageView>>,
    /// The conversations the reading pane and the message windows showed lately: what is open in each
    conversations: conversation::Conversations,
    /// The connection the views built in the background look up and mark bounces with, opened by the first that
    /// needs it
    /// Sign-ins in the browser: the provider and the refresh token, or why not
    sign_ins: Requests<std::result::Result<SignedIn, String>>,
    /// Checks of a sign-in app's issuer, and the discovery documents they read
    checks: Requests<std::result::Result<pe_oauth::Discovered, String>>,
    discoveries: Discoveries,
    oauth: OAuthProviders,
    next_request: std::sync::atomic::AtomicU64,
    /// Why the last one-click request of a list failed this session, by its account and list ([`list_bar::Facts`])
    unsubscribe_failures: Mutex<HashMap<(AccountId, String), String>>,
    /// What Edit > Undo takes back (selection.rs)
    undo: Mutex<Option<selection::Undo>>,
    /// The message the user sent last while it waits to be taken back (undo_send.rs)
    last_sent: undo_send::LastSent,
    /// What the last Undo brought back and what the store took back of an action the server refused, for the window
    /// to select once it is there
    restored: selection::Restored,
    /// The store connections of the work done off the window thread (connections.rs)
    connections: connections::Connections,
    /// Lists loaded off the window thread (list_load.rs)
    list_loads: list_load::ListLoads,
    /// Drafts and attachments read off the window thread (reads.rs)
    reads: reads::Reads,
    /// Previews of attachments: the render thread and what it drew (previews.rs)
    previews: previews::Previews,
    /// The message each list showed last and the row of the folder tree chosen (shown.rs)
    shown: shown::Shown,
    /// The syncs and actions under way (activity.rs)
    activity: Arc<activity::Activity>,
    /// Whether each account is signed in and can connect (status.rs)
    status: Arc<status::Status>,
    /// How far the first downloads of new folders are (first_download.rs)
    first_downloads: Arc<first_download::FirstDownloads>,
}

impl Core {
    /// Opens the store at `path` (created when missing) and starts the engine. `events` is called
    /// on worker threads, never on the thread that called into the engine.
    pub fn open(path: impl AsRef<Path>, events: impl Fn(Event) + Send + Sync + 'static) -> Result<Core> {
        Self::open_with(path, Options::default(), events)
    }

    /// Like [`Core::open`], with other [`Options`]
    pub fn open_with(
        path: impl AsRef<Path>,
        options: Options,
        events: impl Fn(Event) + Send + Sync + 'static,
    ) -> Result<Core> {
        let path = path.as_ref().to_path_buf();
        let store = Store::open(&path)?;
        let secrets = Secrets::new(options.passwords, &store.profile_id()?);
        let trust = options.trust;
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("pe-worker")
            // a command's futures nest deep (a move taken back between accounts connects to the other account inside
            // it), and unoptimized builds keep large frames for each: the 2 MiB of tokio's own default ran out
            .thread_stack_size(WORKER_STACK)
            .enable_all()
            .build()
            .map_err(|_| Error::Closed)?;
        // the patterns that fold earlier messages compile meanwhile, not when the first message is shown
        runtime.spawn_blocking(fold::warm_up);
        runtime.spawn_blocking(clear_private_dirs);
        // what was cached before the search index read sources (an older version), on a connection of its own
        let indexed = path.clone();
        runtime.spawn_blocking(move || {
            if let Ok(mut store) = Store::open(&indexed) {
                let _ = search::index_pending(&mut store);
            }
        });
        let activity = Arc::new(activity::Activity::default());
        let tracked = activity.clone();
        let wake = Arc::new(tokio::sync::watch::Sender::new(0));
        runtime.spawn(worker::watch_sleep(wake.clone()));
        // what a move the app was in the middle of when it last ended left behind
        store.clear_moving_sources()?;
        // a file whose preview ended the app: PDF previews off, said once the core is open (on a worker thread)
        let pdfs_turned_off = previews::check_crash_markers(&path, &store);
        let closed = Arc::new(AtomicBool::new(false));
        let open = closed.clone();
        let (mail_changes, _) = tokio::sync::broadcast::channel(MAIL_CHANGES);
        let changed = mail_changes.clone();
        let events: EventSink = Arc::new(move |event| {
            tracked.saw(&event);
            if !open.load(Ordering::Acquire) {
                if let Some(change) = MailChange::of(&event) {
                    // nobody listening is no failure
                    let _ = changed.send(change);
                }
                events(event);
            }
        });
        let status = Arc::new(status::Status::new(
            events.clone(),
            log::Log::beside(&path),
            options.sign_in_retry.unwrap_or(status::SIGN_IN_RETRY),
        ));
        let core = Core {
            wake,
            synced: Arc::new(worker::Synced::new(Default::default())),
            path,
            store: Mutex::new(store),
            runtime: Some(runtime),
            workers: Mutex::default(),
            readers: Mutex::default(),
            backgrounds: Mutex::default(),
            nudges: Arc::default(),
            opened: worker::Opened::default(),
            opening: Arc::default(),
            partials: worker::Partials::default(),
            structures: worker::Structures::default(),
            spares: Mutex::default(),
            tokens: worker::Tokens::default(),
            timings: timing::Timings::default(),
            secrets,
            sync: Default::default(),
            pgp_certs: Default::default(),
            pgp_marks: Default::default(),
            trust,
            events,
            closed,
            agent_asks: Mutex::default(),
            agent_tickets: Mutex::default(),
            agent_changes: tokio::sync::watch::Sender::new(0),
            mail_changes,
            attachment_files: Arc::default(),
            autoconfig: Requests::default(),
            updates: Requests::default(),
            updates_url: Mutex::default(),
            pgp_lookups: Requests::default(),
            pgp_publishes: Requests::default(),
            pgp_looking: Mutex::default(),
            pgp_servers: Mutex::new(options.pgp_servers.clone()),
            logos: Requests::default(),
            pictures: Requests::default(),
            logo_downloads: Arc::default(),
            views: Requests::default(),
            conversations: Default::default(),
            sign_ins: Requests::default(),
            checks: Requests::default(),
            discoveries: Discoveries::default(),
            oauth: OAuthProviders(Arc::new(options.oauth_providers)),
            next_request: std::sync::atomic::AtomicU64::new(1),
            unsubscribe_failures: Mutex::default(),
            undo: Mutex::new(None),
            last_sent: Mutex::new(None),
            restored: Arc::default(),
            connections: Default::default(),
            list_loads: Default::default(),
            reads: Default::default(),
            previews: Default::default(),
            shown: Default::default(),
            activity,
            status,
            first_downloads: Arc::default(),
        };
        if pdfs_turned_off {
            let events = core.events.clone();
            core.runtime()?.spawn(async move { events(Event::PdfPreviewsOff) });
        }
        let _ = core.settings_sync_start();
        Ok(core)
    }

    /// The store connection of the code running on this thread: the windows' own, or the one of the background work
    /// running here ([`connections::on`])
    fn store(&self) -> connections::Held<'_> {
        let own = match connections::current() {
            Connection::Window => None,
            Connection::Lists => Some(&self.connections.lists),
            Connection::Reads => Some(&self.connections.reads),
            Connection::Actions => Some(&self.connections.actions),
            Connection::Pictures => Some(&self.connections.pictures),
        };
        // a panic while the store was held left nothing half written: transactions roll back
        match own.and_then(|own| connections::open(own, &self.path)) {
            Some(held) => held,
            None => connections::Held::Window(self.store.lock().unwrap_or_else(|poisoned| poisoned.into_inner())),
        }
    }

    fn runtime(&self) -> Result<&tokio::runtime::Runtime> {
        self.runtime.as_ref().ok_or(Error::Closed)
    }

    /// Delivers an event on a worker thread
    fn post(&self, event: Event) -> Result<()> {
        let events = self.events.clone();
        self.runtime()?.spawn(async move { events(event) });
        Ok(())
    }

    /// Adds an account, its password kept as the [`Options`] say
    pub fn add_account(&self, settings: &AccountSettings, password: &str) -> Result<AccountId> {
        self.add_account_with(settings, "", Some(password))
    }

    /// Adds an account named `account_name` in the folder list (when empty, by its provider or domain: "Gmail"),
    /// with its password or refresh token when there is one; without, it asks for it once it connects
    pub(crate) fn add_account_with(
        &self,
        settings: &AccountSettings,
        account_name: &str,
        password: Option<&str>,
    ) -> Result<AccountId> {
        let id = self.store().add_account(settings)?;
        let name = match account_name.trim() {
            "" => default_account_name(&settings.email),
            name => name.to_string(),
        };
        self.store().set_account_name(id, &name)?;
        // an account removed before may have had this id: its password goes, whatever happens to this one
        self.secrets.remove(id);
        if let Some(password) = password {
            self.keep_password(id, password);
        }
        Ok(id)
    }

    fn keep_password(&self, account: AccountId, password: &str) {
        // a refusal of the new one asks for the dialog again
        self.status.secret_changed(account);
        if let Err(error) = self.secrets.set(account, password) {
            // the password still works for this run
            let _ = self.post(Event::Failed {
                account,
                kind: FailureKind::Other,
                message: tr_args(Text::ErrorPasswordNotSaved, &[("error", (&error.to_string()).into())]),
            });
        }
    }

    /// How many flagged messages the Flagged row lists, of every account
    pub fn flagged_count(&self) -> Result<u64> {
        Ok(self.store().flagged_count()?)
    }

    /// How many messages are unread in the Inboxes of all accounts
    pub fn inbox_unread(&self) -> Result<u64> {
        Ok(self.store().inbox_unread()?)
    }

    /// The people whose address or name starts with what was typed, best first, for completing an address
    pub fn contacts(&self, typed: &str, limit: usize) -> Result<Vec<pe_store::Contact>> {
        Ok(self.store().contacts_matching(typed, limit)?)
    }

    /// Someone taken out of the completions for good
    pub fn forget_contact(&self, address: &str) -> Result<()> {
        Ok(self.store().forget_contact(address)?)
    }

    /// The signature of an account, as sanitized HTML; empty for none
    pub fn signature(&self, account: AccountId) -> Result<String> {
        Ok(self.store().signature(account)?)
    }

    /// Keeps a signature for an account, sanitized ([`pe_html::signature_html`]); empty for none
    pub fn set_signature(&self, account: AccountId, html: &str) -> Result<()> {
        Ok(self.store().set_signature(account, &pe_html::signature_html(html))?)
    }

    /// What a new message, reply or forward from an account starts with: an empty line, then its signature
    /// ([`pe_html::signature_block`]); empty without one
    pub fn signature_block(&self, account: AccountId) -> Result<String> {
        Ok(pe_html::signature_block(&self.signature(account)?))
    }

    /// Sets the account's own name for the folder list ("Gmail"); empty for the name on its mail
    pub fn set_account_name(&self, account: AccountId, name: &str) -> Result<()> {
        Ok(self.store().set_account_name(account, name)?)
    }

    /// Trusts the sender `value` (an address, or with `domain` a whole domain): their pictures load by themselves
    /// when the provider confirms the message is theirs
    pub fn trust_sender(&self, value: &str, domain: bool) -> Result<()> {
        Ok(self.store().trust_sender(value, domain)?)
    }

    pub fn untrust_sender(&self, id: i64) -> Result<()> {
        Ok(self.store().untrust_sender(id)?)
    }

    /// The trusted senders, for Options' list
    pub fn trusted_senders(&self) -> Result<Vec<pe_store::TrustedSender>> {
        Ok(self.store().trusted_senders()?)
    }

    /// Options' "Show messages on a dark background when the system is dark": on until turned off
    pub fn dark_messages(&self) -> bool {
        self.store().dark_messages().unwrap_or(true)
    }

    /// Turns dark messages on or off, kept, and for the documents built from now on
    pub fn set_dark_messages(&self, on: bool) -> Result<()> {
        self.store().set_dark_messages(on)?;
        pe_html::set_dark(on);
        Ok(())
    }

    /// Lets the documents follow a dark window as the setting says: every app calls it once at start
    pub fn follow_dark_windows(&self) {
        pe_html::set_dark(self.dark_messages());
    }

    /// View > Text Size: the place of the size in use in [`TEXT_ZOOMS`], Medium until one is chosen
    pub fn text_size(&self) -> usize {
        self.store()
            .text_size()
            .ok()
            .flatten()
            .filter(|&size| size < TEXT_ZOOMS.len())
            .unwrap_or(TEXT_SIZE_MEDIUM)
    }

    pub fn set_text_size(&self, size: usize) -> Result<()> {
        if size >= TEXT_ZOOMS.len() {
            return Err(Error::NotFound);
        }
        Ok(self.store().set_text_size(size)?)
    }

    /// The zoom of the web views that show and write messages for [`Core::text_size`] (1.0 for Medium)
    pub fn text_zoom(&self) -> f64 {
        TEXT_ZOOMS[self.text_size()]
    }

    /// Settings' "Download messages ahead": recent ones up to 1 MB (the default), all, or only when opened
    pub fn download_ahead(&self) -> Result<pe_store::Ahead> {
        Ok(self.store().download_ahead()?)
    }

    /// Changes what is downloaded ahead; the background workers start on what it adds
    pub fn set_download_ahead(&self, ahead: pe_store::Ahead) -> Result<()> {
        self.store().set_download_ahead(ahead)?;
        self.more_to_download();
        Ok(())
    }

    /// "Keep at most [n] MB of downloaded messages for each account"
    pub fn download_limit_mb(&self) -> Result<u64> {
        Ok(self.store().download_limit_mb()?)
    }

    /// Changes the limit; the oldest sources go past it with the next batch of the background workers
    pub fn set_download_limit_mb(&self, megabytes: u64) -> Result<()> {
        self.store().set_download_limit_mb(megabytes)?;
        self.more_to_download();
        Ok(())
    }

    /// The background workers of the accounts look for work again
    fn more_to_download(&self) {
        for account in self.backgrounds.lock().unwrap_or_else(|p| p.into_inner()).keys() {
            worker::nudge(&self.nudges, *account);
        }
    }

    /// Options' "Download pictures in all messages"
    pub fn always_load_pictures(&self) -> Result<bool> {
        Ok(self.store().always_load_pictures()?)
    }

    pub fn set_always_load_pictures(&self, on: bool) -> Result<()> {
        Ok(self.store().set_always_load_pictures(on)?)
    }

    /// Puts `account` at `index` in the accounts' order (0 first), which the folder list and All Inboxes' rows follow
    pub fn move_account(&self, account: AccountId, index: usize) -> Result<()> {
        Ok(self.store().move_account(account, index)?)
    }

    /// Changes the settings of an account; how it signs in stays, only signing in again changes that
    pub fn update_account(&self, id: AccountId, settings: &AccountSettings) -> Result<()> {
        let mut settings = settings.clone();
        settings.auth = self.store().account(id)?.settings.auth;
        if let pe_store::Auth::OAuth2(name) = &settings.auth
            && let Some(provider) = self.oauth.resolve(name, &self.store(), &self.secrets)
        {
            settings = with_provider(&settings, &provider, &settings.auth);
        }
        self.store().update_account(id, &settings)?;
        // the worker connects again with the new settings
        self.stop_worker(id);
        Ok(())
    }

    pub fn remove_account(&self, id: AccountId) -> Result<()> {
        // now, not after its current command: a sync it was running would write into the next account that gets
        // this id
        for workers in self.all_workers() {
            if let Some((_, task)) = workers.lock().unwrap_or_else(|p| p.into_inner()).remove(&id) {
                task.abort();
            }
        }
        self.opening.forget(id);
        self.tokens.lock().unwrap_or_else(|p| p.into_inner()).remove(&id);
        self.status.forget(id);
        self.first_downloads.forget(id);
        self.store().remove_account(id)?;
        self.secrets.remove(id);
        Ok(())
    }

    pub fn set_password(&self, id: AccountId, password: &str) {
        self.keep_password(id, password);
    }

    pub fn account(&self, id: AccountId) -> Result<Account> {
        Ok(self.store().account(id)?)
    }

    pub fn accounts(&self) -> Result<Vec<Account>> {
        Ok(self.store().accounts()?)
    }

    pub fn folders(&self, account: AccountId) -> Result<Vec<Folder>> {
        Ok(self.store().folders(account)?)
    }

    pub fn messages(&self, folder: FolderId, sort: Sort, offset: u64, limit: u64) -> Result<Vec<Message>> {
        Ok(self.store().messages(folder, sort, offset, limit)?)
    }

    /// What the main window selects when it opens (`None` when there is no account or the first one has no Inbox
    /// yet): with two or more accounts All Inboxes and the newest message of every Inbox, with one its Inbox and its
    /// newest message (by date)
    pub fn start_message(&self) -> Result<Option<Start>> {
        let store = self.store();
        let accounts = store.accounts()?;
        let Some(account) = accounts.first() else {
            return Ok(None);
        };
        let Some(inbox) = store.find_folder(account.id, "INBOX")? else {
            return Ok(None);
        };
        let all_inboxes = all_inboxes_shown(accounts.len());
        let search = Search {
            scope: if all_inboxes {
                Scope::AllInboxes
            } else {
                Scope::Folder(inbox.id)
            },
            ..Default::default()
        };
        drop(store);
        let message = self.newest_found(&search)?;
        Ok(Some(Start {
            all_inboxes,
            folder: message.map_or(inbox.id, |m| m.folder),
            uid: message.map(|m| m.uid),
        }))
    }

    /// The newest message by date `search` finds, one a row whatever its conversations: one row read from the index
    /// of dates. What the window starts with, and a list come to with nothing remembered.
    pub(crate) fn newest_found(&self, search: &Search) -> Result<Option<MessageRef>> {
        let messages = search.ungrouped();
        let found = self.store().search(&messages, NEWEST_FIRST, 0, 1)?;
        Ok(found.first().map(|m| MessageRef {
            folder: m.folder_id,
            uid: m.info.uid,
        }))
    }

    /// A page of what `search` finds (Gmail's syntax, see [`pe_store::Query`]), in the order of `sort`
    pub fn search(&self, search: &Search, sort: Sort, offset: u64, limit: u64) -> Result<Vec<Message>> {
        let sort = self.list_sort(search, sort)?;
        let store = self.store();
        let mut rows = encrypted_lines(store.search(search, sort, offset, limit)?);
        store.add_reactions(&mut rows)?;
        Ok(rows)
    }

    /// [`Core::search`] read from a row next to the page or from the end of the list (`anchor`, see
    /// [`pe_store::Store::search_from`]): the same rows, found without going through those above them
    pub fn search_from(
        &self,
        search: &Search,
        sort: Sort,
        offset: u64,
        limit: u64,
        anchor: pe_store::Anchor,
    ) -> Result<Vec<Message>> {
        let sort = self.list_sort(search, sort)?;
        let store = self.store();
        let mut rows = encrypted_lines(store.search_from(search, sort, offset, limit, anchor)?);
        store.add_reactions(&mut rows)?;
        Ok(rows)
    }

    /// What the store holds now: equal values mean nothing was written in between, so what was read then is still so
    pub fn generation(&self) -> Result<pe_store::Generation> {
        Ok(self.store().generation()?)
    }

    /// How many messages [`Core::search`] finds, and how many of them are unread, grouped by conversation or not: the
    /// counts of the status bar. Those of whole folders (a folder, All Inboxes) from what the folders keep, those of a
    /// search counted from what it finds.
    pub fn count_search(&self, search: &Search) -> Result<(u64, u64)> {
        Ok(self.store().count_search(search)?)
    }

    /// How many rows the list of [`Core::search`] has: grouped by conversation one a conversation, otherwise one a
    /// message
    pub fn count_rows(&self, search: &Search) -> Result<u64> {
        Ok(self.store().count_rows(search)?)
    }

    /// [`Core::count_search`] and [`Core::count_rows`] together, as a list's load wants them: the messages, the unread
    /// ones and the rows (grouped, from one pass over what the search finds)
    pub fn count_list(&self, search: &Search) -> Result<(u64, u64, u64)> {
        Ok(self.store().count_list(search)?)
    }

    /// Where the message `uid` of `folder` is in what [`Core::search`] finds
    pub fn search_index(&self, search: &Search, sort: Sort, folder: FolderId, uid: u64) -> Result<Option<u64>> {
        let sort = self.list_sort(search, sort)?;
        Ok(self.store().search_index(search, sort, folder, uid)?)
    }

    /// Whether the list of `search` names whom its messages went to rather than who sent them, as Sent Items, Drafts,
    /// All Sent and All Drafts do; a search's results and All Inboxes name the sender. Its person column is then To,
    /// and a From sort is by the recipients.
    pub fn lists_recipients(&self, search: &Search) -> Result<bool> {
        use pe_imap::SpecialUse;
        if !search.text.trim().is_empty() {
            return Ok(false);
        }
        let folder = match search.scope {
            Scope::AllSent | Scope::AllDrafts => return Ok(true),
            Scope::Folder(folder) => folder,
            _ => return Ok(false),
        };
        let (_, info) = self.store().folder_info(folder)?;
        let special = info.special_use;
        Ok(matches!(
            special.as_deref().and_then(SpecialUse::from_flag),
            Some(SpecialUse::Sent | SpecialUse::Drafts)
        ))
    }

    /// `sort` as the list of `search` means it: by the person column, which is the recipients where
    /// [`Core::lists_recipients`]
    pub(crate) fn list_sort(&self, search: &Search, sort: Sort) -> Result<Sort> {
        if sort.field == pe_store::SortField::From && self.lists_recipients(search)? {
            return Ok(Sort {
                field: pe_store::SortField::To,
                ..sort
            });
        }
        Ok(sort)
    }

    /// The messages before and after the message `uid` of `folder` in the list `search` and `sort` make: what Previous
    /// and Next open, with one pass over the list. None when the message is not in that list (any more): a window
    /// keeps the pair it had then, so Next still goes on from where it was.
    #[allow(clippy::type_complexity)]
    pub fn neighbours(
        &self,
        search: &Search,
        sort: Sort,
        folder: FolderId,
        uid: u64,
    ) -> Result<Option<(Option<MessageRef>, Option<MessageRef>)>> {
        let sort = self.list_sort(search, sort)?;
        Ok(self.store().neighbours(search, sort, folder, uid)?)
    }

    /// The first unread message after the message `uid` of `folder` in the list `search` and `sort` make (from the top
    /// when `uid` is 0 or not in the list): what Next Unread opens. None when there is no unread one after it.
    pub fn next_unread(&self, search: &Search, sort: Sort, folder: FolderId, uid: u64) -> Result<Option<MessageRef>> {
        let sort = self.list_sort(search, sort)?;
        Ok(self.store().next_unread(search, sort, folder, uid)?)
    }

    /// The next folder after `folder` in the folder tree with unread mail, of its account and then of the accounts
    /// after it, around to the first (Junk E-mail and Deleted Items left out, as the counts of collapsed folders leave
    /// them out): where Next Unread goes on, after asking. None when no other folder has unread mail.
    pub fn next_unread_folder(&self, folder: FolderId) -> Result<Option<FolderId>> {
        // in the folder list's order: the Inboxes first
        let tree = self.folder_order()?;
        let start = tree.iter().position(|f| f.id == folder).map_or(0, |at| at + 1);
        // Junk E-mail and Deleted Items, the folders that can be emptied, do not count
        let counted = |f: &Folder| f.info.selectable && f.unread > 0 && !emptiable(&f.info);
        Ok((0..tree.len())
            .map(|step| &tree[(start + step) % tree.len()])
            .find(|f| f.id != folder && counted(f))
            .map(|f| f.id))
    }

    /// What Next Unread asks before it goes on to the folder `to`: "There are no more unread messages in Inbox." and,
    /// after a blank line, "Go to Archive, the next folder with unread messages?"
    pub fn next_unread_question(&self, from: FolderId, to: FolderId) -> Result<String> {
        let store = self.store();
        let accounts = store.accounts()?;
        let titles = account_titles(&accounts);
        let name = |id: FolderId| -> Result<String> {
            let folder = store.folder(id)?;
            let mut name = crate::text::folder_name(&folder.info);
            // with several accounts, which one's: as the folder list calls it
            if accounts.len() > 1
                && let Some(at) = accounts.iter().position(|a| a.id == folder.account_id)
            {
                name = format!("{name} ({})", titles[at]);
            }
            Ok(name)
        };
        Ok(tr_args(
            Text::NextUnreadQuestion,
            &[("folder", (&name(from)?).into()), ("next", (&name(to)?).into())],
        ))
    }

    /// One step of Next Unread from the message `uid` of `folder` (0 for none) in the list `search` and `sort` make: the
    /// next unread message of that list; else, when another folder has unread mail, that folder and the question to
    /// ask before going there (the window then shows that folder and takes the step again from its top); else nothing.
    pub fn next_unread_step(&self, search: &Search, sort: Sort, folder: FolderId, uid: u64) -> Result<NextUnread> {
        if let Some(found) = self.next_unread(search, sort, folder, uid)? {
            return Ok(NextUnread::Message(found));
        }
        // on from the folder the list shows, or from the message's when it shows several
        let from = match search.scope {
            Scope::Folder(shown) if search.text.trim().is_empty() => shown,
            _ => folder,
        };
        if from == 0 {
            return Ok(NextUnread::None);
        }
        Ok(match self.next_unread_folder(from)? {
            Some(next) => NextUnread::Ask {
                folder: next,
                question: self.next_unread_question(from, next)?,
            },
            None => NextUnread::None,
        })
    }

    /// Whether the message `uid` is (still) in `folder`, a single row looked up
    pub fn has_message(&self, folder: FolderId, uid: u64) -> Result<bool> {
        Ok(self.store().message(folder, uid)?.is_some())
    }

    /// The one folder the text of a search narrows it to (`in:sent`), by the name the app gives it; `None` for every
    /// folder
    pub fn search_place(text: &str) -> Option<String> {
        pe_store::Query::parse(text, 0).place_name()
    }

    /// How many messages the search does not know the text of yet: their text parts are fetched in the background,
    /// newest first, after each sync
    pub fn unindexed_count(&self) -> Result<u64> {
        Ok(self.store().unindexed_count()?)
    }

    /// One folder with its counts
    pub fn folder(&self, folder: FolderId) -> Result<Folder> {
        Ok(self.store().folder(folder)?)
    }

    /// Where a message is in the message list in this order
    pub fn message_index(&self, folder: FolderId, sort: Sort, uid: u64) -> Result<Option<u64>> {
        Ok(self.store().message_index(folder, sort, uid)?)
    }

    /// Unsubscribes from the mailing list of a message the one-click way (RFC 8058): a POST of
    /// `List-Unsubscribe=One-Click` to the address the message gives, without cookies, redirects not followed, in
    /// the background; [`Event::Unsubscribed`] follows with the request this returns, after the list's request is
    /// remembered (or why it failed) and [`Event::ListsChanged`] said so. Refused for a message that offers no one-click
    /// way ([`crate::unsubscribe::of`]), whose source is not in the store, or in a folder that shows no bar.
    pub fn unsubscribe(self: &Arc<Self>, folder: FolderId, uid: u64) -> Result<u64> {
        let (account, list) = self.stored_list(folder, uid)?;
        let Some(unsubscribe::Unsubscribe::OneClick { url }) = list.how else {
            return Err(Error::NotFound);
        };
        let request = self.next_request.fetch_add(1, Ordering::Relaxed);
        let events = self.events.clone();
        let core = Arc::downgrade(self);
        self.runtime()?.spawn(async move {
            let problem = unsubscribe::post(&url).await;
            let noted = problem.clone();
            connections::in_background(core, Connection::Actions, move |core| {
                core.list_answered(
                    account,
                    list.key.as_deref(),
                    pe_store::Asked::OneClick,
                    noted.as_deref(),
                );
            })
            .await;
            events(Event::Unsubscribed { request, problem });
        });
        Ok(request)
    }

    /// A list of `account` was asked `how`, and answered with `problem` (None when it took the request): remembered,
    /// or why not kept for its bar, and the bars told
    pub(crate) fn list_answered(
        &self,
        account: AccountId,
        list: Option<&str>,
        how: pe_store::Asked,
        problem: Option<&str>,
    ) {
        let Some(list) = list else {
            return;
        };
        let key = (account, list.to_string());
        let mut failures = self.unsubscribe_failures.lock().unwrap_or_else(|e| e.into_inner());
        match problem {
            None => {
                failures.remove(&key);
                drop(failures);
                // a store that can not write it shows the bar as before, which offers the request again
                let _ = self.store().note_unsubscribed(account, list, how, worker::unix_now());
            }
            Some(problem) => {
                failures.insert(key, problem.to_string());
            }
        }
        (self.events)(Event::ListsChanged);
    }

    /// A stored message's account and list, read from its header block; refused for a message whose source is not in
    /// the store, or in a folder that shows no bar (Junk E-mail, Sent Items, Drafts): neither the user nor an agent
    /// leaves a list from there
    pub(crate) fn stored_list(&self, folder: FolderId, uid: u64) -> Result<(AccountId, list_bar::List)> {
        let store = self.store();
        let (account, info) = store.folder_info(folder)?;
        if !sender_cards_shown(&info) {
            return Err(Error::NotFound);
        }
        let trusted = authres::verifiers(&store, account)?;
        // the header block is all it takes
        let start = store
            .source_start(folder, uid, view::MAX_HEADER_TEXT)?
            .ok_or(Error::NotFound)?;
        let message = pe_mime::parser::parse(&start).map_err(|_| Error::NotFound)?;
        Ok((account, list_bar::List::of(&message, &trusted)))
    }

    /// Why the last one-click request of `list` of `account` failed this session
    fn list_failure(&self, account: AccountId, list: &list_bar::List) -> Option<String> {
        let failures = self.unsubscribe_failures.lock().unwrap_or_else(|e| e.into_inner());
        failures.get(&(account, list.key.clone()?)).cloned()
    }

    /// The bar over a stored message of a mailing list, as it is now (after [`Event::ListsChanged`]); None when it has
    /// none, its source is not in the store, or its folder shows none
    pub fn list_bar(&self, folder: FolderId, uid: u64) -> Result<Option<list_bar::ListBar>> {
        let Ok((account, list)) = self.stored_list(folder, uid) else {
            return Ok(None);
        };
        let arrived = self.store().message(folder, uid)?.and_then(|m| m.info.internal_date);
        let failed = self.list_failure(account, &list);
        let facts = list_bar::Facts {
            shown_here: true,
            arrived,
            failed: failed.as_deref(),
            ..Default::default()
        };
        Ok(list_bar::bar_in(&self.store(), account, &list, facts))
    }

    /// The message to write to leave the list of a stored message by mail, its request remembered once a message to
    /// that address left the Outbox ([`pe_store::Store::unsubscribe_mail_sent`]); refused for a message whose list
    /// asks for no message
    pub fn unsubscribe_draft(&self, folder: FolderId, uid: u64) -> Result<Draft> {
        let (account, list) = self.stored_list(folder, uid)?;
        let Some(unsubscribe::Unsubscribe::Mail { link }) = &list.how else {
            return Err(Error::NotFound);
        };
        let draft = mailto::draft(link).ok_or(Error::NotFound)?;
        // the list's address: the link's first, where the message goes
        let address = pe_mime::parser::parse_addresses(&draft.to)
            .into_iter()
            .find_map(|address| match address {
                pe_mime::parser::ParsedAddress::Mailbox(mailbox) => Some(mailbox.address),
                _ => None,
            });
        if let (Some(key), Some(address)) = (&list.key, address) {
            self.store().note_unsubscribe_mail(account, key, &address)?;
        }
        Ok(draft)
    }

    /// The list's page of a stored message was opened in the browser to leave it: remembered, the bars told; refused
    /// for a message whose list has no such page
    pub fn unsubscribe_opened(&self, folder: FolderId, uid: u64) -> Result<()> {
        let (account, list) = self.stored_list(folder, uid)?;
        if !matches!(list.how, Some(unsubscribe::Unsubscribe::Web { .. })) {
            return Err(Error::NotFound);
        }
        self.list_answered(account, list.key.as_deref(), pe_store::Asked::Web, None);
        Ok(())
    }

    /// Looks up the servers of `email` in the background: [`Event::AutoconfigDone`] follows with the request
    /// this returns
    ///
    /// With `password`, a Microsoft Autodiscover server that asks for it (hosted Exchange) is answered, over https
    /// and only to the server that asked (see pe-autoconfig)
    pub fn autoconfig(&self, email: &str, password: Option<&str>) -> Result<u64> {
        let request = self.next_request.fetch_add(1, Ordering::Relaxed);
        let email = email.to_string();
        let credentials = password
            .filter(|p| !p.is_empty())
            .map(|password| pe_autoconfig::Credentials {
                user: None,
                password: password.to_string(),
            });
        let work = async move { pe_autoconfig::discover(&email, credentials.as_ref()).await };
        self.autoconfig
            .start(self.runtime()?, request, work, self.events.clone(), |request| {
                Event::AutoconfigDone { request }
            });
        Ok(request)
    }

    /// What a lookup found, once it is done and once: None for an address without a domain, a lookup that is
    /// still running, or an unknown request
    pub fn autoconfig_result(&self, request: u64) -> Option<pe_autoconfig::Settings> {
        self.autoconfig.take(request).flatten()
    }

    /// The BIMI logo of a message ([`bimi::of`]) drawn `size` pixels square, in the background:
    /// [`Event::LogoReady`] follows with the request this returns. The SVG of BIMI-Indicator is drawn as it is; one
    /// at a BIMI-Location is the list's logo of that address, downloaded once and kept (see [`Self::picture_start`]).
    /// Refused for a message without a logo the receiving server passed, or not downloaded yet.
    pub fn logo_start(self: &Arc<Self>, folder: FolderId, uid: u64, size: u32) -> Result<u64> {
        let start = self
            .store()
            .source_start(folder, uid, view::MAX_HEADER_TEXT)?
            .ok_or(Error::NotFound)?;
        let message = pe_mime::parser::parse(&start).map_err(|_| Error::NotFound)?;
        let logo = bimi::of_message(&message, &self.trusted(folder)?).ok_or(Error::NotFound)?;
        let request = self.next_request.fetch_add(1, Ordering::Relaxed);
        let logos = self.logo_source();
        let work = async move {
            let svg = match logo {
                bimi::Logo::Indicator(svg) => Some(svg),
                bimi::Logo::Location(url) => logos.svg(KeptLogo::At(url)).await,
            };
            svg.and_then(|svg| bimi::render(&svg, size))
        };
        self.logos
            .start(self.runtime()?, request, work, self.events.clone(), |request| {
                Event::LogoReady { request }
            });
        Ok(request)
    }

    /// The pixels of a drawn logo (BGRA, the alpha multiplied in, `size` x `size`), taken once; None when there was
    /// none to draw or it is not done
    pub fn logo_result(&self, request: u64) -> Option<Vec<u8>> {
        self.logos.take(request).flatten()
    }

    /// The picture of a row of the list (its key, [`senders::picture`]) drawn `size` pixels square, in the background:
    /// [`Event::PictureReady`] follows with the request this returns. A brand's logo is downloaded once and kept
    /// ([`pe_store::LOGO_KEPT_MS`]; a failure is not tried again for [`pe_store::LOGO_RETRY_MS`]), never a message at
    /// a time. Refused for a key that names no picture.
    pub fn picture_start(self: &Arc<Self>, key: u64, size: u32) -> Result<u64> {
        if let Some(card) = senders::contact_card(key) {
            return self.contact_picture_start(card, size);
        }
        let Some((senders::PictureKind::Logo, id)) = senders::picture_of(key) else {
            return Err(Error::NotFound);
        };
        let request = self.next_request.fetch_add(1, Ordering::Relaxed);
        let logos = self.logo_source();
        let work = async move {
            logos
                .svg(KeptLogo::Row(id))
                .await
                .and_then(|svg| bimi::render(&svg, size))
        };
        self.pictures
            .start(self.runtime()?, request, work, self.events.clone(), |request| {
                Event::PictureReady { request }
            });
        Ok(request)
    }

    /// Where the kept logos are read and written off the window thread
    fn logo_source(self: &Arc<Self>) -> LogoSource {
        LogoSource {
            core: Arc::downgrade(self),
            downloads: self.logo_downloads.clone(),
        }
    }

    /// A card's picture drawn `size` square for the list or the reading pane, as [`Core::picture_start`] draws one: its
    /// PNG read and drawn off the window thread, on the pictures' store connection; [`Event::PictureReady`] without
    /// pixels when the card has no picture (any more)
    fn contact_picture_start(self: &Arc<Self>, card: pe_store::CardId, size: u32) -> Result<u64> {
        let request = self.next_request.fetch_add(1, Ordering::Relaxed);
        let drawn = self.in_background(Connection::Pictures, move |core| {
            let (png, _) = core.store().card_picture(card).ok()??;
            card_pictures::bgra(&png, size)
        });
        let work = async move { drawn.await.flatten() };
        self.pictures
            .start(self.runtime()?, request, work, self.events.clone(), |request| {
                Event::PictureReady { request }
            });
        Ok(request)
    }

    /// The pixels of a drawn picture (BGRA, the alpha multiplied in, `size` x `size`), taken once; None when there was
    /// none to draw or it is not done
    pub fn picture_result(&self, request: u64) -> Option<Vec<u8>> {
        self.pictures.take(request).flatten()
    }

    /// Stops a lookup the user no longer waits for, and forgets it
    pub fn autoconfig_cancel(&self, request: u64) {
        self.autoconfig.cancel(request);
    }

    /// The provider this IMAP server belongs to, when it is one Inbox Classic signs in to with OAuth (every build has
    /// their clients)
    pub fn oauth_provider_for(&self, imap_host: &str) -> Option<pe_oauth::ProviderKind> {
        pe_oauth::ProviderKind::for_imap_host(imap_host)
    }

    /// Starts signing in with `with` for `email`: the page to open in the browser, and the request
    /// [`Event::SignInDone`] comes with once the browser came back or the time ran out. A sign-in app that is turned
    /// off can still sign in again an account that uses it; [`Core::add_signed_in_account`] refuses a new one.
    pub fn sign_in_begin(&self, with: SignInWith, email: &str) -> Result<(u64, String)> {
        self.sign_in_begin_with(with, email, pe_oauth::Prompt::Usual)
    }

    /// Starts signing in again for `account`, which signs in through the browser, as [`Core::sign_in_begin`] does
    /// with its own provider and address: the page to open and the request, whose [`Event::SignInDone`] the app
    /// answers with [`Core::reauthorize`] (then a sync). After the browser signed in to another address
    /// ([`SignInReason::OtherAddress`]) the provider is asked for its account picker. [`Error::NotFound`] for an account
    /// with a password.
    pub fn sign_in_again_begin(&self, account: AccountId) -> Result<(u64, String)> {
        let settings = self.store().account(account)?.settings;
        let with = SignInWith::of_auth_kind(&settings.auth).ok_or(Error::NotFound)?;
        let prompt = match self.status.state(account) {
            AccountState::SignInNeeded(SignInReason::OtherAddress(_)) => pe_oauth::Prompt::ChooseAccount,
            _ => pe_oauth::Prompt::Usual,
        };
        self.sign_in_begin_with(with, &settings.email, prompt)
    }

    fn sign_in_begin_with(&self, with: SignInWith, email: &str, prompt: pe_oauth::Prompt) -> Result<(u64, String)> {
        let provider = self.sign_in_provider(with)?;
        let sign_in = pe_oauth::SignIn::begin_with(provider.clone(), email, prompt)
            .map_err(|e| Error::Unavailable(e.to_string()))?;
        let url = sign_in.url.clone();
        let request = self.next_request.fetch_add(1, Ordering::Relaxed);
        let work = async move {
            let tokens = sign_in
                .finish(pe_oauth::SIGN_IN_TIMEOUT)
                .await
                .map_err(|e| e.to_string())?;
            let refresh_token = tokens.refresh_token.ok_or_else(|| tr(Text::SignInNoRefresh))?;
            let identity = tokens.identity.ok_or_else(|| tr(Text::SignInNoAccount))?;
            Ok(SignedIn {
                with,
                provider,
                refresh_token,
                identity,
            })
        };
        self.sign_ins
            .start(self.runtime()?, request, work, self.events.clone(), |request| {
                Event::SignInDone { request }
            });
        Ok((request, url))
    }

    /// How a sign-in ended: Ok when there is a refresh token to add an account with (kept for that), the reason
    /// otherwise (and the sign-in is forgotten)
    pub fn sign_in_result(&self, request: u64) -> std::result::Result<(), String> {
        let found = self.sign_ins.inspect(request, |result| match result {
            Ok(_) => (Ok(()), true),
            Err(reason) => (Err(reason.clone()), false),
        });
        found.unwrap_or_else(|| Err(tr(Text::SignInNotFinished)))
    }

    /// Stops a sign-in the user no longer waits for, and forgets it
    pub fn sign_in_cancel(&self, request: u64) {
        self.sign_ins.cancel(request);
    }

    /// A finished sign-in, taken
    fn take_sign_in(&self, request: u64) -> Result<SignedIn> {
        self.sign_ins.take(request).and_then(|r| r.ok()).ok_or(Error::NotFound)
    }

    /// Adds the account the sign-in `request` was for, named `name` (when empty, as its owner is named at the
    /// provider): the address is the one signed in to, whatever was typed before, and the servers are the
    /// provider's, so its access tokens go nowhere else
    pub fn add_signed_in_account(&self, request: u64, name: &str) -> Result<AccountId> {
        let signed_in = self.take_sign_in(request)?;
        if !self.sign_in_enabled(signed_in.with)? {
            return Err(Error::TurnedOff);
        }
        let pe_oauth::Identity { email, name: owner } = signed_in.identity;
        let name = Some(name.trim())
            .filter(|n| !n.is_empty())
            .map(str::to_string)
            .or(owner)
            .unwrap_or_else(|| email.clone());
        let settings = AccountSettings {
            name,
            email: email.clone(),
            username: email,
            ..Default::default()
        };
        let auth = pe_store::Auth::OAuth2(signed_in.with.auth_name());
        let account = self.add_account(
            &with_provider(&settings, &signed_in.provider, &auth),
            &signed_in.refresh_token,
        )?;
        self.signed_in(account)?;
        Ok(account)
    }

    /// `account` was signed in through the browser just now: a new grant, which settings sync carries to the other
    /// computers (a token the provider rotates later is not carried), and a line in the connection log
    fn signed_in(&self, account: AccountId) -> Result<()> {
        self.store()
            .set_account_signed_in_at(account, sync::stamp::now_millis() as i64)?;
        self.status.log(account, "signed in through the browser");
        Ok(())
    }

    /// Gives an OAuth account the refresh token of the finished sign-in `request` (Sign In Again), and syncs it.
    /// [`Reauthorized::OtherAddress`] when the browser signed in to another account: nothing changes but the account's
    /// state, whose bar says so ([`SignInReason::OtherAddress`]; its Try Again asks the provider for its account
    /// picker), so the app has nothing more to say. An error when the sign-in is not there or the store failed.
    pub fn reauthorize(&self, account: AccountId, request: u64) -> Result<Reauthorized> {
        let signed_in = self.take_sign_in(request)?;
        let current = self.store().account(account)?.settings;
        if !signed_in.identity.email.eq_ignore_ascii_case(&current.email) {
            self.status
                .refused(account, SignInReason::OtherAddress(signed_in.identity.email));
            return Ok(Reauthorized::OtherAddress);
        }
        let refresh_token = signed_in.refresh_token;
        let auth = pe_store::Auth::OAuth2(signed_in.with.auth_name());
        let settings = with_provider(&current, &signed_in.provider, &auth);
        self.store().update_account(account, &settings)?;
        self.stop_worker(account);
        self.keep_password(account, &refresh_token);
        self.signed_in(account)?;
        self.sync(account)?;
        Ok(Reauthorized::SignedIn)
    }

    /// The sync the apps' timer asks for every 10 minutes: as [`Core::sync`], but an account whose sign-in was
    /// refused is tried only once the back-off since the refusal is over ([`backoff`]: 10 minutes, 30, an hour, then
    /// every 4 hours), so a refused password is not tried again and again. Ok(false) when it was skipped for that.
    /// An account that can not connect is synced as always.
    pub fn sync_scheduled(&self, account: AccountId) -> Result<bool> {
        self.store().account(account).map_err(|_| Error::NotFound)?;
        if !self.status.scheduled_due(account) {
            return Ok(false);
        }
        self.sync(account).map(|()| true)
    }

    /// Syncs the folder list and every folder of an account, in the background: the user's own Send/Recv, tried at
    /// once whatever the account's state (the timer's is [`Core::sync_scheduled`])
    pub fn sync(&self, account: AccountId) -> Result<()> {
        self.activity.sync_asked(account);
        if let Err(error) = self.send_command(account, Command::Sync) {
            self.activity.forget(account);
            return Err(error);
        }
        // the reader connects after the first sync, ready for the first message opened; the background worker starts
        // then too
        self.send_to(Kind::Reader, account, Command::Connect)?;
        self.worker_of(Kind::Background, account).map(|_| ())
    }

    /// The computer woke from sleep, or the network changed: every connection is dropped and made again, the main
    /// workers sync. The core notices a sleep by itself; an app calls this when the system tells it about the network.
    pub fn woke(&self) {
        worker::tell_woke(&self.wake);
    }

    /// One message of a folder as the list shows it, None when the folder has no message with this UID
    pub fn message(&self, folder: FolderId, uid: u64) -> Result<Option<Message>> {
        Ok(self.store().message(folder, uid)?)
    }

    /// Gets the source of a message to the store, in the background, on the account's reader: a connection of its own,
    /// so it does not wait for a sync. [`Event::MessageReady`] follows, right away when it is cached, or
    /// [`Event::MessageFailed`] when it can not be downloaded
    pub fn open_message(&self, folder: FolderId, uid: u64) -> Result<()> {
        let (account, size, stored) = {
            let store = self.store();
            let (account, _) = store.folder_info(folder)?;
            let size = store.message(folder, uid)?.and_then(|m| m.info.size).unwrap_or(0);
            (account, size, store.has_source(folder, uid)?)
        };
        // a large download given to the reader is not waited for: the click goes to a second reader
        let reader = match self.opening.to_spare(account, folder, uid, size, stored) {
            true => Kind::Spare,
            false => Kind::Reader,
        };
        let sent = self.send_to(
            reader,
            account,
            Command::FetchSource {
                folder,
                uid,
                asked: std::time::Instant::now(),
            },
        );
        // not handed on: the reader was never given it
        if sent.is_err() && reader == Kind::Reader {
            self.opening.opened(account, folder, uid);
        }
        sent
    }

    /// Whether the reader of `account` waits with a connection of its own, so the next open needs no new one
    pub fn reader_ready(&self, account: AccountId) -> bool {
        self.opening.reader_ready(account)
    }

    /// Whether the last message opened came from the store, with no connection used: downloaded ahead
    pub fn last_open_from_store(&self) -> bool {
        self.timings.last_served() == Some(timing::Served::Store)
    }

    /// Whether a message's text is shown before the rest of it, which is still being downloaded: its attachments,
    /// Save As, View Source and Forward wait for it
    pub fn message_downloading(&self, folder: FolderId, uid: u64) -> bool {
        self.partials.get(folder, uid).is_some()
    }

    /// How long the last messages opened took, oldest first ([`timing::KEPT`] at most)
    pub fn open_timings(&self) -> Vec<timing::OpenTiming> {
        self.timings.all()
    }

    /// The source of a message and the date the server got it, for a view
    fn view_source(&self, folder: FolderId, uid: u64) -> Result<Option<ViewSource>> {
        let store = self.store();
        let (received, marked) = store
            .message(folder, uid)?
            .map_or((None, false), |m| (m.info.internal_date, m.info.bounce));
        // with the store at hand: trusted() takes it again
        let (account, place) = store.folder_info(folder)?;
        let trusted = authres::verifiers(&store, account)?;
        // a code in Junk E-mail may be bait, and one in Sent Items or Drafts is the user's own
        let codes = sender_cards_shown(&place);
        // pictures load by themselves for the senders the user trusts, or every message's; never in Junk E-mail
        let junk = place.special_use.as_deref() == Some("\\Junk");
        let always_pictures = store.always_load_pictures()?;
        // the list matters only where it can load pictures
        let trusted_senders = match junk || always_pictures {
            true => Vec::new(),
            false => store.trusted_senders()?,
        };
        // the text of a large message being downloaded, shown before the rest (worker/large.rs)
        let (source, first) = match store.source(folder, uid)? {
            Some(source) => (Some(Arc::new(source)), None),
            None => match self.partials.get(folder, uid) {
                Some(first) => (Some(Arc::new(first.source.clone())), Some(first)),
                None => (None, None),
            },
        };
        let ring = source.as_ref().and_then(|source| self.ring_for(&store, source));
        let list_failures = self
            .unsubscribe_failures
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .filter(|((of, _), _)| *of == account)
            .map(|((_, list), why)| (list.clone(), why.clone()))
            .collect();
        Ok(source.map(|source| ViewSource {
            source,
            ring,
            first,
            received,
            marked,
            trusted,
            codes,
            junk,
            always_pictures,
            trusted_senders,
            account,
            folder,
            uid,
            list_failures,
        }))
    }

    /// Whose verdicts in a message's headers (Authentication-Results) the account of the folder believes
    fn trusted(&self, folder: FolderId) -> Result<authres::Verifiers> {
        let store = self.store();
        Ok(authres::verifiers(&store, store.folder(folder)?.account_id)?)
    }

    /// The message as the preview shows it, None when its source is not in the store yet. Built on the calling
    /// thread, for tests and tools; the windows use [`Core::message_view_start`].
    pub fn message_view(&self, folder: FolderId, uid: u64, allow_remote_images: bool) -> Result<Option<MessageView>> {
        let Some(found) = self.view_source(folder, uid)? else {
            return Ok(None);
        };
        let view = finish_view(
            &found,
            allow_remote_images,
            &|| false,
            || Some(self.store()),
            // on a worker thread, as every event
            &|event| {
                let _ = self.post(event);
            },
            Some(self.preview_plan(&previews::PreviewSource::Stored { folder, uid })),
        );
        if let Some(view) = &view {
            self.remember_attachments(folder, uid, view);
        }
        Ok(view.map(|view| self.learned(view)))
    }

    /// A view taken by its window: what it said for Autocrypt learned now, with the key book at hand; its previews
    /// answered from now on
    fn learned(&self, mut view: MessageView) -> MessageView {
        self.previews_shown(&mut view);
        if let Some(seen) = view.autocrypt.take() {
            let _ = self.learn_autocrypt(&seen);
        }
        if let Some((folder, uid, text, subject)) = view.decrypted.take() {
            let store = self.store();
            if search::store_decrypted(&store, folder, uid, &text, subject.as_deref()).unwrap_or(false)
                && let Ok(found) = store.folder(folder)
            {
                drop(store);
                let _ = self.post(Event::FolderChanged {
                    account: found.account_id,
                    folder,
                });
            }
        }
        view
    }

    /// Builds the view of a message in the background: [`Event::ViewReady`] follows with the request this returns.
    /// Its source is read off the window thread too, on a store connection of the core's own; parsing, folding and
    /// sanitizing it follow there. Only [`Core::message_view_cancel`] of this request makes it give up between those
    /// steps: each reader (the reading pane, every message window) cancels its own view before it asks for another,
    /// so two readers of one message (dark messages turned on reloads both at once) each get theirs.
    pub fn message_view_start(self: &Arc<Self>, folder: FolderId, uid: u64, allow_remote_images: bool) -> Result<u64> {
        let request = self.next_request.fetch_add(1, Ordering::Relaxed);
        let events = self.events.clone();
        let work = self.in_background(Connection::Reads, move |core| {
            // listed as running from before the work starts until it is cancelled
            let dropped = || !core.views.is_running(request);
            if dropped() {
                return None;
            }
            let found = core.view_source(folder, uid).ok().flatten()?;
            let view = finish_view(
                &found,
                allow_remote_images,
                &dropped,
                || Some(core.store()),
                &*events,
                Some(core.preview_plan(&previews::PreviewSource::Stored { folder, uid })),
            );
            core.timings
                .view_built(found.folder, found.uid, std::time::Instant::now());
            if let Some(view) = &view {
                core.remember_attachments(found.folder, found.uid, view);
            }
            view
        });
        let work = async move { work.await.flatten() };
        self.views
            .start(self.runtime()?, request, work, self.events.clone(), |request| {
                Event::ViewReady { request }
            });
        Ok(request)
    }

    /// Builds the view of the conversation of the message `focus` in the background, opened at it: the whole
    /// conversation in the reading pane ([`conversation`]); the message alone when it is in no conversation of
    /// several messages or is signed or encrypted. [`Event::ViewReady`] follows with the request this returns, and
    /// [`Core::message_view_result`] gives the view, as for [`Core::message_view_start`]. The open messages whose
    /// source is not in the store are asked for ([`Core::open_message`]); the view lists them in
    /// [`conversation::ConversationInfo::waiting`], and the window builds it again when one is ready.
    pub fn conversation_view_start(
        self: &Arc<Self>,
        focus: pe_store::MessageRef,
        allow_remote_images: bool,
        newest_first: bool,
    ) -> Result<u64> {
        let request = self.next_request.fetch_add(1, Ordering::Relaxed);
        let events = self.events.clone();
        let work = self.in_background(Connection::Reads, move |core| {
            let dropped = || !core.views.is_running(request);
            if dropped() {
                return None;
            }
            core.build_conversation_view(focus, allow_remote_images, newest_first, &dropped, &*events)
        });
        let work = async move { work.await.flatten() };
        self.views
            .start(self.runtime()?, request, work, self.events.clone(), |request| {
                Event::ViewReady { request }
            });
        Ok(request)
    }

    /// [`Core::conversation_view_start`] on the calling thread, for tests and tools
    pub fn conversation_view(
        &self,
        focus: pe_store::MessageRef,
        allow_remote_images: bool,
        newest_first: bool,
    ) -> Option<MessageView> {
        let view = self.build_conversation_view(focus, allow_remote_images, newest_first, &|| false, &|event| {
            let _ = self.post(event);
        });
        view.map(|view| self.learned(view))
    }

    /// The conversation of `focus` as its view, built on this thread ([`Core::conversation_view_start`])
    fn build_conversation_view(
        &self,
        focus: pe_store::MessageRef,
        allow_remote_images: bool,
        newest_first: bool,
        dropped: &dyn Fn() -> bool,
        events: &dyn Fn(Event),
    ) -> Option<MessageView> {
        let (folder, uid) = (focus.folder, focus.uid);
        // a message's view with its attachments' previews; `timed` for the one the window waits for
        let build = |at: pe_store::MessageRef, pictures: bool, timed: bool| {
            let found = self.view_source(at.folder, at.uid).ok().flatten()?;
            let plan = self.preview_plan(&previews::PreviewSource::Stored {
                folder: at.folder,
                uid: at.uid,
            });
            let view = finish_view(&found, pictures, dropped, || Some(self.store()), events, Some(plan))?;
            if timed {
                self.timings.view_built(at.folder, at.uid, std::time::Instant::now());
            }
            self.remember_attachments(at.folder, at.uid, &view);
            Some(view)
        };
        let alone = || build(focus, allow_remote_images, true);
        // read with the store, which is let go before any view is built (building one takes it again)
        let found = {
            let store = self.store();
            store.message(folder, uid).ok().flatten().and_then(|message| {
                let thread = message.info.thread_id.filter(|thread| *thread > 0)?;
                let mut messages = store.conversation_messages(thread, folder).ok()?;
                // each row's reactions
                let _ = store.add_reactions(&mut messages);
                let account = store.folder_info(folder).map(|(account, _)| account).ok()?;
                let folders: HashMap<FolderId, pe_store::FolderInfo> = store
                    .folders(account)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|f| (f.id, f.info))
                    .collect();
                let own: std::collections::HashSet<String> = own_addresses(&store, account)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|address| address.to_lowercase())
                    .collect();
                Some((messages, folders, own, thread))
            })
        };
        let Some((messages, folders, own, thread)) = found else {
            return alone();
        };
        if messages.len() < 2 || !messages.iter().any(|m| m.at() == focus) {
            return alone();
        }
        let view = alone()?;
        let plan = self.conversations.plan(thread, messages, focus, newest_first);
        let mut views = HashMap::new();
        let mut waiting = Vec::new();
        for (message, open) in &plan.messages {
            let at = message.at();
            if !open || at == focus {
                continue;
            }
            if dropped() {
                return None;
            }
            // pictures with the conversation's ("Show pictures" is the conversation's), never a signed or
            // encrypted message's, whose pictures load on a click of its own
            let pictures = allow_remote_images && !conversation::protected(message);
            let shown = match build(at, pictures, false) {
                Some(shown) if pictures && shown.protection.is_some() => build(at, false, false),
                shown => shown,
            };
            match shown {
                Some(shown) => {
                    views.insert(at, shown);
                }
                None => waiting.push(at),
            }
        }
        self.ask_from_the_top(&waiting);
        let place = conversation::Place {
            home: folder,
            folders: &folders,
            own: &own,
        };
        Some(conversation::into_view(view, &plan, &place, views, waiting))
    }

    /// The open messages of a conversation still downloading (`waiting`, in the stack's order) asked for, the window
    /// building the view again as each comes: from the top of the stack down, as it is read. The reader fetches only
    /// the one asked for last of those waiting for it (the user's latest click), so the first is asked for last; and
    /// first as well, for a reader that takes the first request before the others are asked
    fn ask_from_the_top(&self, waiting: &[pe_store::MessageRef]) {
        let Some(&top) = waiting.first() else { return };
        for at in std::iter::once(top).chain(waiting.iter().rev().copied()) {
            let _ = self.open_message(at.folder, at.uid);
        }
    }

    /// A message of the conversation shown at `focus` clicked, its row or its frame (`index` its
    /// [`conversation::Entry::index`]): a folded one opens; either way it is selected. The message to show now, whose
    /// conversation view the window builds with [`Core::conversation_view_start`]; None when there is no such message.
    pub fn conversation_select(&self, focus: pe_store::MessageRef, index: usize) -> Option<pe_store::MessageRef> {
        self.conversations.select(self.thread_of(focus)?, index)
    }

    /// A message's arrow clicked: a folded one opens and is selected, an open one folds (the selection moves to the
    /// nearest open message when it was that one). The message to show now.
    pub fn conversation_toggle(&self, focus: pe_store::MessageRef, index: usize) -> Option<pe_store::MessageRef> {
        self.conversations.toggle(self.thread_of(focus)?, index)
    }

    /// Next (`step` 1) or Previous (-1) Message in Conversation: that message opened and selected. None at either end
    /// or outside a conversation.
    pub fn conversation_step(&self, focus: pe_store::MessageRef, step: isize) -> Option<pe_store::MessageRef> {
        self.conversations.step(self.thread_of(focus)?, step)
    }

    /// Open All Messages (`open`) or Fold All Messages (every one but the selected) in the conversation shown at
    /// `focus`. The message to show now, the same one.
    pub fn conversation_open_all(&self, focus: pe_store::MessageRef, open: bool) -> Option<pe_store::MessageRef> {
        self.conversations.open_all(self.thread_of(focus)?, open)
    }

    /// The folded middle's row clicked in the view of `focus`: every message has its row when the view is built again
    pub fn conversation_show_middle(&self, focus: pe_store::MessageRef) {
        if let Some(thread) = self.thread_of(focus) {
            self.conversations.show_middle(thread);
        }
    }

    /// The window shows the conversation view of `focus` (a moment after it came, as a message alone is marked read):
    /// the unread messages it showed open are marked read
    pub fn conversation_shown(&self, focus: pe_store::MessageRef) -> Result<()> {
        let Some(thread) = self.thread_of(focus) else {
            return Ok(());
        };
        // one change a folder, as Mark Read of several messages
        let mut by_folder: HashMap<FolderId, Vec<u64>> = HashMap::new();
        for at in self.conversations.marks(thread) {
            by_folder.entry(at.folder).or_default().push(at.uid);
        }
        for (folder, uids) in by_folder {
            self.set_flag_many(folder, &uids, "\\Seen", true)?;
        }
        Ok(())
    }

    /// File > Print Conversation for the conversation of `focus`: one document of each of its messages' header and
    /// text, in the order of `newest_first`; None when `focus` is in no conversation
    pub fn conversation_printout(&self, focus: pe_store::MessageRef, newest_first: bool) -> Option<String> {
        let thread = self.thread_of(focus)?;
        let store = self.store();
        let mut messages = store.conversation_messages(thread, focus.folder).ok()?;
        if newest_first {
            messages.reverse();
        }
        Some(conversation::printout(&store, &messages))
    }

    /// [`Core::conversation_printout`] off the window thread, as a printout with previews is made: [`Event::PrintReady`]
    /// follows with the request this returns, and [`Core::print_result`] gives the document. None when `focus` is in
    /// no conversation (Print prints it alone)
    pub fn conversation_print_start(self: &Arc<Self>, focus: pe_store::MessageRef, newest_first: bool) -> Option<u64> {
        self.thread_of(focus)?;
        let request = self.next_request.fetch_add(1, Ordering::Relaxed);
        let work = self.in_background(Connection::Reads, move |core| {
            core.download_conversation(focus, PRINT_WAIT);
            let document = core.conversation_printout(focus, newest_first).unwrap_or_default();
            core.keep_printout(request, document);
            let _ = core.post(Event::PrintReady { request });
        });
        self.runtime().ok()?.spawn(work);
        Some(request)
    }

    /// The messages of `focus`'s conversation whose sources are not here yet asked for, and waited for up to `wait`
    /// (Print Conversation prints every message, folded or not)
    fn download_conversation(&self, focus: pe_store::MessageRef, wait: std::time::Duration) {
        let Some(thread) = self.thread_of(focus) else { return };
        let missing = || -> Vec<pe_store::MessageRef> {
            let store = self.store();
            let messages = store.conversation_messages(thread, focus.folder).unwrap_or_default();
            messages
                .iter()
                .filter(|m| !matches!(store.source(m.folder_id, m.info.uid), Ok(Some(_))))
                .map(|m| pe_store::MessageRef {
                    folder: m.folder_id,
                    uid: m.info.uid,
                })
                .collect()
        };
        let asked = missing();
        for at in &asked {
            let _ = self.open_message(at.folder, at.uid);
        }
        let until = std::time::Instant::now() + wait;
        while !asked.is_empty() && !missing().is_empty() && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
    }

    /// The conversation a message is in, None for one not threaded yet
    fn thread_of(&self, at: pe_store::MessageRef) -> Option<i64> {
        let message = self.store().message(at.folder, at.uid).ok().flatten()?;
        message.info.thread_id.filter(|thread| *thread > 0)
    }

    /// The view a [`Core::message_view_start`] built, once: None while it is built, for an unknown request, or when
    /// the source was not in the store
    pub fn message_view_result(&self, request: u64) -> Option<MessageView> {
        let view = self.views.take(request).flatten().map(|view| self.learned(view))?;
        self.tell_arrived(&view);
        Some(view)
    }

    /// The open messages a conversation's view waits for that were downloaded while it was built: told again
    /// ([`Event::MessageReady`]), as their own came while the window still had the view before, which did not wait
    /// for them, so the window builds the conversation again with them
    fn tell_arrived(&self, view: &MessageView) {
        let Some(conversation) = &view.conversation else {
            return;
        };
        let arrived: Vec<pe_store::MessageRef> = {
            let store = self.store();
            conversation
                .waiting
                .iter()
                .filter(|at| store.has_source(at.folder, at.uid).unwrap_or(false))
                .copied()
                .collect()
        };
        for at in arrived {
            let _ = self.post(Event::MessageReady {
                folder: at.folder,
                uid: at.uid,
            });
        }
    }

    /// Drops a view no longer waited for (its reader shows another message, or closed); another reader's view of
    /// the same message is built on
    pub fn message_view_cancel(&self, request: u64) {
        self.views.cancel(request);
    }

    /// The source of a message for File > Save As, with a name to save it under made from its subject (`.eml`);
    /// None when it is not in the store yet
    pub fn message_source(&self, folder: FolderId, uid: u64) -> Result<Option<(String, Vec<u8>)>> {
        let store = self.store();
        let Some(source) = store.source(folder, uid)? else {
            return Ok(None);
        };
        let subject = store.message(folder, uid)?.map(|m| m.info.subject).unwrap_or_default();
        Ok(Some((export::eml_name(&subject), source)))
    }

    /// The header block of a message for Message Properties, as text safe to show; None when it is not in the store yet
    pub fn message_headers(&self, folder: FolderId, uid: u64) -> Result<Option<String>> {
        let start = self.store().source_start(folder, uid, view::MAX_HEADER_TEXT)?;
        Ok(start.map(|source| view::header_text(&source)))
    }

    /// The Message Inspector of a message: None while its source is not in the store (it is downloaded now,
    /// [`Event::MessageReady`] follows); the server's BODYSTRUCTURE is fetched when it has not been asked for yet
    /// ([`Event::StructureFetched`] follows, [`Core::refresh_inspection`] takes it in)
    pub fn inspect_message(&self, folder: FolderId, uid: u64) -> Result<Option<inspect::Inspection>> {
        let (source, size, subject) = {
            let store = self.store();
            let Some(source) = store.source(folder, uid)? else {
                drop(store);
                let _ = self.open_message(folder, uid);
                return Ok(None);
            };
            let info = store.message(folder, uid)?.map(|m| m.info);
            let size = info.as_ref().and_then(|i| i.size).map_or(source.len(), |s| s as usize);
            (source, size, info.map(|i| i.subject).unwrap_or_default())
        };
        if self.structures.get(folder, uid) == inspect::Wire::None {
            let _ = self.fetch_structure(folder, uid);
        }
        Ok(Some(inspect::inspect(
            source,
            size,
            uid,
            &subject,
            &self.structures.get(folder, uid),
        )))
    }

    /// An open Message Inspector after [`Event::MessageReady`] or [`Event::StructureFetched`] of its message: the
    /// server's BODYSTRUCTURE taken in once it is here, or all of it built again when the copy was downloaded again
    /// (Download Message Again); nothing for an event that changes neither
    pub fn refresh_inspection(
        &self,
        folder: FolderId,
        uid: u64,
        inspection: &mut inspect::Inspection,
    ) -> Result<inspect::Refreshed> {
        let wire = self.structures.get(folder, uid);
        if wire == inspect::Wire::None {
            // forgotten with the copy it was of: the new copy, once it is here
            return Ok(match self.inspect_message(folder, uid)? {
                Some(whole) => {
                    *inspection = whole;
                    inspect::Refreshed::Whole
                }
                None => inspect::Refreshed::Nothing,
            });
        }
        Ok(match inspection.set_wire(&wire) {
            true => inspect::Refreshed::Wire,
            false => inspect::Refreshed::Nothing,
        })
    }

    /// Fetches the server's BODYSTRUCTURE of a message on the account's reader: [`Event::StructureFetched`] follows
    pub fn fetch_structure(&self, folder: FolderId, uid: u64) -> Result<()> {
        let (account, _) = self.store().folder_info(folder)?;
        self.structures.insert(folder, uid, inspect::Wire::Fetching);
        let sent = self.send_to(Kind::Reader, account, Command::FetchStructure { folder, uid });
        if let Err(error) = &sent {
            self.structures
                .insert(folder, uid, inspect::Wire::Failed(error.to_string()));
        }
        sent
    }

    /// The server's BODYSTRUCTURE of a message in one line, once [`Core::fetch_structure`] fetched it
    pub fn body_structure_text(&self, folder: FolderId, uid: u64) -> Option<String> {
        match self.structures.get(folder, uid) {
            inspect::Wire::Fetched(tokens) => Some(inspect::body_structure_text(&tokens)),
            _ => None,
        }
    }

    /// Copy BODYSTRUCTURE: the server's BODYSTRUCTURE of a message to copy now, or None when it is fetched first
    /// (then [`Core::body_structure_to_copy`] at [`Event::StructureFetched`]); Err when it can not be fetched
    pub fn copy_body_structure(&self, folder: FolderId, uid: u64) -> Result<Option<String>> {
        if let Some(text) = self.body_structure_text(folder, uid) {
            return Ok(Some(text));
        }
        self.structures.wait_to_copy(folder, uid);
        if self.structures.get(folder, uid) != inspect::Wire::Fetching {
            self.fetch_structure(folder, uid)?;
        }
        Ok(None)
    }

    /// At [`Event::StructureFetched`]: the text a waiting Copy BODYSTRUCTURE copies now, `Err(())` when it could not
    /// be fetched (the app beeps), None when no copy waited for it
    #[allow(clippy::result_unit_err)]
    pub fn body_structure_to_copy(&self, folder: FolderId, uid: u64) -> Option<std::result::Result<String, ()>> {
        if !self.structures.take_copy(folder, uid) {
            return None;
        }
        Some(self.body_structure_text(folder, uid).ok_or(()))
    }

    /// Copy Message Location: where the message is on its server, as an IMAP URL (RFC 5092):
    /// `imap://user@imap.example.com/INBOX;UIDVALIDITY=1700000000/;UID=4127`
    pub fn message_location(&self, folder: FolderId, uid: u64) -> Result<String> {
        let store = self.store();
        let folder = store.folder(folder)?;
        let account = store.account(folder.account_id)?.settings;
        let user = if account.username.is_empty() {
            &account.email
        } else {
            &account.username
        };
        Ok(inspect::imap_url(
            user,
            &account.imap_host,
            account.imap_port,
            &folder.info.path,
            folder.state.uid_validity,
            uid,
        ))
    }

    /// Download Message Again: the copy in the store forgotten and the message downloaded once more
    /// ([`Event::MessageReady`] follows, as for [`Core::open_message`])
    pub fn download_again(&self, folder: FolderId, uid: u64) -> Result<()> {
        if self.partials.get(folder, uid).is_some() {
            // being downloaded now: that download is the new copy
            return Ok(());
        }
        self.store().remove_source(folder, uid)?;
        self.structures.forget(folder, uid);
        self.open_message(folder, uid)
    }

    /// Message Properties, its General tab: what the message is, where, how large, its files, whether it is signed or
    /// encrypted, when it was sent and received; None when its source is not in the store yet
    pub fn message_properties(&self, folder: FolderId, uid: u64) -> Result<Option<Vec<details::DetailRow>>> {
        let store = self.store();
        let Some(message) = store.message(folder, uid)? else {
            return Ok(None);
        };
        let Some(header) = store.source_start(folder, uid, view::MAX_HEADER_TEXT)? else {
            return Ok(None);
        };
        let place = store.folder(folder)?;
        let account = store.account(place.account_id)?;
        drop(store);
        let account_name =
            text::account_shown_name(&account.account_name, &account.settings.name, &account.settings.email)
                .to_string();
        Ok(Some(inspect::properties(
            &message.info,
            &header,
            &text::folder_name(&place.info),
            &account_name,
        )))
    }

    /// Puts a message saved as a file (`.eml`) into a folder: on the server in the background, then
    /// [`Event::FolderChanged`]. A file that is not a message, or is too large, is refused now.
    /// Puts the message files of `paths` into `folder` as [`Core::import_message`] does each, those that are not
    /// message files ([`is_message_file`]) left out. Returns what the status bar says ("Put 3 messages in Archive"), and
    /// what to tell the user about those that did not go in ("These were not put in the folder: ..."), None when all
    /// did. For a drop of files onto a folder or Import.
    pub fn import_files(&self, folder: FolderId, paths: &[PathBuf]) -> Result<(String, Option<String>)> {
        let name = text::folder_name(&self.store().folder(folder)?.info);
        let mut problems = Vec::new();
        let mut put = 0;
        for path in paths {
            let outcome = if is_message_file(path) {
                self.import_message(folder, path)
            } else {
                Err(Error::Unavailable(tr_args(
                    Text::ErrorImportNotMail,
                    &[("path", (&path.display().to_string()).into())],
                )))
            };
            match outcome {
                Ok(()) => put += 1,
                Err(error) => problems.push(error.to_string()),
            }
        }
        let said = tr_args(
            Text::ImportPut,
            &[
                ("messages", (&text::messages(put)).into()),
                ("count", put.into()),
                ("folder", (&name).into()),
            ],
        );
        let report =
            (!problems.is_empty()).then(|| tr_args(Text::ImportNotPut, &[("problems", (&problems.join("\n")).into())]));
        Ok((said, report))
    }

    pub fn import_message(&self, folder: FolderId, path: &std::path::Path) -> Result<()> {
        let account = self.store().folder(folder)?.account_id;
        let (raw, date) = read_message_file(path)?;
        self.send_command(account, Command::Append { folder, raw, date })
    }

    /// The content of the `index`th attachment of [`MessageView::attachments`], with the name to
    /// save it under
    pub fn attachment(&self, folder: FolderId, uid: u64, index: usize) -> Result<Option<(String, Vec<u8>)>> {
        let source = self.shown_source(folder, uid)?;
        Ok(source.and_then(|source| view::attachment(&source, index)))
    }

    /// A message's source as it is shown: for a signed or encrypted message, its parts as the reading pane shows
    /// them (decrypted, without what was not shown, `protect::shown_decrypted`); any other message's as it is
    fn shown_source(&self, folder: FolderId, uid: u64) -> Result<Option<Vec<u8>>> {
        let store = self.store();
        let Some(source) = store.source(folder, uid)? else {
            return Ok(None);
        };
        Ok(Some(self.shown(&store, source)))
    }

    /// A saved draft or a message taken back from the Outbox to go on writing ([`compose::reopen`]): an encrypted one
    /// decrypted, and opened with Encrypt and Sign on again; a signed one with Sign on
    fn reopen_protected(&self, raw: Vec<u8>) -> (Draft, Vec<(String, Vec<u8>)>) {
        let encrypted = protect::has_encrypted(&raw);
        let signed = !encrypted && protect::may_be_protected(&raw) && {
            let outline = pe_mime::outline::outline(&raw);
            outline
                .root()
                .is_some_and(|root| root.content_type == "multipart/signed")
        };
        let raw = if encrypted || signed {
            self.shown(&self.store(), raw)
        } else {
            raw
        };
        let (mut draft, files) = compose::reopen(&raw);
        draft.encrypt = encrypted;
        draft.sign = encrypted || signed;
        // what was encrypted may go only encrypted: it may quote encrypted mail
        draft.quote_encrypted = encrypted;
        (draft, files)
    }

    /// `source` as it is shown ([`Core::shown_source`])
    fn shown(&self, store: &Store, source: Vec<u8>) -> Vec<u8> {
        self.shown_decrypted(store, source).0
    }

    /// [`Core::shown`], and whether something in it was decrypted
    fn shown_decrypted(&self, store: &Store, source: Vec<u8>) -> (Vec<u8>, bool) {
        let Some(ring) = self.ring_for(store, &source) else {
            return (source, false);
        };
        let from = from_addresses(&source);
        protect::shown_decrypted(&source, &ring, &from, worker::unix_now()).unwrap_or((source, false))
    }

    /// The `index`th listed attachment of a message with its name to save it under and its type, from one parse; None
    /// when the message is not in the store yet or has no such attachment
    pub fn attachment_with_type(
        &self,
        folder: FolderId,
        uid: u64,
        index: usize,
    ) -> Result<Option<(String, String, Vec<u8>)>> {
        let source = self.shown_source(folder, uid)?;
        Ok(source.and_then(|source| view::attachment_with_type(&source, index)))
    }

    /// Saves every attachment of a message into `dir` (a folder the user chose), each under its safe name; a file of
    /// that name there is kept and the new one numbered. How many were saved; None when the message is not here yet.
    pub fn save_attachments(&self, folder: FolderId, uid: u64, dir: &Path) -> Result<Option<(usize, usize)>> {
        let source = self.shown_source(folder, uid)?;
        Ok(source.map(|source| save_all(&source, dir)))
    }

    /// [`Core::attachment`] of a message file a window shows (`file_view`)
    pub fn file_attachment(&self, path: &Path, index: usize) -> Result<Option<(String, Vec<u8>)>> {
        let (source, _) = read_message_file(path)?;
        let source = self.shown(&self.store(), source);
        Ok(view::attachment(&source, index))
    }

    /// [`Core::save_attachments`] of a message file
    pub fn file_save_attachments(&self, path: &Path, dir: &Path) -> Result<(usize, usize)> {
        let (source, _) = read_message_file(path)?;
        let source = self.shown(&self.store(), source);
        Ok(save_all(&source, dir))
    }

    /// The calendar part of a message written to `dir` as `invitation.ics` (a number added when that is taken), for
    /// the calendar program to open; its path, None when the message has none or is not downloaded yet
    pub fn invitation_file(&self, folder: FolderId, uid: u64, dir: &Path) -> Result<Option<PathBuf>> {
        match self.store().source(folder, uid)? {
            Some(source) => write_invitation(&source, dir),
            None => Ok(None),
        }
    }

    /// [`Core::invitation_file`] of a message file a window shows (`file_view`)
    pub fn file_invitation_file(&self, path: &Path, dir: &Path) -> Result<Option<PathBuf>> {
        let (source, _) = read_message_file(path)?;
        write_invitation(&source, dir)
    }

    /// Saves a message being written in the Drafts folder of the account, in place of the copy saved before (the one
    /// with `outgoing.message_id`), in the background; [`Event::Failed`] when it did not work. The Message-ID of the
    /// draft, to pass in `outgoing` from then on, so the next save replaces this one and sending removes it.
    pub fn save_draft(&self, account: AccountId, outgoing: Outgoing) -> Result<String> {
        self.save_draft_as(account, outgoing, false)
    }

    /// [`Core::save_draft`] while the user writes, without being asked ([`compose::autosave_wait`] says when): the
    /// same, but a copy that could not be saved is told only to the window ([`Event::DraftSaved`]), not as a failure
    pub fn autosave_draft(&self, account: AccountId, outgoing: Outgoing) -> Result<String> {
        self.save_draft_as(account, outgoing, true)
    }

    fn save_draft_as(&self, account: AccountId, mut outgoing: Outgoing, automatic: bool) -> Result<String> {
        let email = self.check_sender(account, &outgoing)?.email;
        if compose::drafts_folder(&self.store(), account)?.is_none() {
            return Err(Error::Unavailable(tr(Text::ErrorNoDrafts)));
        }
        // an ID that does not tell this draft apart is replaced: the copy saved under it stays
        let message_id = outgoing
            .message_id
            .as_deref()
            .and_then(compose::draft_id)
            .unwrap_or_else(|| pe_smtp::message::new_message_id(&email));
        outgoing.message_id = Some(message_id.clone());
        // the user's save makes an agent's draft theirs at once, before the copy in Drafts is replaced
        if outgoing.agent.is_none() {
            self.store().take_draft(&message_id)?;
        }
        // kept here first, so that it is there to open again after a crash, with or without a connection
        self.keep_recovery(account, &outgoing, &message_id)?;
        // with Encrypt on, the copy in Drafts on the server is encrypted to the sender's own key
        let keys = self.outgoing_keys(account, &outgoing, true)?;
        self.send_command(
            account,
            Command::SaveDraft {
                outgoing: Box::new(outgoing),
                automatic,
                keys,
            },
        )?;
        Ok(message_id)
    }

    /// The message being written kept in the store as it is saved now, to open again after a crash
    fn keep_recovery(&self, account: AccountId, outgoing: &Outgoing, message_id: &str) -> Result<()> {
        self.store()
            .keep_recovery(&compose::recovery(account, outgoing, message_id))?;
        Ok(())
    }

    /// The window of the message with this draft Message-ID closed (sent, saved, or not kept): its copy kept for a
    /// crash goes
    pub fn compose_closed(&self, message_id: &str) -> Result<()> {
        Ok(self.store().drop_recovery(message_id)?)
    }

    /// The messages that were being written when Inbox Classic last ended without closing their windows, oldest
    /// first, each with its account, to open again: as saved drafts are reopened ([`Core::reopen_draft`]), with the
    /// files they had that are still there
    pub fn recovered(&self) -> Result<Vec<(AccountId, Draft)>> {
        let recoveries = self.store().recoveries()?;
        Ok(recoveries
            .into_iter()
            .map(|recovery| (recovery.account_id, compose::recovered(recovery)))
            .collect())
    }

    /// Removes the draft with this Message-ID from the Drafts of `account`, in the background: a copy only the
    /// automatic saving made, of a message closed without saving ([`Event::Failed`] when that does not work). Its
    /// copy kept for a crash goes too.
    pub fn discard_draft(&self, account: AccountId, message_id: &str) -> Result<()> {
        self.remove_draft(account, message_id, false)
    }

    /// [`Core::discard_draft`] for the user, or for an AI agent (`agent`), whose removal the worker skips when the
    /// user saved the draft meanwhile
    pub(crate) fn remove_draft(&self, account: AccountId, message_id: &str, agent: bool) -> Result<()> {
        self.store().drop_recovery(message_id)?;
        let Some(message_id) = compose::draft_id(message_id) else {
            return Ok(());
        };
        self.send_command(account, Command::RemoveDraft { message_id, agent })
    }

    /// A saved draft (a message of the Drafts folder whose source is in the store) to go on writing; its attachments
    /// are written out to a folder of their own under the system's temporary folder, to be attached again
    pub fn reopen_draft(&self, folder: FolderId, uid: u64) -> Result<Option<Draft>> {
        let Some(source) = self.store().source(folder, uid)? else {
            return Ok(None);
        };
        let (mut draft, files) = self.reopen_protected(source);
        let found = self.store().folder(folder)?;
        let account = found.account_id;
        // only a draft says an agent wrote it: a message from elsewhere opened to write on could carry the header too
        if compose::drafts_folder(&self.store(), account)?.is_none_or(|drafts| drafts.id != folder) {
            draft.agent = None;
        }
        draft.from = self.other_address(account, draft.from.take())?;
        if !files.is_empty() {
            draft.attachments = attachments_out(&format!("{DRAFT_OUT}{folder}-{uid}"), files)?;
        }
        Ok(Some(draft))
    }

    /// The From address of `outgoing` is the account's own or one of its other addresses: a typo or someone else's is
    /// refused while the message is still open
    /// (the settings it goes out with, when it is)
    pub(crate) fn check_sender(&self, account: AccountId, outgoing: &Outgoing) -> Result<pe_store::AccountSettings> {
        compose::sender_of(&self.store(), account, outgoing.from.as_deref())
    }

    /// `from` when it is one of the account's other addresses (a draft's or a message's own From), else None: the
    /// account's own address, or one it no longer has
    pub(crate) fn other_address(&self, account: AccountId, from: Option<String>) -> Result<Option<String>> {
        let Some(from) = from else {
            return Ok(None);
        };
        let others = self.store().account_addresses(account)?;
        Ok(others
            .into_iter()
            .map(|(email, _)| email)
            .find(|email| email.eq_ignore_ascii_case(&from)))
    }

    /// The other addresses an account sends from, as Account Properties shows them: `Name <address>`, comma separated
    pub fn account_addresses_text(&self, account: AccountId) -> Result<String> {
        let others = self.store().account_addresses(account)?;
        Ok(others
            .iter()
            .map(|(email, name)| compose::address_label(name, email))
            .collect::<Vec<_>>()
            .join(", "))
    }

    /// Sets the other addresses an account sends from, written a line (or a comma) each: `Name <address>` or the
    /// address alone; one that is no address, or the account's own, is refused with the reason
    pub fn set_account_addresses_text(&self, account: AccountId, text: &str) -> Result<()> {
        let own = self.store().account(account)?.settings.email;
        // checked as recipients are: one that is no address is refused with the reason
        let list = compose::recipients(&text.replace('\n', ",")).map_err(|e| Error::Invalid(e.to_string()))?;
        let mut addresses: Vec<(String, String)> = Vec::new();
        for mailbox in list.iter().flat_map(|a| a.mailboxes()) {
            let email = mailbox.address.trim();
            if email.eq_ignore_ascii_case(&own) || addresses.iter().any(|(e, _)| e.eq_ignore_ascii_case(email)) {
                continue;
            }
            addresses.push((email.to_string(), mailbox.name.trim().to_string()));
        }
        Ok(self.store().set_account_addresses(account, &addresses)?)
    }

    /// The names whose verdicts on its mail the account trusts, as Account Properties' "Trust verdicts from" shows
    /// them: its own, or its provider's ([`authres`])
    pub fn account_verifiers_text(&self, account: AccountId) -> Result<String> {
        Ok(authres::verifiers(&self.store(), account)?.text())
    }

    /// Sets the names whose verdicts the account trusts, separated by commas or spaces; empty, or its provider's,
    /// goes back to its provider's (so it follows the provider table). Every message's verdict is read again under
    /// them, in the background.
    pub fn set_account_verifiers_text(&self, account: AccountId, text: &str) -> Result<()> {
        let names = authres::parse_names(text);
        let mut store = self.store();
        let settings = store.account(account)?.settings;
        let own = (!names.is_empty() && names != authres::defaults(&settings)).then(|| names.join(", "));
        if store.verifiers(account)? == own {
            return Ok(());
        }
        store.set_verifiers(account, own.as_deref())?;
        drop(store);
        // the background worker fetches the verdicts again after the sync; an account offline tries at its next one
        let _ = self.sync(account);
        Ok(())
    }

    /// What a message can go from, for the From list of a compose window: each account, with its other addresses
    /// after it, each as (account, the other address or None for the account's own, the words shown)
    pub fn from_choices(&self) -> Result<Vec<(AccountId, Option<String>, String)>> {
        let store = self.store();
        let mut choices = Vec::new();
        for account in store.accounts()? {
            let settings = &account.settings;
            choices.push((account.id, None, account_label(&settings.name, &settings.email)));
            for (email, name) in store.account_addresses(account.id)? {
                let label = account_label(compose::alias_name(&name, &settings.name), &email);
                choices.push((account.id, Some(email), label));
            }
        }
        Ok(choices)
    }

    /// The messages waiting in the Outbox, of every account, oldest first
    pub fn outbox(&self) -> Result<Vec<pe_store::Queued>> {
        let now = worker::unix_now();
        let mut queued = self.store().outbox(None)?;
        // a time that came is no longer waited for: the message goes with the next try, as any other
        for message in &mut queued {
            message.not_before = message.not_before.filter(|&at| at > now);
        }
        // a message of an account that is not signed in or can not connect waits for that, whatever was said before
        self.with_current_reasons(queued)
    }

    /// Takes a message out of the Outbox without sending it
    pub fn outbox_delete(&self, id: i64) -> Result<()> {
        let account = {
            let store = self.store();
            let queued = store.queued(id)?.ok_or(Error::NotFound)?;
            store.unqueue(id)?;
            queued.account_id
        };
        self.post(Event::OutboxChanged { account })
    }

    /// Sends what waits in the Outbox now, for each account that has something there
    pub fn outbox_send(&self) -> Result<()> {
        let accounts = self.store().outbox_accounts()?;
        for account in accounts {
            // the user's Send All Now sends what an agent's message waits for too
            self.store().clear_not_before(account, i64::MAX)?;
            self.send_command(account, Command::SendOutbox)?;
        }
        Ok(())
    }

    /// A reply, a reply to all or a forward of a message whose source is in the store; a forward with the message's
    /// files, written out as a reopened draft's are ([`Core::reopen_draft`]), to be attached
    pub fn draft(&self, folder: FolderId, uid: u64, kind: DraftKind) -> Result<Option<Draft>> {
        let (source, own, date, encrypted) = {
            let store = self.store();
            let account = store.folder(folder)?.account_id;
            let date = store.message(folder, uid)?.and_then(|m| m.info.display_date());
            // a signed or encrypted message is quoted and forwarded as it was shown, never more; an encrypted one
            // only encrypted
            let source = store.source(folder, uid)?;
            let encrypted = source.as_deref().is_some_and(protect::has_encrypted);
            // the Subject of an encrypted message as it travelled: a Subject the sender protected inside the
            // encryption (RFC 9788) is shown, but never copied into the Subject of a reply, which goes in the clear
            let outer = encrypted
                .then(|| source.as_deref().and_then(protect::outer_subject))
                .flatten();
            let source = source.map(|source| self.shown(&store, source));
            (source, own_addresses(&store, account)?, date, (encrypted, outer))
        };
        let Some(source) = source else {
            return Ok(None);
        };
        let (encrypted, outer) = encrypted;
        let mut draft = compose::draft(&source, kind, &own, date);
        if encrypted {
            let prefix = if kind == DraftKind::Forward { "Fw: " } else { "Re: " };
            draft.subject = compose::prefixed(prefix, outer.as_deref().unwrap_or_default());
        }
        draft.quote_encrypted = encrypted;
        draft.encrypt = encrypted;
        draft.sign = encrypted;
        if kind == DraftKind::Forward {
            let files = compose::forwarded_files(&source);
            if !files.is_empty() {
                draft.attachments = attachments_out(&format!("{FORWARD_OUT}{folder}-{uid}"), files)?;
            }
        }
        Ok(Some(draft))
    }

    /// A message file opened from Finder or File Explorer (or the command line), for a message window: its view, as
    /// a message of no folder (no account's provider vouches for it, so no trusted sender's pictures load; only the
    /// user's click, or Options' setting, loads them)
    pub fn file_view(&self, path: &std::path::Path, allow_remote_images: bool) -> Result<MessageView> {
        let (source, _) = read_message_file(path)?;
        let always = self.store().always_load_pictures()?;
        let ring = self.ring_for(&self.store(), &source);
        let source = Arc::new(source);
        let preview_source = previews::PreviewSource::File(source.clone());
        let plan = self.preview_plan(&preview_source);
        let trust = view::Trust {
            pictures: pictures::Rules {
                always,
                ..Default::default()
            },
            ring: ring.as_deref(),
            previews: Some(&plan),
            ..Default::default()
        };
        let mut view =
            view::build_unless(&source, allow_remote_images, &trust, &|| false, &|_| None).unwrap_or_default();
        if view.preview_token.is_some() {
            view.preview_source = Some(preview_source);
            plan.preparing_of(&mut view);
        }
        self.remember_file_attachments(path, &view);
        Ok(self.learned(view))
    }

    /// Reply, Reply All or Forward to a message file, from `account`
    pub fn file_draft(&self, path: &std::path::Path, account: AccountId, kind: DraftKind) -> Result<Draft> {
        let (source, date) = read_message_file(path)?;
        let encrypted = protect::has_encrypted(&source);
        let source = self.shown(&self.store(), source);
        let own = own_addresses(&self.store(), account)?;
        let mut draft = compose::draft(&source, kind, &own, date);
        draft.quote_encrypted = encrypted;
        draft.encrypt = encrypted;
        draft.sign = encrypted;
        if kind == DraftKind::Forward {
            let files = compose::forwarded_files(&source);
            if !files.is_empty() {
                draft.attachments = attachments_out(&format!("{FORWARD_OUT}file"), files)?;
            }
        }
        Ok(draft)
    }

    /// Marks a message read or unread: in the store now, on the server in the background
    pub fn set_seen(&self, folder: FolderId, uid: u64, seen: bool) -> Result<()> {
        self.set_flag(folder, uid, "\\Seen", seen)
    }

    fn set_flag(&self, folder: FolderId, uid: u64, flag: &'static str, on: bool) -> Result<()> {
        self.set_flag_many(folder, &[uid], flag, on)
    }

    /// Marks every message of a folder read: in the store now, on the server in the background; how many it marked
    pub fn mark_all_read(&self, folder: FolderId) -> Result<u64> {
        let (account, uids) = {
            let store = self.store();
            (store.folder(folder)?.account_id, store.mark_all_seen(folder)?)
        };
        if uids.is_empty() {
            return Ok(0);
        }
        let count = uids.len() as u64;
        self.post(Event::FolderChanged { account, folder })?;
        self.send_command(
            account,
            Command::SetFlag {
                folder,
                uids,
                flag: "\\Seen",
                on: true,
            },
        )?;
        Ok(count)
    }

    /// Marks every message of every folder of an account read, as [`Core::mark_all_read`] marks one folder
    pub fn mark_account_read(&self, account: AccountId) -> Result<u64> {
        let folders = self.store().folders(account)?;
        let unread = folders.iter().filter(|f| f.unread > 0);
        unread.map(|folder| self.mark_all_read(folder.id)).sum()
    }

    /// Marks every message of every account's Inbox read, as [`Core::mark_all_read`] marks one folder
    pub fn mark_all_inboxes_read(&self) -> Result<u64> {
        let inboxes = self.store().inboxes()?;
        inboxes.into_iter().map(|inbox| self.mark_all_read(inbox)).sum()
    }

    /// Moves messages to another folder of their account with one command, as a move of one would.
    /// Refused when one of them is not there, and then none moves.
    pub fn move_messages(&self, folder: FolderId, uids: &[u64], to: FolderId) -> Result<()> {
        let account = self.target_of(folder, to)?;
        if uids.is_empty() {
            return Ok(());
        }
        let removed = self.store().transaction(|store| {
            let removed = uids
                .iter()
                .map(|&uid| {
                    store
                        .message(folder, uid)?
                        .map(|m| m.info)
                        .ok_or(pe_store::Error::QueryReturnedNoRows)
                })
                .collect::<pe_store::Result<Vec<_>>>()?;
            // their sources go with them (worker.rs, Command::Move)
            store.remove_moving_messages(folder, uids)?;
            Ok(removed)
        });
        let removed = removed.map_err(|error| match error {
            pe_store::Error::QueryReturnedNoRows => Error::NotFound,
            other => Error::Store(other),
        })?;
        self.post(Event::FolderChanged { account, folder })?;
        self.send_command(
            account,
            Command::Move {
                folder,
                uids: uids.to_vec(),
                to,
                removed,
            },
        )
    }

    /// Deletes messages as [`Core::delete_message`] deletes one, into Deleted Items only: refused where that would
    /// delete them for good (in Deleted Items, or an account without one)
    pub fn trash_messages(&self, folder: FolderId, uids: &[u64]) -> Result<FolderId> {
        let trash = self.trash_for(folder)?.ok_or(Error::NotFound)?;
        self.move_messages(folder, uids, trash)?;
        Ok(trash)
    }

    /// Sets or clears a flag on messages of a folder: in the store now, on the server in the background with one
    /// command for all of them
    pub fn set_flag_many(&self, folder: FolderId, uids: &[u64], flag: &'static str, on: bool) -> Result<()> {
        let (account, changed) = {
            let store = self.store();
            let account = store.folder(folder)?.account_id;
            let changed = store
                .set_flag_many_owed(folder, uids, flag, on)
                .map_err(|error| match error {
                    pe_store::Error::QueryReturnedNoRows => Error::NotFound,
                    other => Error::Store(other),
                })?;
            (account, changed)
        };
        if changed.is_empty() {
            return Ok(());
        }
        self.post(Event::FolderChanged { account, folder })?;
        self.send_command(
            account,
            Command::SetFlag {
                folder,
                uids: changed,
                flag,
                on,
            },
        )
    }

    /// Adds flags to messages of a folder and takes others away: in the store now in one go, on the server in the
    /// background with at most one command each (a flag and its colour change together)
    pub fn change_flags_many(
        &self,
        folder: FolderId,
        uids: &[u64],
        add: &[&'static str],
        remove: &[&'static str],
    ) -> Result<()> {
        let (account, changed) = {
            let store = self.store();
            let account = store.folder(folder)?.account_id;
            let changed = store
                .change_flags_owed(folder, uids, add, remove)
                .map_err(|error| match error {
                    pe_store::Error::QueryReturnedNoRows => Error::NotFound,
                    other => Error::Store(other),
                })?;
            (account, changed)
        };
        if changed.is_empty() {
            return Ok(());
        }
        self.post(Event::FolderChanged { account, folder })?;
        self.send_command(
            account,
            Command::SetFlags {
                folder,
                uids: changed,
                add: add.to_vec(),
                remove: remove.to_vec(),
            },
        )
    }

    /// Marks messages of a folder junk (RFC 9051 `$Junk`, `$NotJunk` taken away) and moves it to the account's Junk folder, or
    /// not junk (`$NotJunk`) and moves it to the Inbox: in the store now, on the server in the background. Refused
    /// when the account has no such folder. One command for each step, whatever the number of messages.
    pub fn mark_junk_many(&self, folder: FolderId, uids: &[u64], junk: bool) -> Result<()> {
        let target = self.junk_target(folder, junk)?;
        let (on, off) = junk_keywords(junk);
        // the flags first, which the server keeps on the messages as they move; the move says the folder changed
        self.set_flag_many(folder, uids, on, true)?;
        self.set_flag_many(folder, uids, off, false)?;
        if target != folder {
            self.move_messages(folder, uids, target)?;
        }
        Ok(())
    }

    /// Copies messages of a folder into another folder of their account with one command, as a copy of one would. Refused when one of them is not there.
    pub fn copy_messages(&self, folder: FolderId, uids: &[u64], to: FolderId) -> Result<()> {
        let account = self.target_of(folder, to)?;
        if uids.is_empty() {
            return Ok(());
        }
        {
            let store = self.store();
            for &uid in uids {
                store.message(folder, uid)?.ok_or(Error::NotFound)?;
            }
        }
        self.send_command(
            account,
            Command::Copy {
                folder,
                uids: uids.to_vec(),
                to,
            },
        )
    }

    /// The account of `folder` when a message of it can go to `to`: another folder of that account, one that holds
    /// messages
    fn target_of(&self, folder: FolderId, to: FolderId) -> Result<AccountId> {
        let store = self.store();
        let target = store.folder(to)?;
        let account = store.folder(folder)?.account_id;
        if target.account_id != account || !target.info.selectable || to == folder {
            return Err(Error::NotFound);
        }
        Ok(account)
    }

    /// Deletes messages of a folder as Outlook Express does: into Deleted Items (the account's `\\Trash`), or for good when it
    /// is in there already or the account has none ([`Core::deletes_for_good`]). Out of the store now, on the server
    /// in the background, with one command.
    pub fn delete_messages(&self, folder: FolderId, uids: &[u64]) -> Result<()> {
        match self.trash_for(folder)? {
            Some(trash) => self.move_messages(folder, uids, trash),
            None => self.remove_then(folder, uids, |removed| Command::Expunge {
                folder,
                uids: uids.to_vec(),
                removed,
            }),
        }
    }

    /// Whether messages of `folder` can be archived (see [`archivable`])
    pub fn can_archive(&self, folder: FolderId) -> Result<bool> {
        Ok(archivable(&self.store().folder_info(folder)?.1))
    }

    /// Archives messages: out of the list now, into the account's Archive folder on the server (made when it has
    /// none), or on Gmail with every label taken off (left in All Mail), in the background. Refused where
    /// [`Core::can_archive`] says no.
    pub fn archive_messages(&self, folder: FolderId, uids: &[u64]) -> Result<()> {
        if !self.can_archive(folder)? {
            return Err(Error::Unavailable(tr(Text::NotArchivedHere)));
        }
        self.remove_then(folder, uids, |removed| Command::Archive {
            folder,
            uids: uids.to_vec(),
            removed,
        })
    }

    /// Whether `folder` can be emptied (see [`emptiable`])
    pub fn can_empty(&self, folder: FolderId) -> Result<bool> {
        Ok(emptiable(&self.store().folder_info(folder)?.1))
    }

    /// What to ask before emptying `folder`: "Empty Deleted Items?", a blank line, and that its 12 messages go for
    /// good; None when it can not be emptied or has nothing in it
    pub fn empty_folder_question(&self, folder: FolderId) -> Result<Option<String>> {
        let found = self.store().folder(folder)?;
        if !emptiable(&found.info) || found.total == 0 {
            return Ok(None);
        }
        let name = crate::text::folder_name(&found.info);
        Ok(Some(tr_args(
            Text::EmptyQuestion,
            &[
                ("messages", (&crate::text::messages(found.total)).into()),
                ("count", found.total.into()),
                ("folder", (&name).into()),
            ],
        )))
    }

    /// Empties Deleted Items or Junk E-mail: every message of it deleted for good, out of the list now (one change for
    /// the windows) and on the server in the background, a command per 1000 (only these messages: one that arrives
    /// meanwhile stays). Edit > Undo can not take it back, and what it could take back before is forgotten. Returns
    /// what the status bar says.
    pub fn empty_folder(&self, folder: FolderId) -> Result<String> {
        let (account, uids, removed) = {
            let store = self.store();
            let found = store.folder(folder)?;
            if !emptiable(&found.info) {
                return Err(Error::Unavailable(tr(Text::NotEmptiedHere)));
            }
            let uids = store.uids(folder)?;
            let removed = uids
                .iter()
                .map(|&uid| Ok(store.message(folder, uid)?.ok_or(Error::NotFound)?.info))
                .collect::<Result<Vec<_>>>()?;
            store.remove_messages(folder, &uids)?;
            (found.account_id, uids, removed)
        };
        let count = uids.len() as u64;
        if count > 0 {
            self.post(Event::FolderChanged { account, folder })?;
        }
        for (chunk, gone) in uids.chunks(1000).zip(removed.chunks(1000)) {
            self.send_command(
                account,
                Command::Expunge {
                    folder,
                    uids: chunk.to_vec(),
                    removed: gone.to_vec(),
                },
            )?;
        }
        *self.undo.lock().unwrap_or_else(|e| e.into_inner()) = None;
        Ok(tr_args(
            Text::DoneDeletedForGood,
            &[
                ("messages", (&crate::text::messages(count)).into()),
                ("count", count.into()),
            ],
        ))
    }

    /// Whether deleting from `folder` removes a message for good: it is Deleted Items, or the account has none
    pub fn deletes_for_good(&self, folder: FolderId) -> Result<bool> {
        Ok(self.trash_for(folder)?.is_none())
    }

    /// The Deleted Items folder a message of `folder` goes to, None when it is that folder or there is none
    fn trash_for(&self, folder: FolderId) -> Result<Option<FolderId>> {
        trash_in(&self.store(), folder)
    }

    /// The folder junk (or not junk) goes to from `folder`: the account's Junk folder, or its Inbox. Refused, saying
    /// so, when the account has none.
    pub fn junk_target(&self, folder: FolderId, junk: bool) -> Result<FolderId> {
        let store = self.store();
        let account = store.folder(folder)?.account_id;
        let target = if junk {
            store.special_folder(account, "\\Junk")?
        } else {
            store.find_folder(account, "INBOX")?
        };
        let missing = if junk { Text::NoJunkFolder } else { Text::NoInboxFolder };
        target.map(|f| f.id).ok_or_else(|| Error::Unavailable(tr(missing)))
    }

    /// Takes a message out of the store, tells the windows, and hands the server the work `command` makes of the row
    /// (put back when the server does not do it)
    fn remove_then(
        &self,
        folder: FolderId,
        uids: &[u64],
        command: impl FnOnce(Vec<pe_store::MessageInfo>) -> Command,
    ) -> Result<()> {
        if uids.is_empty() {
            return Ok(());
        }
        let (account, removed) = {
            let store = self.store();
            let account = store.folder(folder)?.account_id;
            let removed = uids
                .iter()
                .map(|&uid| Ok(store.message(folder, uid)?.ok_or(Error::NotFound)?.info))
                .collect::<Result<Vec<_>>>()?;
            // their sources kept until the command is done: an archived message keeps its own, a failed command
            // puts them back
            store.remove_moving_messages(folder, uids)?;
            (account, removed)
        };
        self.post(Event::FolderChanged { account, folder })?;
        self.send_command(account, command(removed))
    }

    /// Creates a folder `name` in `parent`, or at the top of the account: on the server in the background, then
    /// [`Event::FoldersChanged`]. A name that can not be one is refused now.
    pub fn create_folder(&self, account: AccountId, parent: Option<FolderId>, name: &str) -> Result<()> {
        let name = {
            let store = self.store();
            if let Some(parent) = parent
                && store.folder(parent)?.account_id != account
            {
                return Err(Error::NotFound);
            }
            pe_sync::folder_name(&store, account, name)?.map_err(Error::Folder)?
        };
        // the path waits for the connection: at the top it goes under the server's namespace
        self.send_command(account, Command::CreateFolder { parent, name })
    }

    /// Renames a folder (its subfolders go along): on the server in the background, then [`Event::FoldersChanged`].
    /// The Inbox and the special folders are not renamed.
    pub fn rename_folder(&self, folder: FolderId, name: &str) -> Result<()> {
        let (account, path) = {
            let store = self.store();
            let account = store.folder(folder)?.account_id;
            (
                account,
                pe_sync::renamed_path(&store, folder, name)?.map_err(Error::Folder)?,
            )
        };
        self.send_command(account, Command::RenameFolder { folder, path })
    }

    /// Deletes a folder and the messages in it: on the server in the background, then [`Event::FoldersChanged`]. The
    /// Inbox and the special folders are not deleted.
    pub fn delete_folder(&self, folder: FolderId) -> Result<()> {
        let account = {
            let store = self.store();
            let found = store.folder(folder)?;
            if pe_sync::is_special(&found.info) {
                return Err(Error::Folder(pe_sync::FolderRefusal::Special));
            }
            found.account_id
        };
        self.send_command(account, Command::DeleteFolder { folder })
    }

    /// What the workers share with the core
    fn worker_context(&self) -> worker::Context {
        worker::Context {
            path: self.path.clone(),
            secrets: self.secrets.clone(),
            trust: self.trust.clone(),
            oauth: self.oauth.clone(),
            tokens: self.tokens.clone(),
            events: self.events.clone(),
            timings: self.timings.clone(),
            wake: self.wake.subscribe(),
            synced: self.synced.clone(),
            nudges: self.nudges.clone(),
            opened: self.opened.clone(),
            opening: self.opening.clone(),
            partials: self.partials.clone(),
            structures: self.structures.clone(),
            restored: self.restored.clone(),
            pgp_certs: self.pgp_certs.clone(),
            status: self.status.clone(),
            first_downloads: self.first_downloads.clone(),
        }
    }

    fn send_command(&self, account: AccountId, command: Command) -> Result<()> {
        self.send_to(Kind::Main, account, command)
    }

    /// The workers of a kind
    fn workers_of(&self, kind: Kind) -> &Workers {
        match kind {
            Kind::Main => &self.workers,
            Kind::Reader => &self.readers,
            Kind::Spare => &self.spares,
            Kind::Background => &self.backgrounds,
        }
    }

    /// Hands `command` to the worker of `account` of `kind`, started when there is none or it stopped
    fn send_to(&self, kind: Kind, account: AccountId, command: Command) -> Result<()> {
        match self.worker_of(kind, account)?.send(command) {
            Ok(()) => Ok(()),
            // it stopped meanwhile: a new one takes the command
            Err(returned) => self
                .worker_of(kind, account)?
                .send(returned.0)
                .map_err(|_| Error::Closed),
        }
    }

    /// Where the commands of the worker of `account` of `kind` go, the worker started when there is none or it
    /// stopped. A reader gets the main worker to hand opens to when the server refuses it a connection.
    fn worker_of(&self, kind: Kind, account: AccountId) -> Result<UnboundedSender<Command>> {
        /// The worker's sender, while it runs
        fn live(
            workers: &HashMap<AccountId, (UnboundedSender<Command>, tokio::task::AbortHandle)>,
            account: AccountId,
        ) -> Option<UnboundedSender<Command>> {
            workers
                .get(&account)
                .map(|(sender, _)| sender.clone())
                .filter(|sender| !sender.is_closed())
        }
        let workers = self.workers_of(kind);
        if let Some(sender) = live(&workers.lock().unwrap_or_else(|p| p.into_inner()), account) {
            return Ok(sender);
        }
        self.store().account(account).map_err(|_| Error::NotFound)?;
        // taken before this kind's lock, as it takes the main workers'
        let fallback = match kind {
            Kind::Main => None,
            Kind::Reader | Kind::Spare | Kind::Background => Some(self.worker_of(Kind::Main, account)?),
        };
        let mut workers = workers.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(sender) = live(&workers, account) {
            return Ok(sender);
        }
        let (sender, receiver) = unbounded_channel();
        let mut worker = Worker::new(account, kind.role(), self.worker_context());
        // the main worker's own commands, for what its uploader sends back
        if kind == Kind::Main {
            worker.main = Some(sender.downgrade());
        }
        worker.fallback = fallback;
        worker.spare = kind == Kind::Spare;
        let task = self.runtime()?.spawn(worker.run(receiver));
        workers.insert(account, (sender.clone(), task.abort_handle()));
        Ok(sender)
    }

    /// The workers of every kind
    fn all_workers(&self) -> [&Workers; 4] {
        [&self.workers, &self.readers, &self.backgrounds, &self.spares]
    }

    fn stop_worker(&self, account: AccountId) {
        // dropping the sender ends the worker once its current command is done; the reader too, and the token goes,
        // as the settings it was for changed
        for workers in self.all_workers() {
            workers.lock().unwrap_or_else(|p| p.into_inner()).remove(&account);
        }
        self.tokens.lock().unwrap_or_else(|p| p.into_inner()).remove(&account);
    }
}

/// Whether `path` names a message file the app takes when files are dropped on a folder: an `.eml` (what it is in it
/// is checked when it is put in)
pub fn is_message_file(path: &std::path::Path) -> bool {
    path.extension().is_some_and(|x| x.eq_ignore_ascii_case("eml"))
}

/// The Deleted Items folder a message of `folder` goes to in `store`, None when it is that folder or there is none
pub(crate) fn trash_in(store: &Store, folder: FolderId) -> Result<Option<FolderId>> {
    let (account, _) = store.folder_info(folder)?;
    Ok(store
        .special_folder_id(account, "\\Trash")?
        .filter(|&trash| trash != folder))
}

/// Whether a folder can be emptied: Deleted Items or Junk E-mail, the folders whose messages are on their way out
pub fn emptiable(folder: &pe_store::FolderInfo) -> bool {
    use pe_imap::SpecialUse;
    matches!(
        folder.special_use.as_deref().and_then(SpecialUse::from_flag),
        Some(SpecialUse::Trash | SpecialUse::Junk)
    )
}

/// Whether messages of a folder can be archived: from the Inbox and the user's own folders, not from the special ones
/// (Archive, All Mail, Sent, Drafts, Junk, Deleted Items), where they are filed already or go elsewhere
pub(crate) fn archivable(folder: &pe_store::FolderInfo) -> bool {
    use pe_imap::SpecialUse;
    folder.selectable
        && matches!(
            folder.special_use.as_deref().and_then(SpecialUse::from_flag),
            None | Some(SpecialUse::Inbox)
        )
}

/// The keyword junk sets and the one it takes away, `$Junk` and `$NotJunk` (RFC 9051), the other way round for not junk
pub(crate) fn junk_keywords(junk: bool) -> (&'static str, &'static str) {
    if junk {
        ("$Junk", "$NotJunk")
    } else {
        ("$NotJunk", "$Junk")
    }
}

/// Writes files (name, content) into a new folder of this user's own (`name` and a number that makes it new), each in
/// a folder of its own there so two of one name stay apart; their paths. Under the runtime folder on Linux (the system's
/// temporary folder there is shared by every user), under the temporary folder elsewhere (the Mac's and Windows' are
/// each user's own); readable by this user only.
/// The addresses of an account, its own first and then its other ones, for a reply to tell them from the others
pub(crate) fn own_addresses(store: &pe_store::Store, account: AccountId) -> Result<Vec<String>> {
    let mut own = vec![store.account(account)?.settings.email];
    own.extend(store.account_addresses(account)?.into_iter().map(|(email, _)| email));
    Ok(own)
}

/// The folders a message's own files are written out to for the compose window, by what it is: a forward's, a
/// reopened draft's, a message taken back. A file under one of them came out of a message rather than being chosen by
/// the user (compose_keys.rs `written_out`), which matters for a message that forwards encrypted mail.
pub(crate) const FORWARD_OUT: &str = "forward-";
pub(crate) const DRAFT_OUT: &str = "draft-";
pub(crate) const UNSENT_OUT: &str = "unsent-";
pub(crate) const WRITTEN_OUT: [&str; 3] = [FORWARD_OUT, DRAFT_OUT, UNSENT_OUT];

/// [`write_out`] for a message to write on: its files, or why they could not be written out, in words
pub(crate) fn attachments_out(name: &str, files: Vec<(String, Vec<u8>)>) -> Result<Vec<PathBuf>> {
    write_out(name, files).map_err(|error| {
        Error::Unavailable(tr_args(
            Text::ErrorDraftAttachment,
            &[("error", (&error.to_string()).into())],
        ))
    })
}

fn write_out(name: &str, files: Vec<(String, Vec<u8>)>) -> std::io::Result<Vec<PathBuf>> {
    let base = private_dir(name)?;
    files
        .into_iter()
        .enumerate()
        .map(|(index, (file, content))| {
            let dir = base.join(index.to_string());
            new_dir(&dir)?;
            let path = dir.join(file);
            std::fs::write(&path, content)?;
            Ok(path)
        })
        .collect()
}

/// A new folder of this user's own for files the app writes out, `name` with a number that makes it new
pub(crate) fn private_dir(name: &str) -> std::io::Result<PathBuf> {
    let parent = private_root().join("InboxClassic");
    match new_dir(&parent) {
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
        other => other?,
    }
    // a link to elsewhere is not followed
    if !std::fs::symlink_metadata(&parent)?.is_dir() {
        return Err(std::io::Error::other(format!("{} is not a folder", parent.display())));
    }
    for _ in 0..100 {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = parent.join(format!("{name}-{nanos}"));
        match new_dir(&dir) {
            Ok(()) => {
                // a parent another user made first (and left open to others) is not used: the folder made in it
                // is this user's, so their owners differ
                if !same_owner(&parent, &dir)? {
                    let _ = std::fs::remove_dir(&dir);
                    return Err(std::io::Error::other(format!("{} is another user's", parent.display())));
                }
                return Ok(dir);
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(std::io::Error::other("no new folder could be made"))
}

#[cfg(unix)]
fn same_owner(a: &std::path::Path, b: &std::path::Path) -> std::io::Result<bool> {
    use std::os::unix::fs::MetadataExt;
    Ok(std::fs::symlink_metadata(a)?.uid() == std::fs::symlink_metadata(b)?.uid())
}

#[cfg(not(unix))]
fn same_owner(_a: &std::path::Path, _b: &std::path::Path) -> std::io::Result<bool> {
    Ok(true)
}

/// Where the folders of [`private_dir`] are: the runtime folder on Linux (its temporary folder is shared by every user),
/// the temporary folder elsewhere (each user's own on the Mac and Windows)
pub(crate) fn private_root() -> PathBuf {
    if cfg!(all(unix, not(target_os = "macos"))) {
        std::env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .filter(|dir| dir.is_absolute())
            .unwrap_or_else(std::env::temp_dir)
    } else {
        std::env::temp_dir()
    }
}

/// Removes what [`private_dir`] folders earlier runs left (drafts' and forwards' attachments, dragged files), those a
/// day old: one written by another core running now (another profile, a test) is left alone
fn clear_private_dirs() {
    const AGE: std::time::Duration = std::time::Duration::from_secs(24 * 60 * 60);
    let parent = private_root().join("InboxClassic");
    // only a folder of this user's: not a link, and the folders in it removed one by one
    if std::fs::symlink_metadata(&parent).is_ok_and(|m| m.is_dir())
        && let Ok(entries) = std::fs::read_dir(&parent)
    {
        for entry in entries.flatten() {
            let old = entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|at| at.elapsed().ok())
                .is_some_and(|age| age > AGE);
            if old && entry.file_type().is_ok_and(|t| t.is_dir()) {
                let _ = std::fs::remove_dir_all(entry.path());
            }
        }
    }
}

/// Makes a folder, failing when it is there; on Unix readable by this user only
fn new_dir(dir: &std::path::Path) -> std::io::Result<()> {
    #[cfg(unix)]
    let made = std::os::unix::fs::DirBuilderExt::mode(&mut std::fs::DirBuilder::new(), 0o700).create(dir);
    #[cfg(not(unix))]
    let made = std::fs::DirBuilder::new().create(dir);
    made
}

fn store_security(security: pe_net::Security) -> pe_store::Security {
    match security {
        pe_net::Security::Tls => pe_store::Security::Tls,
        pe_net::Security::StartTls => pe_store::Security::StartTls,
        pe_net::Security::Plain => pe_store::Security::Plain,
    }
}

/// What a finished sign-in got: the refresh token of the account it was for
struct SignedIn {
    with: SignInWith,
    provider: pe_oauth::Provider,
    refresh_token: String,
    identity: pe_oauth::Identity,
}

/// How long closing waits for the workers
const SHUTDOWN_GRACE: std::time::Duration = std::time::Duration::from_secs(2);

impl Drop for Core {
    fn drop(&mut self) {
        self.closed.store(true, Ordering::Release);
        for workers in self.all_workers() {
            workers.lock().unwrap_or_else(|p| p.into_inner()).clear();
        }
        if let Some(runtime) = self.runtime.take() {
            // dropped by background work that held it last, on one of the runtime's own threads: that can not wait for
            // the runtime to end
            if tokio::runtime::Handle::try_current().is_ok() {
                runtime.shutdown_background();
                return;
            }
            // workers that are waiting for the network are cancelled
            runtime.shutdown_timeout(SHUTDOWN_GRACE);
        }
    }
}

/// The logos being downloaded, by their row: rows asking at once share one download
type LogoDownloads = Arc<Mutex<HashMap<i64, Arc<tokio::sync::OnceCell<Option<Vec<u8>>>>>>>;

/// A kept logo: by its row (a row of the list), or by its address (the reading pane's BIMI-Location)
enum KeptLogo {
    Row(i64),
    At(String),
}

/// The kept logos, read and written on the pictures' store connection, off the window thread
#[derive(Clone)]
struct LogoSource {
    core: std::sync::Weak<Core>,
    downloads: LogoDownloads,
}

impl LogoSource {
    /// `work` on the pictures' store connection, off the window thread; None once the core is closing
    async fn in_store<T: Send + 'static>(&self, work: impl FnOnce(&Store) -> T + Send + 'static) -> Option<T> {
        let work = self
            .core
            .upgrade()?
            .in_background(Connection::Pictures, move |core| work(&core.store()));
        work.await
    }

    /// The SVG of a logo: kept and fresh, or downloaded once however many ask at the same time and kept (or its
    /// failure, so it is not tried again for a day); None when there is none to have
    async fn svg(&self, logo: KeptLogo) -> Option<Vec<u8>> {
        let (id, kept) = self
            .in_store(move |store| {
                let id = match logo {
                    KeptLogo::Row(id) => id,
                    KeptLogo::At(url) => store.logo_id(&url).ok()?.0,
                };
                Some((id, store.logo(id).ok()??))
            })
            .await??;
        let now = list_view::now_ms();
        if let Some(svg) = kept.fresh_svg(now) {
            return Some(svg.to_vec());
        }
        if !kept.download_due(now) {
            return None;
        }
        let cell = self
            .downloads
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .entry(id)
            .or_default()
            .clone();
        let svg = cell
            .get_or_init(|| async {
                let svg = bimi::fetch_svg(&kept.url).await;
                let fetched = svg.clone();
                self.in_store(move |store| {
                    let _ = store.set_logo_download(id, fetched.as_deref(), list_view::now_ms());
                })
                .await;
                svg
            })
            .await
            .clone();
        // the next ask reads the store
        self.downloads.lock().unwrap_or_else(|p| p.into_inner()).remove(&id);
        svg
    }
}

/// The source of a message, the date the server got it, whether the list marks it a bounce, the domains whose
/// verdicts its account trusts, and where it is
struct ViewSource {
    source: Arc<Vec<u8>>,
    /// A large message's text shown first, whose attachments have no content: their sizes are its own
    first: Option<Arc<pe_sync::TextFirst>>,
    received: Option<i64>,
    marked: bool,
    trusted: authres::Verifiers,
    /// The folder may show the card of a one-time code
    codes: bool,
    /// The folder is Junk E-mail, where no pictures load by themselves
    junk: bool,
    always_pictures: bool,
    trusted_senders: Vec<pe_store::TrustedSender>,
    /// The keys to read it with, when it may be signed or encrypted
    ring: Option<Arc<protect::KeyRing>>,
    account: AccountId,
    folder: FolderId,
    uid: u64,
    /// Why the account's lists failed their last one-click request this session, by list ([`list_bar::Facts`])
    list_failures: HashMap<String, String>,
}

/// The calendar part of `source` written into `dir` as invitation.ics (numbered when that is taken), its bytes as they
/// came whatever their charset; None for a message without one
fn write_invitation(source: &[u8], dir: &Path) -> Result<Option<PathBuf>> {
    let Ok(message) = pe_mime::parser::parse(source) else {
        return Ok(None);
    };
    let Some(part) = view::calendar_part(&message.attachments) else {
        return Ok(None);
    };
    let written = std::fs::create_dir_all(dir).and_then(|_| view::write_new(dir, "invitation.ics", &part.content));
    written.map(Some).map_err(|error| Error::Unavailable(error.to_string()))
}

/// Every address of every From header of a message (two senders are nobody's signature)
pub(crate) fn from_addresses(source: &[u8]) -> Vec<String> {
    // the top header block only, not the body (an encrypted one's ciphertext)
    let head = pe_mime::outline::outline(source)
        .root()
        .map_or(source, |root| &source[..root.body]);
    let Ok(message) = pe_mime::parser::parse(head) else {
        return Vec::new();
    };
    let addresses = |name: &str| -> Vec<String> {
        message
            .headers
            .iter()
            .filter(|header| header.key == name)
            .flat_map(|header| pe_mime::parser::parse_addresses(&header.value))
            .flat_map(|address| {
                address
                    .mailboxes()
                    .iter()
                    .map(|m| m.address.clone())
                    .collect::<Vec<_>>()
            })
            .collect()
    };
    let mut from = addresses("from");
    // a Sender other than the one From: someone else sent it, so no signature speaks for the From address (the
    // signatures read only a From of one address)
    for sender in addresses("sender") {
        if !from.iter().any(|address| address.eq_ignore_ascii_case(&sender)) {
            from.push(sender);
        }
    }
    from
}

/// Every attachment of `source` written into `dir` under its safe name, a file there kept and the new one numbered: how
/// many were saved, of how many
fn save_all(source: &[u8], dir: &Path) -> (usize, usize) {
    let files = view::attachments(source);
    let saved = files
        .iter()
        .filter(|(name, content)| view::write_new(dir, name, content).is_ok())
        .count();
    (saved, files.len())
}

/// A message file (.eml) read whole, up to 50 MB, refused when it is no mail: for Import and for opening a file in a
/// message window; with the date of its Date header
fn read_message_file(path: &std::path::Path) -> Result<(Vec<u8>, Option<i64>)> {
    let raw = read_limited(path)?;
    let shown = path.display().to_string();
    let not_one = |text: Text, error: &str| {
        Error::Unavailable(tr_args(text, &[("path", (&shown).into()), ("error", error.into())]))
    };
    let parsed = pe_mime::parser::parse(&raw).map_err(|_| not_one(Text::ErrorImportNotMail, ""))?;
    // a message has headers a mail program wrote; a text file parsed as one has none of these
    let looks_like_one = parsed.from.is_some() || parsed.message_id.is_some() || parsed.timestamp.is_some();
    if !looks_like_one {
        return Err(not_one(Text::ErrorImportNotMail, ""));
    }
    Ok((raw, parsed.timestamp))
}

/// A message file read whole, up to 50 MB, without looking at what it is: for a file a window already showed as mail
fn read_limited(path: &std::path::Path) -> Result<Vec<u8>> {
    const LIMIT: u64 = 50 * 1024 * 1024;
    let shown = path.display().to_string();
    let not_one = |text: Text, error: &str| {
        Error::Unavailable(tr_args(text, &[("path", (&shown).into()), ("error", error.into())]))
    };
    // opened once, read up to just past the limit: a file that grows meanwhile is still refused
    let file = std::fs::File::open(path).map_err(|e| not_one(Text::ErrorImportUnreadable, &e.to_string()))?;
    let mut raw = Vec::new();
    std::io::Read::read_to_end(&mut std::io::Read::take(file, LIMIT + 1), &mut raw)
        .map_err(|e| not_one(Text::ErrorImportUnreadable, &e.to_string()))?;
    if raw.len() as u64 > LIMIT {
        return Err(not_one(Text::ErrorImportTooLarge, ""));
    }
    Ok(raw)
}

/// An encrypted message's text for the search index, from what building its view decrypted, when the user lets the
/// index keep it and it does not have it yet; the window stores it as it takes the view ([`Core::message_view`])
fn decrypted_for_view<S: std::ops::Deref<Target = Store>>(
    found: &ViewSource,
    view: &mut MessageView,
    store: &impl Fn() -> Option<S>,
) {
    let Some((shown, subject)) = view.decrypted_source.take() else {
        return;
    };
    if store().is_some_and(|store| store.wants_decrypted_text(found.folder, found.uid).unwrap_or(false)) {
        view.decrypted = Some((found.folder, found.uid, search::index_text(&shown), subject));
    }
}

/// The rows of a list: an encrypted message not opened yet (or whose text the index does not keep) says so on its
/// line of first words
fn encrypted_lines(mut found: Vec<Message>) -> Vec<Message> {
    for message in &mut found {
        if message.info.protection == pe_store::Protection::Encrypted
            && message.snippet.as_deref().is_none_or(str::is_empty)
        {
            message.snippet = Some(pe_i18n::tr(pe_i18n::Text::ListEncrypted));
            message.snippet_is_state = true;
        }
    }
    found
}

/// Whether a folder shows the cards and bars about a message's sender (a one-time code, the mailing-list bar): not Junk
/// E-mail (a code may be bait, leaving a list confirms the address to a spammer), Sent Items or Drafts (the user's own
/// mail)
pub(crate) fn sender_cards_shown(folder: &pe_store::FolderInfo) -> bool {
    !matches!(folder.special_use.as_deref(), Some("\\Junk" | "\\Sent" | "\\Drafts"))
}

/// The view of a message's source, its date the server's when it has no Date header; None when `dropped` said to
/// give up. `store` gives the store a bounce needs: the message it returns is looked up there, and a bounce the list
/// did not mark yet (one found by the heuristics) is marked, with `events` told the folder changed. `previews` shows
/// its pictures and PDF files after the text ([`Core::preview_plan`]).
fn finish_view<S: std::ops::Deref<Target = Store>>(
    found: &ViewSource,
    allow_remote_images: bool,
    dropped: &dyn Fn() -> bool,
    store: impl Fn() -> Option<S>,
    events: &dyn Fn(Event),
    mut previews: Option<previews::PreviewPlan>,
) -> Option<MessageView> {
    // a large message's text first: its files are tiles that say they are on their way
    if let (Some(plan), Some(first)) = (previews.as_mut(), found.first.as_ref()) {
        plan.downloading = Some(first.sizes.clone());
    }
    let find = |message_id: &str| {
        store()?
            .find_message_id(found.account, message_id)
            .ok()
            .flatten()
            // the bounce itself is not the message it returns
            .filter(|at| (at.folder, at.uid) != (found.folder, found.uid))
    };
    let trust = view::Trust {
        verifiers: &found.trusted,
        codes: found.codes,
        pictures: pictures::Rules {
            always: found.always_pictures,
            junk: found.junk,
            senders: &found.trusted_senders,
        },
        ring: found.ring.as_deref(),
        previews: previews.as_ref(),
    };
    let mut view = view::build_unless(&found.source, allow_remote_images, &trust, dropped, &find)?;
    if view.preview_token.is_some() {
        view.preview_source = Some(previews::PreviewSource::Stored {
            folder: found.folder,
            uid: found.uid,
        });
        if let Some(plan) = &previews {
            plan.preparing_of(&mut view);
        }
    }
    decrypted_for_view(found, &mut view, &store);
    // a large message's text first: its attachments without content, their sizes from its structure, listed by the
    // same rules
    if let Some(first) = found
        .first
        .as_ref()
        .filter(|first| first.sizes.len() == view.attachments.len())
    {
        for (attachment, size) in view.attachments.iter_mut().zip(&first.sizes) {
            attachment.set_size(*size);
        }
    }
    // without a Date header, the date the list shows: when the server got it
    view.date = view.date.or(found.received);
    // the bar of a mailing list's message, as the store remembers its list
    if let Some(store) = store() {
        let failed = view.list.key.as_ref().and_then(|key| found.list_failures.get(key));
        let facts = list_bar::Facts {
            shown_here: found.codes,
            arrived: found.received,
            failed: failed.map(String::as_str),
            ..Default::default()
        };
        view.list_bar = list_bar::bar_in(&store, found.account, &view.list, facts);
    }
    // without a logo, the contact's picture the list's row has: one decision for both, so they never differ
    if !view.has_logo
        && let Some(row) = store().and_then(|store| store.message(found.folder, found.uid).ok().flatten())
        && let (senders::PictureKind::Contact, key) = senders::picture(&row)
    {
        view.picture = key;
    }
    if view.bounce
        && !found.marked
        && store().is_some_and(|store| store.mark_bounce(found.folder, found.uid).unwrap_or(false))
    {
        events(Event::FolderChanged {
            account: found.account,
            folder: found.folder,
        });
    }
    Some(view)
}

#[cfg(test)]
mod write_out_tests {
    #[test]
    fn files_written_out_in_a_folder_of_this_users_own() {
        let files = vec![
            ("a.eml".to_string(), b"one".to_vec()),
            ("a.eml".to_string(), b"two".to_vec()),
        ];
        let paths = super::write_out("test", files).unwrap();
        assert_eq!(std::fs::read(&paths[0]).unwrap(), b"one");
        assert_eq!(std::fs::read(&paths[1]).unwrap(), b"two");
        assert_ne!(paths[0].parent(), paths[1].parent());
        let dir = paths[0].parent().unwrap().parent().unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(dir).unwrap().permissions().mode() & 0o777, 0o700);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
