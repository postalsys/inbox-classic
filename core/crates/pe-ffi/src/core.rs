//! The mail engine through C: a `PeCore` handle, lists of rows, the message view, and events
//! delivered to a callback.
//!
//! Rows are `repr(C)` structs whose strings belong to the list or view they came from: they stay
//! valid until that is freed. Functions that fail return NULL, 0 or false.

use std::ffi::{CStr, CString, c_char, c_void};
use std::ptr::{null, null_mut};

use pe_core::unsubscribe::Unsubscribe;
use pe_core::{Core, DraftKind, Event, FailureKind, Outgoing, SignInWith};
use pe_imap::SpecialUse;
use pe_store::{AccountSettings, Security, Sort, SortField};

use crate::{c_string, guard, into_c_string};

/// Owns the strings of rows handed to C
#[derive(Default)]
pub(crate) struct Strings(Vec<CString>);

impl Strings {
    /// A C string that lives as long as `self`; NUL inside is replaced
    pub(crate) fn add(&mut self, text: &str) -> *const c_char {
        let text = c_string(text.to_string());
        // the bytes are on the heap, moving the CString into the Vec does not move them
        let pointer = text.as_ptr();
        self.0.push(text);
        pointer
    }
}

/// The rows of a list handed to C, with the strings they point to
pub(crate) struct Rows<T> {
    rows: Vec<T>,
    _strings: Strings,
}

impl<T> Rows<T> {
    pub(crate) fn new<S>(items: &[S], mut row: impl FnMut(&S, &mut Strings) -> T) -> Self {
        let mut strings = Strings::default();
        let rows = items.iter().map(|item| row(item, &mut strings)).collect();
        Rows {
            rows,
            _strings: strings,
        }
    }

    pub(crate) fn count(list: Option<&Self>) -> usize {
        list.map_or(0, |list| list.rows.len())
    }

    pub(crate) fn get(list: Option<&Self>, index: usize) -> *const T {
        list.and_then(|list| list.rows.get(index)).map_or(null(), |row| row)
    }
}

/// Moves a value to C
pub(crate) fn handed<T>(value: T) -> *mut T {
    Box::into_raw(Box::new(value))
}

/// Frees what [`handed`] gave C
///
/// # Safety
/// `value` must be NULL or from [`handed`], freed once.
pub(crate) unsafe fn take_back<T>(value: *mut T) {
    if !value.is_null() {
        // SAFETY: as the caller guarantees
        drop(unsafe { Box::from_raw(value) });
    }
}

/// Reads a C string argument; None for NULL or invalid UTF-8
///
/// # Safety
/// `text` must be NULL or a NUL-terminated string.
pub(crate) unsafe fn arg<'a>(text: *const c_char) -> Option<&'a str> {
    if text.is_null() {
        return None;
    }
    // SAFETY: the caller guarantees a NUL-terminated string
    unsafe { CStr::from_ptr(text) }.to_str().ok()
}

// ---- events ----

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeEventKind {
    SyncStarted = 1,
    /// Comes after everything the sync found, failures included; `failure` is what kept it from finishing, `None`
    /// when it did (the account is online)
    SyncFinished = 2,
    /// The folder list of `account` changed
    FoldersChanged = 3,
    /// The messages of `folder` or their flags changed
    FolderChanged = 4,
    /// `pe_message_view` can show `folder`/`uid` now
    MessageReady = 5,
    /// Work for `account` failed: `failure` and `message` say what
    Failed = 6,
    /// A message from `account` was sent; `message` is its subject
    MessageSent = 7,
    /// The lookup `uid` of `pe_autoconfig_start` is done: `pe_autoconfig_result`
    AutoconfigDone = 8,
    /// The sign-in `uid` of `pe_sign_in_begin` finished: `pe_sign_in_result`
    SignInDone = 9,
    /// The view `uid` of `pe_message_view_start` is built: `pe_message_view_result`
    ViewReady = 10,
    /// The Outbox of `account` changed: a message went in or out, or did not go: `pe_outbox`
    OutboxChanged = 11,
    /// The draft whose Message-ID is `detail` is in the Drafts of `account` on the server; when `message` is not
    /// NULL it was not saved, and that says why
    DraftSaved = 12,
    /// The check `uid` of `pe_sign_in_app_check` is done: `pe_sign_in_app_check_result`
    SignInAppChecked = 13,
    /// New unread mail in the Inbox `folder` of `account`, or in a watched conversation in another folder of the
    /// user's: `count` messages, `uid` the newest, `message` the notification's title and `detail` its text, to show as
    /// they are
    NewMail = 14,
    /// The unsubscribe `uid` of `pe_unsubscribe` is done; `message` says why not when it is not NULL
    Unsubscribed = 15,
    /// The logo `uid` of `pe_logo_start` is drawn, or there was none: `pe_logo_result`
    LogoReady = 16,
    /// `folder`/`uid` (opened with `pe_message_open`) could not be downloaded: `failure` and `message` say why, for
    /// `pe_reader_page`. Opening it again tries again
    MessageFailed = 17,
    /// An AI agent needs the user to answer question `uid`: `pe_agent_ask_kind`
    AgentAsk = 18,
    /// What AI agents did changed: `pe_agent_log`
    AgentLogChanged = 19,
    /// Messages are going to another account: `message` says how far ("Moving 3 of 12 messages to Archive..."), and at
    /// the end what was done ("Moved 12 messages to Archive")
    Transferring = 20,
    /// The folder `folder` of `account` made with `pe_folder_create` is there (to choose it in the window that made it)
    FolderCreated = 21,
    /// The picture `uid` of `pe_picture_start` (a row's sender) is drawn, or there was none: `pe_picture_result`
    PictureReady = 22,
    /// A message the user sent from `account` waits `count` seconds in the Outbox before it goes; `message` is its
    /// subject. `pe_undo_send` takes it back meanwhile.
    SendWaiting = 23,
    /// The message rules sorted `count` messages of `account`'s new mail, or of its Inbox when one was applied there
    RulesApplied = 24,
    /// OpenPGP keys were looked up (`pe_compose_find_keys`, `pe_compose_find_key`, `pe_pgp_find_handle`,
    /// `pe_contact_find_key`) and what was found is in the key book already: the window that asked takes the words
    /// with `pe_pgp_find_result` (the request in `uid`); with `count` above 0 (that many addresses got a key) the
    /// windows that show keys read them again (the Address Book's marks, a contact's keys)
    KeysFound = 25,
    /// An own key was published (`pe_pgp_publish`): `pe_pgp_publish_result` with the request in `uid`
    KeyPublished = 26,
    /// Accounts were added other than through the account form (an import): read the accounts again
    AccountsChanged = 27,
    /// Settings, trusted senders, sign-in apps or message rules changed other than through their windows (an
    /// import): read them again
    SettingsChanged = 28,
    /// The address book changed other than through its window (an import)
    AddressBookChanged = 29,
    /// The OpenPGP keys changed other than through their window (an import)
    KeysChanged = 30,
    /// The list load `uid` of `pe_list_view_load` is read: `pe_list_load_result`
    ListReady = 31,
    /// The page `uid` of `pe_list_view_load_page` is read: `pe_list_load_result`
    ListPageReady = 32,
    /// The read `uid` started off the window thread is done: `pe_draft_result` (`pe_message_draft_start`,
    /// `pe_draft_open_start`), `pe_attachment_data_result` (`pe_attachment_data_start`),
    /// `pe_attachment_open_result` (`pe_attachment_open_start`) or `pe_selection_summary_result`
    /// (`pe_selection_summary_start`)
    ReadDone = 33,
    /// The server did not do what the user asked of `count` messages of `folder` of `account` (a move, a delete, Mark
    /// All Read), so the store took it back: the rows are as they were again (a `FolderChanged` came first), and
    /// `message` says what and why, for a bar over the list
    ActionUndone = 34,
    /// The action `uid` of `pe_selection_act_start` or `pe_mark_read_start` is done in the store and handed to the
    /// server: `message` is what the status bar says; with `failure` `Other` it was refused, and `message` says why
    Acted = 35,
    /// The picture of a preview the document server asked for (`pe_preview_ask`, the ask in `uid`) is there, or will
    /// not be: `pe_preview_answer` gives what to answer the web view with
    PreviewAnswered = 36,
    /// A PDF file ended the app while it was drawn, so PDF previews are now off (`pe_pdf_previews`); the documents
    /// built from now on say so where the previews are
    PdfPreviewsOff = 37,
    /// The printout `pe_print_start` started (its request in `uid`) is made: `pe_print_result` gives the document
    PrintReady = 38,
    /// The files a view showed as "Preparing..." (not described in time) are described now: the window showing
    /// the view whose `preview_token` is `detail` builds it again, keeping its scroll as after `pe_preview_show`.
    /// Once a view, never for one whose previews ended (`pe_previews_end`)
    PreviewsPrepared = 39,
    /// A mailing list was asked to let the user go, or a request failed: the windows read the bar of the message they
    /// show again (`pe_list_bar`)
    ListsChanged = 40,
    /// Settings sync read what the other computers wrote: answer with `pe_settings_sync_continue`
    SettingsSyncReady = 41,
    /// Settings sync's state changed, a probe or the computers have their answer, or a sync brought news: the Sync
    /// settings read `pe_settings_sync_state` again, the windows take `pe_settings_sync_news`
    SettingsSyncChanged = 42,
    /// What `account` shows of its sign-in and connection changed: read `pe_account_status`, the status bar
    /// (`pe_accounts_status_text` or `pe_accounts_summary`), the bar over the list (`pe_status_account_for`) and the
    /// folder tree (`pe_folder_tree`) again. With `count` 1 the app shows its one dialog for the state now
    /// (`PeAccountStatus` `prompt`), and while in the background a notification: the only place that dialog comes
    /// from (a `Failed` with AUTHENTICATION is for the status bar alone). It comes before the `Failed` of the same
    /// refusal.
    AccountStateChanged = 43,
    /// The first download of `folder` of `account` went on, began or ended (`folder` 0: of the account, as its sync
    /// began or ended): read `pe_list_download` for the list shown, `pe_download_status_text` for the status bar and
    /// the folder tree's `downloading` marks again. A batch stored comes with a `FolderChanged` too.
    DownloadProgress = 44,
    /// The server's BODYSTRUCTURE of `folder`/`uid` is here, or could not be fetched: an open Message Inspector of it
    /// takes it in (`pe_inspection_refresh`), a Copy BODYSTRUCTURE waiting for it copies
    /// `pe_message_body_structure_to_copy`
    StructureFetched = 45,
    /// The check `uid` of `pe_update_check_start` is done: `pe_update_check_result`
    UpdateChecked = 46,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeFailureKind {
    None = 0,
    /// Not reachable now, try again later
    Network = 1,
    /// TLS failed
    Security = 2,
    /// The password was refused, or there is none
    Authentication = 3,
    Other = 4,
}

impl From<PeFailureKind> for FailureKind {
    fn from(kind: PeFailureKind) -> Self {
        match kind {
            PeFailureKind::Network => FailureKind::Network,
            PeFailureKind::Security => FailureKind::Security,
            PeFailureKind::Authentication => FailureKind::Authentication,
            PeFailureKind::None | PeFailureKind::Other => FailureKind::Other,
        }
    }
}

impl From<FailureKind> for PeFailureKind {
    fn from(kind: FailureKind) -> Self {
        match kind {
            FailureKind::Network => PeFailureKind::Network,
            FailureKind::Security => PeFailureKind::Security,
            FailureKind::Authentication => PeFailureKind::Authentication,
            FailureKind::Other => PeFailureKind::Other,
        }
    }
}

/// An event; valid only during the callback
#[repr(C)]
pub struct PeEvent {
    pub kind: PeEventKind,
    pub account: i64,
    pub folder: i64,
    pub uid: u64,
    pub failure: PeFailureKind,
    /// UTF-8: why, for `Failed`; what was taken back and why, for `ActionUndone`; what was done or why not, for
    /// `Acted`; the subject, for `MessageSent`; why not, for a `DraftSaved` that did not save; the
    /// notification's title, for `NewMail`; how far it is or what was done, for `Transferring`. NULL otherwise
    pub message: *const c_char,
    /// UTF-8: the Message-ID of the draft, for `DraftSaved`; the notification's text, for `NewMail`; the view's
    /// `preview_token`, for `PreviewsPrepared`. NULL otherwise
    pub detail: *const c_char,
    /// How many messages, for `NewMail`, `RulesApplied` and `ActionUndone`; the seconds left, for `SendWaiting`; how
    /// many addresses got a key, for `KeysFound`; 1 when the app shows its dialog, for `AccountStateChanged`; 0 otherwise
    pub count: u64,
}

/// Called on a worker thread, never on the thread that called into the core: copy what is
/// needed and post it to the window thread. It must not throw (make it `noexcept`), wait for
/// the window thread, or call `pe_core_close`.
pub type PeEventCallback = Option<unsafe extern "C" fn(context: *mut c_void, event: *const PeEvent)>;

struct Callback {
    function: unsafe extern "C" fn(*mut c_void, *const PeEvent),
    context: *mut c_void,
}

// SAFETY: the C side promises a callback and context that may be used from any thread
unsafe impl Send for Callback {}
// SAFETY: as above
unsafe impl Sync for Callback {}

impl Callback {
    fn deliver(&self, event: Event) {
        let (kind, account, folder, uid) = match &event {
            Event::SyncStarted { account } => (PeEventKind::SyncStarted, *account, 0, 0),
            Event::SyncFinished { account, .. } => (PeEventKind::SyncFinished, *account, 0, 0),
            Event::FoldersChanged { account } => (PeEventKind::FoldersChanged, *account, 0, 0),
            Event::FolderChanged { account, folder } => (PeEventKind::FolderChanged, *account, *folder, 0),
            Event::DownloadProgress { account, folder } => (PeEventKind::DownloadProgress, *account, *folder, 0),
            Event::MessageReady { folder, uid } => (PeEventKind::MessageReady, 0, *folder, *uid),
            Event::StructureFetched { folder, uid } => (PeEventKind::StructureFetched, 0, *folder, *uid),
            Event::Failed { account, .. } => (PeEventKind::Failed, *account, 0, 0),
            Event::MessageSent { account, .. } => (PeEventKind::MessageSent, *account, 0, 0),
            Event::SendWaiting { account, .. } => (PeEventKind::SendWaiting, *account, 0, 0),
            Event::RulesApplied { account, .. } => (PeEventKind::RulesApplied, *account, 0, 0),
            Event::DraftSaved { account, .. } => (PeEventKind::DraftSaved, *account, 0, 0),
            Event::AutoconfigDone { request } => (PeEventKind::AutoconfigDone, 0, 0, *request),
            Event::UpdateChecked { request } => (PeEventKind::UpdateChecked, 0, 0, *request),
            Event::KeysFound { request, .. } => (PeEventKind::KeysFound, 0, 0, *request),
            Event::KeyPublished { request } => (PeEventKind::KeyPublished, 0, 0, *request),
            Event::SignInDone { request } => (PeEventKind::SignInDone, 0, 0, *request),
            Event::SignInAppChecked { request } => (PeEventKind::SignInAppChecked, 0, 0, *request),
            Event::ViewReady { request } => (PeEventKind::ViewReady, 0, 0, *request),
            // the core's own: the document servers wait for PreviewAnswered
            Event::PreviewReady { .. } => return,
            Event::PreviewAnswered { ask } => (PeEventKind::PreviewAnswered, 0, 0, *ask),
            Event::PdfPreviewsOff => (PeEventKind::PdfPreviewsOff, 0, 0, 0),
            Event::PrintReady { request } => (PeEventKind::PrintReady, 0, 0, *request),
            Event::PreviewsPrepared { .. } => (PeEventKind::PreviewsPrepared, 0, 0, 0),
            Event::ListsChanged => (PeEventKind::ListsChanged, 0, 0, 0),
            Event::SettingsSyncReady => (PeEventKind::SettingsSyncReady, 0, 0, 0),
            Event::SettingsSyncChanged => (PeEventKind::SettingsSyncChanged, 0, 0, 0),
            Event::OutboxChanged { account } => (PeEventKind::OutboxChanged, *account, 0, 0),
            Event::NewMail {
                account, folder, uid, ..
            } => (PeEventKind::NewMail, *account, *folder, *uid),
            Event::Unsubscribed { request, .. } => (PeEventKind::Unsubscribed, 0, 0, *request),
            Event::LogoReady { request } => (PeEventKind::LogoReady, 0, 0, *request),
            Event::PictureReady { request } => (PeEventKind::PictureReady, 0, 0, *request),
            Event::MessageFailed { folder, uid, .. } => (PeEventKind::MessageFailed, 0, *folder, *uid),
            Event::AgentAsk { request } => (PeEventKind::AgentAsk, 0, 0, *request),
            Event::AgentLogChanged => (PeEventKind::AgentLogChanged, 0, 0, 0),
            Event::Transferring { .. } => (PeEventKind::Transferring, 0, 0, 0),
            Event::FolderCreated { account, folder } => (PeEventKind::FolderCreated, *account, *folder, 0),
            Event::AccountsChanged => (PeEventKind::AccountsChanged, 0, 0, 0),
            Event::SettingsChanged => (PeEventKind::SettingsChanged, 0, 0, 0),
            Event::AddressBookChanged => (PeEventKind::AddressBookChanged, 0, 0, 0),
            Event::KeysChanged => (PeEventKind::KeysChanged, 0, 0, 0),
            Event::ListReady { request } => (PeEventKind::ListReady, 0, 0, *request),
            Event::ListPageReady { request } => (PeEventKind::ListPageReady, 0, 0, *request),
            Event::ReadDone { request } => (PeEventKind::ReadDone, 0, 0, *request),
            Event::ActionUndone { account, folder, .. } => (PeEventKind::ActionUndone, *account, *folder, 0),
            Event::Acted { request, .. } => (PeEventKind::Acted, 0, 0, *request),
            Event::AccountStateChanged { account, .. } => (PeEventKind::AccountStateChanged, *account, 0, 0),
        };
        let count = match &event {
            Event::NewMail { count, .. } => *count as u64,
            Event::SendWaiting { seconds, .. } => *seconds,
            Event::RulesApplied { count, .. } => *count as u64,
            Event::ActionUndone { count, .. } => *count,
            Event::KeysFound { learned, .. } => *learned as u64,
            Event::AccountStateChanged { prompt, .. } => u64::from(*prompt),
            _ => 0,
        };
        let (failure, message, detail) = match event {
            Event::Failed { kind, message, .. } => (kind.into(), Some(c_string(message)), None),
            Event::MessageSent { subject, .. } | Event::SendWaiting { subject, .. } => {
                (PeFailureKind::None, Some(c_string(subject)), None)
            }
            Event::DraftSaved {
                message_id, problem, ..
            } => (PeFailureKind::None, problem.map(c_string), Some(c_string(message_id))),
            Event::NewMail { title, text, .. } => (PeFailureKind::None, Some(c_string(title)), Some(c_string(text))),
            Event::PreviewsPrepared { token } => (PeFailureKind::None, None, Some(c_string(token))),
            Event::Unsubscribed { problem, .. } => (PeFailureKind::None, problem.map(c_string), None),
            Event::MessageFailed { kind, message, .. } => (kind.into(), Some(c_string(message)), None),
            Event::SyncFinished { failure, .. } => (failure.map_or(PeFailureKind::None, Into::into), None, None),
            Event::Transferring { text } | Event::ActionUndone { text, .. } => {
                (PeFailureKind::None, Some(c_string(text)), None)
            }
            Event::Acted { said: Ok(text), .. } => (PeFailureKind::None, Some(c_string(text)), None),
            Event::Acted { said: Err(why), .. } => (PeFailureKind::Other, Some(c_string(why)), None),
            _ => (PeFailureKind::None, None, None),
        };
        let event = PeEvent {
            kind,
            account,
            folder,
            uid,
            failure,
            message: message.as_ref().map_or(null(), |m| m.as_ptr()),
            detail: detail.as_ref().map_or(null(), |d| d.as_ptr()),
            count,
        };
        // a panic must not unwind into C; the callback must not throw (see PeEventCallback)
        let _ = guard(|| {
            // SAFETY: the C side gave a valid callback; the event and its message live for the call
            unsafe { (self.function)(self.context, &event) }
        });
    }
}

// ---- the engine ----

/// The mail engine
pub struct PeCore {
    pub(crate) core: std::sync::Arc<Core>,
    /// The store's file, which names where agents reach this app
    pub(crate) store: std::path::PathBuf,
    /// The MCP server, once `pe_mcp_start` started it
    pub(crate) mcp: std::sync::Mutex<Option<pe_mcp::McpServer>>,
}

impl Drop for PeCore {
    fn drop(&mut self) {
        // the server lets go of the engine first, so the engine stops here, on this thread
        if let Some(mut mcp) = self.mcp.lock().unwrap_or_else(|p| p.into_inner()).take() {
            mcp.stop();
        }
    }
}

/// Opens the store at `path` (UTF-8, created when missing) and starts the engine. `callback` gets
/// the events, on worker threads, with `context`. NULL on failure. Close with `pe_core_close`.
///
/// # Safety
/// `path` must be a NUL-terminated string. `callback` and `context` must be usable from any
/// thread until `pe_core_close` returns.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_core_open(
    path: *const c_char,
    callback: PeEventCallback,
    context: *mut c_void,
) -> *mut PeCore {
    // SAFETY: as the caller guarantees
    unsafe { pe_core_open_with(path, 0, null(), callback, context) }
}

/// For `pe_core_open_with`: passwords and sign-ins are kept for this run only, not in the Credential Manager
/// (test runs, a shared computer)
pub const PE_OPEN_MEMORY_PASSWORDS: u32 = 1;

/// Like `pe_core_open`, with `PE_OPEN_*` flags. When `certificate_file` is not NULL, every server is checked
/// against the certificates in that file (PEM or DER) instead of the ones Windows trusts: for test servers. NULL when that file has no certificate.
///
/// # Safety
/// As `pe_core_open`; `certificate_file` is NULL or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_core_open_with(
    path: *const c_char,
    flags: u32,
    certificate_file: *const c_char,
    callback: PeEventCallback,
    context: *mut c_void,
) -> *mut PeCore {
    // SAFETY: as the caller guarantees
    let Some(path) = (unsafe { arg(path) }) else {
        return null_mut();
    };
    let trust = if certificate_file.is_null() {
        pe_net::Trust::Platform
    } else {
        // SAFETY: as the caller guarantees
        match unsafe { arg(certificate_file) }.and_then(|file| pe_net::Trust::pinned_file(file.as_ref())) {
            Some(pinned) => pinned,
            None => return null_mut(),
        }
    };
    let passwords = if flags & PE_OPEN_MEMORY_PASSWORDS != 0 {
        pe_core::PasswordStore::Memory
    } else {
        pe_core::PasswordStore::System
    };
    open(path, trust, passwords, callback, context)
}

fn open(
    path: &str,
    trust: pe_net::Trust,
    passwords: pe_core::PasswordStore,
    callback: PeEventCallback,
    context: *mut c_void,
) -> *mut PeCore {
    guard(|| {
        let callback = callback.map(|function| Callback { function, context });
        let options = pe_core::Options {
            trust,
            passwords,
            oauth_providers: Vec::new(),
            pgp_servers: None,
            sign_in_retry: None,
        };
        let core = Core::open_with(path, options, move |event| {
            if let Some(callback) = &callback {
                callback.deliver(event);
            }
        });
        core.map_or(null_mut(), |core| {
            handed(PeCore {
                core: std::sync::Arc::new(core),
                store: std::path::PathBuf::from(path),
                mcp: std::sync::Mutex::new(None),
            })
        })
    })
    .unwrap_or(null_mut())
}

/// Stops the engine: work that waits for the network is cancelled, after at most two seconds.
/// NULL is ignored. No event starts after it returns.
///
/// # Safety
/// `core` must be NULL or from `pe_core_open`, and not used after.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_core_close(core: *mut PeCore) {
    let _ = guard(|| {
        // SAFETY: as the caller guarantees
        unsafe { take_back(core) }
    });
}

/// Runs `f` on the core, `fallback` when it is NULL or `f` panics
///
/// # Safety
/// `core` must be NULL or a live handle from `pe_core_open`.
pub(crate) unsafe fn with<T>(core: *const PeCore, fallback: T, f: impl FnOnce(&Core) -> T) -> T {
    // SAFETY: as the caller guarantees
    unsafe { with_shared(core, fallback, |core| f(core)) }
}

/// [`with`] for the calls that start work in the background, which hold the core while it runs
///
/// # Safety
/// `core` must be NULL or a live handle from `pe_core_open`.
pub(crate) unsafe fn with_shared<T>(core: *const PeCore, fallback: T, f: impl FnOnce(&std::sync::Arc<Core>) -> T) -> T {
    // SAFETY: the caller guarantees a live handle
    let Some(core) = (unsafe { core.as_ref() }) else {
        return fallback;
    };
    guard(|| f(&core.core)).unwrap_or(fallback)
}

// ---- accounts ----

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeSecurity {
    /// TLS from the start (993, 465)
    Tls = 0,
    /// STARTTLS, required
    StartTls = 1,
    /// No encryption: test servers only
    Plain = 2,
}

impl From<Security> for PeSecurity {
    fn from(value: Security) -> Self {
        match value {
            Security::Tls => PeSecurity::Tls,
            Security::StartTls => PeSecurity::StartTls,
            Security::Plain => PeSecurity::Plain,
        }
    }
}

impl From<PeSecurity> for Security {
    fn from(value: PeSecurity) -> Self {
        match value {
            PeSecurity::Tls => Security::Tls,
            PeSecurity::StartTls => Security::StartTls,
            PeSecurity::Plain => Security::Plain,
        }
    }
}

/// Account settings; strings are UTF-8
#[repr(C)]
pub struct PeAccountSettings {
    pub name: *const c_char,
    pub email: *const c_char,
    pub username: *const c_char,
    pub imap_host: *const c_char,
    pub imap_port: u16,
    pub imap_security: PeSecurity,
    pub smtp_host: *const c_char,
    pub smtp_port: u16,
    pub smtp_security: PeSecurity,
}

/// # Safety
/// `settings` must be NULL or point to settings whose strings are NUL-terminated.
unsafe fn settings(settings: *const PeAccountSettings) -> Option<AccountSettings> {
    // SAFETY: as the caller guarantees
    let s = unsafe { settings.as_ref() }?;
    // SAFETY: as the caller guarantees
    let text = |p| unsafe { arg(p) }.map(str::to_string);
    Some(AccountSettings {
        name: text(s.name)?,
        email: text(s.email)?,
        username: text(s.username)?,
        imap_host: text(s.imap_host)?,
        imap_port: s.imap_port,
        imap_security: s.imap_security.into(),
        smtp_host: text(s.smtp_host)?,
        smtp_port: s.smtp_port,
        smtp_security: s.smtp_security.into(),
        auth: pe_store::Auth::Password,
    })
}

/// Adds an account; its id, or 0 on failure. The password is kept in memory for this run.
///
/// # Safety
/// `core` must be a live handle, `settings` valid settings, `password` a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_account_add(
    core: *const PeCore,
    settings: *const PeAccountSettings,
    password: *const c_char,
) -> i64 {
    // SAFETY: as the caller guarantees
    let (Some(settings), Some(password)) = (unsafe { self::settings(settings) }, unsafe { arg(password) }) else {
        return 0;
    };
    // SAFETY: as the caller guarantees
    unsafe { with(core, 0, |core| core.add_account(&settings, password).unwrap_or(0)) }
}

/// The signature of an account as sanitized HTML, for the signature editor; an empty string for none, NULL for no such
/// account. Free with `pe_string_free`.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_account_signature(core: *const PeCore, account: i64) -> *mut c_char {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            core.signature(account).map_or(null_mut(), into_c_string)
        })
    }
}

/// Keeps `html` (sanitized again) as the signature of an account; empty for none
///
/// # Safety
/// `core` must be a live handle, `html` NULL or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_account_set_signature(core: *const PeCore, account: i64, html: *const c_char) -> bool {
    // SAFETY: as the caller guarantees
    let html = unsafe { arg(html) }.unwrap_or_default().to_string();
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.set_signature(account, &html).is_ok()) }
}

/// Sets the account's own name for the folder list ("Gmail"): the Account name field of its Properties; empty for the
/// name on its mail
///
/// # Safety
/// `core` must be a live handle, `name` NULL or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_account_set_name(core: *const PeCore, account: i64, name: *const c_char) -> bool {
    // SAFETY: as the caller guarantees
    let name = unsafe { arg(name) }.unwrap_or_default().to_string();
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.set_account_name(account, &name).is_ok()) }
}

/// Puts `account` at `index` in the accounts' order (0 first, past the end last), which `pe_accounts`, the folder list
/// and the folder list (`pe_folder_tree`) follow. False when there is no such account.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_account_move(core: *const PeCore, account: i64, index: u32) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.move_account(account, index as usize).is_ok()) }
}

/// The account name a new account at `email` starts with ("Gmail", or the address's domain), for Add Mail Account to
/// show before it is added. Free with `pe_string_free`.
///
/// # Safety
/// `email` must be NULL or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_default_account_name(email: *const c_char) -> *mut c_char {
    // SAFETY: as the caller guarantees
    let email = unsafe { arg(email) }.unwrap_or_default().to_string();
    guard(|| into_c_string(pe_core::default_account_name(&email))).unwrap_or(null_mut())
}

/// What a new message, reply or forward from an account starts with in the editor: an empty line, then the signature
/// in a block the editor can swap for another account's; an empty string without a signature. Free with
/// `pe_string_free`.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_signature_block(core: *const PeCore, account: i64) -> *mut c_char {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            core.signature_block(account).map_or(null_mut(), into_c_string)
        })
    }
}

/// Changes the settings of an account
///
/// # Safety
/// `core` must be a live handle, `settings` valid settings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_account_update(
    core: *const PeCore,
    account: i64,
    settings: *const PeAccountSettings,
) -> bool {
    // SAFETY: as the caller guarantees
    let Some(settings) = (unsafe { self::settings(settings) }) else {
        return false;
    };
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.update_account(account, &settings).is_ok()) }
}

/// The settings of an account, for its Properties: a handle whose `PeAccountSettings` (strings owned by it) comes
/// from `pe_account_settings_info`; free with `pe_account_settings_free`. NULL for an unknown account.
pub struct PeAccountSettingsView {
    info: PeAccountSettings,
    _strings: Strings,
}

/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_account_settings(core: *const PeCore, account: i64) -> *mut PeAccountSettingsView {
    let security = PeSecurity::from;
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            let Some(account) = core
                .accounts()
                .ok()
                .and_then(|all| all.into_iter().find(|a| a.id == account))
            else {
                return null_mut();
            };
            let s = &account.settings;
            let mut strings = Strings::default();
            let info = PeAccountSettings {
                name: strings.add(&s.name),
                email: strings.add(&s.email),
                username: strings.add(&s.username),
                imap_host: strings.add(&s.imap_host),
                imap_port: s.imap_port,
                imap_security: security(s.imap_security),
                smtp_host: strings.add(&s.smtp_host),
                smtp_port: s.smtp_port,
                smtp_security: security(s.smtp_security),
            };
            handed(PeAccountSettingsView {
                info,
                _strings: strings,
            })
        })
    }
}

/// The settings of a `pe_account_settings` handle
///
/// # Safety
/// `view` must be NULL or a handle that was not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_account_settings_info(view: *const PeAccountSettingsView) -> *const PeAccountSettings {
    // SAFETY: as the caller guarantees
    unsafe { view.as_ref() }.map_or(null(), |view| &view.info)
}

/// # Safety
/// `view` must be NULL or a handle that was not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_account_settings_free(view: *mut PeAccountSettingsView) {
    if !view.is_null() {
        // SAFETY: as the caller guarantees
        drop(unsafe { Box::from_raw(view) });
    }
}

/// Removes an account with its folders and messages
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_account_remove(core: *const PeCore, account: i64) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.remove_account(account).is_ok()) }
}

/// Sets the password of an account for this run
///
/// # Safety
/// `core` must be a live handle, `password` a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_account_set_password(core: *const PeCore, account: i64, password: *const c_char) -> bool {
    // SAFETY: as the caller guarantees
    let Some(password) = (unsafe { arg(password) }) else {
        return false;
    };
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, false, |core| {
            core.set_password(account, password);
            true
        })
    }
}

/// An account as the folder tree shows it
#[repr(C)]
pub struct PeAccount {
    pub id: i64,
    pub name: *const c_char,
    pub email: *const c_char,
    /// The provider it signs in to through the browser, NONE for a password: a refused sign-in asks for
    /// `pe_sign_in_begin` and `pe_account_reauthorize`, not for a password. APP: with the sign-in app `app`
    pub oauth: PeOAuthProvider,
    /// The sign-in app of an `oauth` APP account, 0 otherwise
    pub app: i64,
    /// The name of what it signs in with ("Inbox Classic for Google", a sign-in app's name), empty for a password
    pub signs_in_with: *const c_char,
    /// The incoming (IMAP) server, for the Accounts list
    pub imap_host: *const c_char,
    /// "Name <address>", or the address alone when the name is empty or the same: how From and the account menus
    /// show the account
    pub label: *const c_char,
    /// What the folder tree calls it: its account name (`account_name`), or the name on its mail, with its address
    /// too when another account is called the same
    pub title: *const c_char,
    /// The account's own name for the folder list ("Gmail"), empty for none: the Account name field of Properties
    pub account_name: *const c_char,
}

/// The accounts; free with `pe_account_list_free`
pub struct PeAccountList(Rows<PeAccount>);

/// The accounts, NULL on failure
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_accounts(core: *const PeCore) -> *mut PeAccountList {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            let Ok(accounts) = core.accounts() else {
                return null_mut();
            };
            let titles = pe_core::account_titles(&accounts);
            let titled: Vec<_> = accounts.iter().zip(&titles).collect();
            handed(PeAccountList(Rows::new(&titled, |&(a, title), strings| {
                let with = SignInWith::of_auth_kind(&a.settings.auth);
                let (oauth, app) = with.map_or((PeOAuthProvider::None, 0), sign_in_pair);
                let signs_in_with = core.sign_in_name(&a.settings.auth).unwrap_or_default();
                PeAccount {
                    id: a.id,
                    name: strings.add(&a.settings.name),
                    email: strings.add(&a.settings.email),
                    imap_host: strings.add(&a.settings.imap_host),
                    label: strings.add(&pe_core::account_label(&a.settings.name, &a.settings.email)),
                    title: strings.add(title),
                    account_name: strings.add(&a.account_name),
                    oauth,
                    app,
                    signs_in_with: strings.add(&signs_in_with),
                }
            })))
        })
    }
}

/// # Safety
/// `list` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_account_list_count(list: *const PeAccountList) -> usize {
    // SAFETY: as the caller guarantees
    Rows::count(unsafe { list.as_ref() }.map(|list| &list.0))
}

/// Row `index`, NULL past the end
///
/// # Safety
/// `list` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_account_list_get(list: *const PeAccountList, index: usize) -> *const PeAccount {
    // SAFETY: as the caller guarantees
    Rows::get(unsafe { list.as_ref() }.map(|list| &list.0), index)
}

/// # Safety
/// `list` must be NULL or a list that was not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_account_list_free(list: *mut PeAccountList) {
    // SAFETY: as the caller guarantees
    unsafe { take_back(list) }
}

/// The calendar part of a message written to the folder `dir` as invitation.ics (numbered when that is taken), for the
/// calendar program to open: its path, NULL when the message has none or is not downloaded. Free with
/// `pe_string_free`.
///
/// # Safety
/// `core` must be a live handle, `dir` a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_invitation_file(
    core: *const PeCore,
    folder: i64,
    uid: u64,
    dir: *const c_char,
) -> *mut c_char {
    // SAFETY: as the caller guarantees
    let Some(dir) = (unsafe { arg(dir) }).map(std::path::PathBuf::from) else {
        return null_mut();
    };
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| match core.invitation_file(folder, uid, &dir) {
            Ok(Some(path)) => into_c_string(path.to_string_lossy().into_owned()),
            _ => null_mut(),
        })
    }
}

/// [`pe_invitation_file`] of a message file a window shows (`pe_file_view`), its path UTF-8
///
/// # Safety
/// `core` must be a live handle, `path` and `dir` NUL-terminated strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_file_invitation_file(
    core: *const PeCore,
    path: *const c_char,
    dir: *const c_char,
) -> *mut c_char {
    // SAFETY: as the caller guarantees
    let (Some(path), Some(dir)) = (unsafe { arg(path) }, unsafe { arg(dir) }) else {
        return null_mut();
    };
    let (path, dir) = (std::path::PathBuf::from(path), std::path::PathBuf::from(dir));
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| match core.file_invitation_file(&path, &dir) {
            Ok(Some(written)) => into_c_string(written.to_string_lossy().into_owned()),
            _ => null_mut(),
        })
    }
}

/// Draws the picture of a row of the list (its `picture` key) `size` pixels square in the background: `PictureReady`
/// follows with the request this returns; 0 for a key that names no picture
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_picture_start(core: *const PeCore, key: u64, size: u32) -> u64 {
    // SAFETY: as the caller guarantees
    unsafe { with_shared(core, 0, |core| core.picture_start(key, size).unwrap_or(0)) }
}

/// The pixels of a drawn picture: `size` x `size` BGRA with the alpha multiplied in, `len` bytes; NULL when there was
/// none. Taken once; free with `pe_bytes_free`.
///
/// # Safety
/// `core` must be a live handle, `len` a valid pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_picture_result(core: *const PeCore, request: u64, len: *mut usize) -> *mut u8 {
    // SAFETY: as the caller guarantees
    let Some(len) = (unsafe { len.as_mut() }) else {
        return null_mut();
    };
    *len = 0;
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| match core.picture_result(request) {
            Some(pixels) => {
                let pixels = pixels.into_boxed_slice();
                *len = pixels.len();
                Box::into_raw(pixels).cast()
            }
            None => null_mut(),
        })
    }
}

/// Draws the BIMI logo of a message (`has_logo`) `size` pixels square in the background: `LogoReady` follows with
/// the request this returns; 0 for a message without one
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_logo_start(core: *const PeCore, folder: i64, uid: u64, size: u32) -> u64 {
    // SAFETY: as the caller guarantees
    unsafe { with_shared(core, 0, |core| core.logo_start(folder, uid, size).unwrap_or(0)) }
}

/// The pixels of a drawn logo: `size` x `size` BGRA with the alpha multiplied in, `len` bytes; NULL when there was
/// none. Taken once; free with `pe_bytes_free`.
///
/// # Safety
/// `core` must be a live handle, `len` a valid pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_logo_result(core: *const PeCore, request: u64, len: *mut usize) -> *mut u8 {
    // SAFETY: as the caller guarantees
    let Some(len) = (unsafe { len.as_mut() }) else {
        return null_mut();
    };
    *len = 0;
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| match core.logo_result(request) {
            Some(pixels) => {
                let pixels = pixels.into_boxed_slice();
                *len = pixels.len();
                Box::into_raw(pixels).cast()
            }
            None => null_mut(),
        })
    }
}

/// Unsubscribes from the mailing list of a message the one-click way (`PeUnsubscribe` OneClick): in the background,
/// `Unsubscribed` follows with the request this returns; 0 for a message that offers no such way
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_unsubscribe(core: *const PeCore, folder: i64, uid: u64) -> u64 {
    // SAFETY: as the caller guarantees
    unsafe { with_shared(core, 0, |core| core.unsubscribe(folder, uid).unwrap_or(0)) }
}

/// The bar over a stored message of a mailing list as it is now, for a window showing it when `ListsChanged` comes: its
/// words and its button, as `PeMessageInfo` has them. Free with `pe_list_bar_free`.
#[repr(C)]
pub struct PeListBar {
    /// Empty when the message has no bar
    pub text: *mut c_char,
    /// Empty when the bar has no button
    pub button: *mut c_char,
}

/// [`PeListBar`] of `folder`/`uid`
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_list_bar(core: *const PeCore, folder: i64, uid: u64) -> PeListBar {
    // SAFETY: as the caller guarantees
    let bar = unsafe { with(core, None, |core| core.list_bar(folder, uid).ok().flatten()) }.unwrap_or_default();
    PeListBar {
        text: into_c_string(bar.text),
        button: into_c_string(bar.button),
    }
}

/// Frees the strings of a [`PeListBar`]
///
/// # Safety
/// `bar` must come from `pe_list_bar`, freed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_list_bar_free(bar: PeListBar) {
    // SAFETY: as the caller guarantees
    unsafe { crate::free_strings(&[bar.text, bar.button]) }
}

/// The message to write to leave the mailing list of `folder`/`uid` by mail (the list asks for one): its request is
/// remembered once a message to the list's address left the Outbox. NULL for a message whose list asks for no
/// message. Free with `pe_draft_free`.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_unsubscribe_draft(core: *const PeCore, folder: i64, uid: u64) -> *mut PeDraft {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            core.unsubscribe_draft(folder, uid)
                .map_or(null_mut(), |draft| draft_handle(&draft))
        })
    }
}

/// The page of the mailing list of `folder`/`uid` was opened in the browser to leave it: remembered, and
/// `ListsChanged` follows. False for a message that is not of such a list.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_unsubscribe_opened(core: *const PeCore, folder: i64, uid: u64) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.unsubscribe_opened(folder, uid).is_ok()) }
}

/// How many messages are unread in the Inboxes of all accounts (the tray and the taskbar show it); 0 also when the
/// core can not say
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_inbox_unread(core: *const PeCore) -> u64 {
    // SAFETY: as the caller guarantees
    unsafe { with(core, 0, |core| core.inbox_unread().unwrap_or(0)) }
}

/// How many flagged messages the Flagged row lists, of every account (not bold: they are not new)
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_flagged_count(core: *const PeCore) -> u64 {
    // SAFETY: as the caller guarantees
    unsafe { with(core, 0, |core| core.flagged_count().unwrap_or(0)) }
}

// ---- completing addresses ----

/// Someone (or a group of the address book) to complete an address with
#[repr(C)]
pub struct PeContact {
    /// The person's name, or the group's
    pub name: *const c_char,
    /// Empty for a group
    pub address: *const c_char,
    /// As it goes in an address field: `Name <address>`, the name quoted where it needs it, or the address alone; for
    /// a group its members so, separated by commas
    pub label: *const c_char,
    /// A group of the address book: shown by its `name`, it puts its members (`label`) in the field, and is not
    /// forgotten with `pe_contact_forget`
    pub group: bool,
    /// What was typed begins its name, address or label: the list may have it chosen for Return or Tab to take; when
    /// the first is not, nothing is chosen and what was typed stays
    pub completes: bool,
    /// What was typed begins its `label`: a field that fills the rest in as the user types may do so
    pub fills_in: bool,
}

pub struct PeContactList(Rows<PeContact>);

/// What completes an address field from `typed`: the people of the address book (each of their addresses) and its
/// groups whose name, nickname or address (a word of the name) starts with it, then those written to or heard from,
/// best first, at most `limit`, no address twice; NULL on failure
///
/// # Safety
/// `core` must be a live handle, `typed` NULL or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_contacts(core: *const PeCore, typed: *const c_char, limit: usize) -> *mut PeContactList {
    // SAFETY: as the caller guarantees
    let typed = unsafe { arg(typed) }.unwrap_or_default().to_string();
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            let Ok(found) = core.completions(&typed, limit) else {
                return null_mut();
            };
            handed(PeContactList(Rows::new(&found, |c, strings| PeContact {
                name: strings.add(&c.name),
                address: strings.add(&c.address),
                label: strings.add(&c.label),
                group: c.group,
                completes: c.completes,
                fills_in: c.inline,
            })))
        })
    }
}

/// # Safety
/// `list` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_contact_list_count(list: *const PeContactList) -> usize {
    // SAFETY: as the caller guarantees
    Rows::count(unsafe { list.as_ref() }.map(|list| &list.0))
}

/// Row `index`, NULL past the end
///
/// # Safety
/// `list` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_contact_list_get(list: *const PeContactList, index: usize) -> *const PeContact {
    // SAFETY: as the caller guarantees
    Rows::get(unsafe { list.as_ref() }.map(|list| &list.0), index)
}

/// # Safety
/// `list` must be NULL or a list that was not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_contact_list_free(list: *mut PeContactList) {
    // SAFETY: as the caller guarantees
    unsafe { take_back(list) }
}

/// Takes someone out of the people written to or heard from for good (a person of the address book stays there)
///
/// # Safety
/// `core` must be a live handle, `address` NULL or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_contact_forget(core: *const PeCore, address: *const c_char) -> bool {
    // SAFETY: as the caller guarantees
    let address = unsafe { arg(address) }.unwrap_or_default().to_string();
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.forget_contact(&address).is_ok()) }
}

// ---- folders ----

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeSpecialUse {
    None = 0,
    Inbox = 1,
    Flagged = 2,
    Sent = 3,
    Drafts = 4,
    All = 5,
    Archive = 6,
    Junk = 7,
    Trash = 8,
}

fn special_use(flag: Option<&str>) -> PeSpecialUse {
    match flag.and_then(SpecialUse::from_flag) {
        None => PeSpecialUse::None,
        Some(SpecialUse::Inbox) => PeSpecialUse::Inbox,
        Some(SpecialUse::Flagged) => PeSpecialUse::Flagged,
        Some(SpecialUse::Sent) => PeSpecialUse::Sent,
        Some(SpecialUse::Drafts) => PeSpecialUse::Drafts,
        Some(SpecialUse::All) => PeSpecialUse::All,
        Some(SpecialUse::Archive) => PeSpecialUse::Archive,
        Some(SpecialUse::Junk) => PeSpecialUse::Junk,
        Some(SpecialUse::Trash) => PeSpecialUse::Trash,
    }
}

/// A folder as the folder tree shows it, in tree order
#[repr(C)]
pub struct PeFolder {
    pub id: i64,
    pub account: i64,
    /// The full name on the server
    pub path: *const c_char,
    /// The name to show, in the language for a special folder (Sent Items, Deleted Items)
    pub name: *const c_char,
    /// 0 for a top level folder
    pub depth: u32,
    /// The Inbox or a special folder: not renamed or deleted
    pub fixed: bool,
    /// Deleted Items or Junk E-mail: Empty Folder applies when it has messages (`total`)
    pub emptiable: bool,
    pub special_use: PeSpecialUse,
    /// False for a folder that only holds other folders
    pub selectable: bool,
    pub total: u64,
    pub unread: u64,
}

/// The folders of an account; free with `pe_folder_list_free`
pub struct PeFolderList(Rows<PeFolder>);

/// The folders of an account, NULL on failure
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_folders(core: *const PeCore, account: i64) -> *mut PeFolderList {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            let Ok(folders) = core.folders(account) else {
                return null_mut();
            };
            // the depth in the tree: listed ancestors only, so a folder whose parent is not listed is at the top
            let infos: Vec<_> = folders.iter().map(|f| &f.info).collect();
            let tree_depths = pe_core::tree_depths(&infos);
            let rows: Vec<_> = folders.iter().zip(tree_depths).collect();
            let rows = Rows::new(&rows, |(f, depth), strings| PeFolder {
                id: f.id,
                account: f.account_id,
                path: strings.add(&f.info.path),
                name: strings.add(&pe_core::folder_name(&f.info)),
                depth: u32::try_from(*depth).unwrap_or(u32::MAX),
                fixed: pe_core::is_fixed_folder(&f.info),
                emptiable: pe_core::emptiable(&f.info),
                special_use: special_use(f.info.special_use.as_deref()),
                selectable: f.info.selectable,
                total: f.total,
                unread: f.unread,
            });
            handed(PeFolderList(rows))
        })
    }
}

/// # Safety
/// `list` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_folder_list_count(list: *const PeFolderList) -> usize {
    // SAFETY: as the caller guarantees
    Rows::count(unsafe { list.as_ref() }.map(|list| &list.0))
}

/// Row `index`, NULL past the end
///
/// # Safety
/// `list` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_folder_list_get(list: *const PeFolderList, index: usize) -> *const PeFolder {
    // SAFETY: as the caller guarantees
    Rows::get(unsafe { list.as_ref() }.map(|list| &list.0), index)
}

/// # Safety
/// `list` must be NULL or a list that was not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_folder_list_free(list: *mut PeFolderList) {
    // SAFETY: as the caller guarantees
    unsafe { take_back(list) }
}

/// What a row of the folder list is
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeTreeRowKind {
    /// Every account's Inbox in one list (several accounts)
    AllInboxes = 0,
    /// An account's Inbox under All Inboxes, named after the account
    AccountInbox = 1,
    /// Every flagged message
    Flagged = 2,
    /// An account's heading (several accounts)
    Account = 3,
    /// A folder (with one account, its Inbox too)
    Folder = 4,
    /// Every account's Sent Items, each under it named after the account
    AllSent = 5,
    /// Every account's Drafts, each under it named after the account
    AllDrafts = 6,
}

/// The messages a row lists when chosen (`pe_list_view_set_list`)
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeTreeList {
    /// None (a heading)
    None = 0,
    /// The row's folder's
    Folder = 1,
    AllInboxes = 2,
    Flagged = 3,
    AllSent = 4,
    AllDrafts = 5,
}

impl From<PeTreeList> for pe_core::tree::TreeList {
    fn from(list: PeTreeList) -> Self {
        use pe_core::tree::TreeList;
        match list {
            PeTreeList::None => TreeList::None,
            PeTreeList::Folder => TreeList::Folder,
            PeTreeList::AllInboxes => TreeList::AllInboxes,
            PeTreeList::Flagged => TreeList::Flagged,
            PeTreeList::AllSent => TreeList::AllSent,
            PeTreeList::AllDrafts => TreeList::AllDrafts,
        }
    }
}

impl From<pe_core::tree::TreeList> for PeTreeList {
    fn from(list: pe_core::tree::TreeList) -> Self {
        use pe_core::tree::TreeList;
        match list {
            TreeList::None => PeTreeList::None,
            TreeList::Folder => PeTreeList::Folder,
            TreeList::AllInboxes => PeTreeList::AllInboxes,
            TreeList::Flagged => PeTreeList::Flagged,
            TreeList::AllSent => PeTreeList::AllSent,
            TreeList::AllDrafts => PeTreeList::AllDrafts,
        }
    }
}

/// The menu a row's right-click opens
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeTreeMenu {
    /// None (Flagged)
    None = 0,
    /// Mark All Read only (All Inboxes)
    MarkRead = 1,
    /// A folder's: Mark All Read, New Folder, Rename, Delete, Empty
    Folder = 2,
    /// An account's
    Account = 3,
}

/// A row of the folder list, in its order (`pe_folder_tree`)
#[repr(C)]
pub struct PeTreeRow {
    pub kind: PeTreeRowKind,
    /// What stays the same for this row from one reading to the next (`inboxes`, `flagged`, `account:<id>`,
    /// `folder:<id>`): two readings with the same keys and depths in the same order have the same shape, and only
    /// their words and counts are to be updated; `pe_tree_reselect` finds the row to choose by it
    pub key: *const c_char,
    /// 0 for All Inboxes and Flagged
    pub account: i64,
    /// 0 for All Inboxes, Flagged and a heading
    pub folder: i64,
    pub depth: u32,
    pub label: *const c_char,
    /// What the folder bar and the window's title say when it is chosen ("Inbox - Gmail"), and a screen reader's name
    /// for it
    pub title: *const c_char,
    /// Its own unread messages (Flagged: how many are flagged, never bold)
    pub unread: u64,
    /// The unread messages under it, shown with its own while it is collapsed
    pub hidden: u64,
    /// The count it shows while open, and while collapsed (with those under it)
    pub count: u64,
    pub count_collapsed: u64,
    /// Shown bold while open, and while collapsed (`TreeRow::bold`)
    pub bold: bool,
    pub bold_collapsed: bool,
    /// It has rows under it
    pub parent: bool,
    pub selectable: bool,
    /// Messages can be dropped on it
    pub drop_target: bool,
    /// It can be dragged among its own kind to order the accounts, and its menu has Move Up and Move Down
    pub reorders_accounts: bool,
    /// Its menu opens the Properties of `account`: a heading's, and a folder's ending with Account Properties
    /// (`ui-account-properties-of`) on a row named after its account or on the only account's Inbox
    pub account_properties: bool,
    pub menu: PeTreeMenu,
    /// What it lists when chosen: `pe_list_view_set_list` with it and `folder`
    pub list: PeTreeList,
    /// With rows under it: it starts open (All Inboxes, a heading) or closed (All Sent, All Drafts), and whether the
    /// user's opening and closing of it is to be kept (by its `key`)
    pub starts_open: bool,
    pub remembers_open: bool,
    /// Where New Folder makes a folder with this row chosen: the account (0: New Folder does not apply) and the folder
    /// to make it in (0: the account's top)
    pub new_folder_account: i64,
    pub new_folder_parent: i64,
    /// Its icon's word: `inbox`, `sent`, `drafts`, `deleted`, `junk`, `archive`, `flagged`, `all`, `account` for a
    /// heading, or empty for any other folder
    pub icon: *const c_char,
    /// The sign-in state of `account` on the rows that stand for it (its heading, its Inbox under All Inboxes, the
    /// only account's Inbox): a warning while it needs a sign-in, another mark while it can not connect, NONE on every
    /// other row. The tree is read again on `AccountStateChanged`.
    pub mark: crate::PeAccountMark,
    /// The mark's tooltip (and what a screen reader says of it); empty without a mark
    pub mark_tooltip: *const c_char,
    /// Its messages are still being downloaded for the first time: a folder's own, or any of its account's on a
    /// heading. A quiet mark of activity, read again on `DownloadProgress`
    pub downloading: bool,
    /// The download's words for the mark's tooltip and a screen reader ("Downloading messages: 1,240 of 35,227");
    /// empty when not downloading
    pub download_tooltip: *const c_char,
    /// Of `downloading`: it downloads now (on a heading: any folder of its account), rather than waits its turn. Only
    /// a running one shows activity (a spinner, a sync glyph); a waiting one shows nothing but says so in its tooltip
    pub download_running: bool,
}

/// The rows of the folder list; free with `pe_tree_free`
pub struct PeTree(Rows<PeTreeRow>, Vec<pe_core::tree::TreeRow>);

/// The folder list of the main window, row by row in its order: one account starts with its Inbox and Flagged and
/// has no heading; several have All Inboxes (each Inbox under it), Flagged, then each account's heading with its other
/// folders. NULL on failure.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_folder_tree(core: *const PeCore) -> *mut PeTree {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            let Ok(rows) = core.folder_tree() else {
                return null_mut();
            };
            handed(PeTree(
                Rows::new(&rows, |row, strings| PeTreeRow {
                    kind: match row.kind {
                        pe_core::tree::TreeRowKind::AllInboxes => PeTreeRowKind::AllInboxes,
                        pe_core::tree::TreeRowKind::AccountInbox => PeTreeRowKind::AccountInbox,
                        pe_core::tree::TreeRowKind::Flagged => PeTreeRowKind::Flagged,
                        pe_core::tree::TreeRowKind::Account => PeTreeRowKind::Account,
                        pe_core::tree::TreeRowKind::Folder => PeTreeRowKind::Folder,
                        pe_core::tree::TreeRowKind::AllSent => PeTreeRowKind::AllSent,
                        pe_core::tree::TreeRowKind::AllDrafts => PeTreeRowKind::AllDrafts,
                    },
                    key: strings.add(&row.key),
                    account: row.account,
                    folder: row.folder,
                    depth: row.depth as u32,
                    label: strings.add(&row.label),
                    title: strings.add(&row.title),
                    unread: row.unread,
                    hidden: row.hidden,
                    count: row.shown(false),
                    count_collapsed: row.shown(true),
                    bold: row.bold(false),
                    bold_collapsed: row.bold(true),
                    parent: row.parent,
                    selectable: row.selectable,
                    drop_target: row.drop_target,
                    reorders_accounts: row.reorders_accounts,
                    account_properties: row.account_properties,
                    menu: match row.menu {
                        pe_core::tree::TreeMenu::None => PeTreeMenu::None,
                        pe_core::tree::TreeMenu::MarkRead => PeTreeMenu::MarkRead,
                        pe_core::tree::TreeMenu::Folder => PeTreeMenu::Folder,
                        pe_core::tree::TreeMenu::Account => PeTreeMenu::Account,
                    },
                    list: row.list.into(),
                    starts_open: row.starts_open,
                    remembers_open: row.remembers_open,
                    new_folder_account: row.new_folder_account,
                    new_folder_parent: row.new_folder_parent,
                    icon: strings.add(row.icon),
                    mark: row.mark.into(),
                    mark_tooltip: strings.add(&row.mark_tooltip),
                    downloading: row.downloading,
                    download_tooltip: strings.add(&row.download_tooltip),
                    download_running: row.download_running,
                }),
                rows,
            ))
        })
    }
}

/// # Safety
/// `tree` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_tree_count(tree: *const PeTree) -> usize {
    // SAFETY: as the caller guarantees
    Rows::count(unsafe { tree.as_ref() }.map(|tree| &tree.0))
}

/// Row `index`, NULL past the end
///
/// # Safety
/// `tree` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_tree_get(tree: *const PeTree, index: usize) -> *const PeTreeRow {
    // SAFETY: as the caller guarantees
    Rows::get(unsafe { tree.as_ref() }.map(|tree| &tree.0), index)
}

/// The row to choose in `tree` after the list was read again, given the `key` of the row chosen before: the same row,
/// or when it is gone (All Inboxes, Flagged or a heading after an account came or went) its account's Inbox or the
/// first Inbox. -1 when the folder chosen is gone.
///
/// # Safety
/// `tree` must be NULL or live, `key` NULL or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_tree_reselect(tree: *const PeTree, key: *const c_char) -> i64 {
    // SAFETY: as the caller guarantees
    let (Some(tree), Some(key)) = (unsafe { tree.as_ref() }, unsafe { arg(key) }) else {
        return -1;
    };
    pe_core::tree::reselect(&tree.1, key).map_or(-1, |at| at as i64)
}

/// Every account synced, then a barrier behind the sync in each account's worker: `pe_quiet` is false until every
/// barrier is passed, so until the syncs asked for now and everything queued before them are done (the deep test's
/// drivers)
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_sync_barrier(core: *const PeCore) {
    // SAFETY: as the caller guarantees
    unsafe { with_shared(core, (), |core| core.sync_barrier().unwrap_or(())) }
}

/// A folder's path as the server names it (modified UTF-7, IMAP's) as the user reads it, each level decoded. Free
/// with `pe_string_free`; NULL for NULL.
///
/// # Safety
/// `path` must be NULL or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_folder_path_decoded(path: *const c_char) -> *mut c_char {
    // SAFETY: as the caller guarantees
    let Some(path) = (unsafe { arg(path) }) else {
        return null_mut();
    };
    guard(|| into_c_string(pe_core::folder_path_decoded(path))).unwrap_or(null_mut())
}

/// Nothing asked of the core is under way: no sync asked for that has not finished, no action queued that is not done.
/// A sync asked for after a change finishes only after the commands queued before it, so a test waits for this
/// rather than for a time.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_quiet(core: *const PeCore) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, true, |core| core.quiet()) }
}

/// The row of the folder tree the user chose (its `key`), kept for the app to start with it next time
/// (`pe_tree_start`)
///
/// # Safety
/// `core` must be a live handle, `key` NULL or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_tree_chosen(core: *const PeCore, key: *const c_char) {
    // SAFETY: as the caller guarantees
    let Some(key) = (unsafe { arg(key) }) else {
        return;
    };
    // SAFETY: as the caller guarantees
    unsafe { with_shared(core, (), |core| core.tree_chosen(key).unwrap_or(())) }
}

/// The key of the row of the folder tree chosen when the app was closed (`pe_tree_chosen`), for the app to start with
/// that row when its tree has it; NULL when none was. Free with `pe_string_free`.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_tree_start(core: *const PeCore) -> *mut c_char {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            core.tree_start().ok().flatten().map_or(null_mut(), into_c_string)
        })
    }
}

/// # Safety
/// `tree` must be NULL or a list that was not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_tree_free(tree: *mut PeTree) {
    // SAFETY: as the caller guarantees
    unsafe { take_back(tree) }
}

/// The message counts of a folder; false when there is no such folder
///
/// # Safety
/// `core` must be a live handle; `total` and `unread` must be valid pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_folder_counts(core: *const PeCore, folder: i64, total: *mut u64, unread: *mut u64) -> bool {
    if total.is_null() || unread.is_null() {
        return false;
    }
    // SAFETY: as the caller guarantees
    let counts = unsafe { with(core, None, |core| core.folder(folder).ok().map(|f| (f.total, f.unread))) };
    let Some(counts) = counts else { return false };
    // SAFETY: the caller gave valid pointers
    unsafe { (*total, *unread) = counts };
    true
}

/// What the main window selects when it opens: with two or more accounts All Inboxes (`all_inboxes` true) and the
/// newest message of every Inbox, with one its Inbox and its newest message; `folder` the folder of the message (the
/// first account's Inbox when there is none), `uid` 0 when there is none; false when there is no account or its
/// Inbox is not known yet
///
/// # Safety
/// `core` must be a live handle; `all_inboxes`, `folder` and `uid` must be valid pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_start_message(
    core: *const PeCore,
    all_inboxes: *mut bool,
    folder: *mut i64,
    uid: *mut u64,
) -> bool {
    if all_inboxes.is_null() || folder.is_null() || uid.is_null() {
        return false;
    }
    // SAFETY: as the caller guarantees
    let start = unsafe { with(core, None, |core| core.start_message().ok().flatten()) };
    let Some(start) = start else { return false };
    // SAFETY: the caller gave valid pointers
    unsafe { (*all_inboxes, *folder, *uid) = (start.all_inboxes, start.folder, start.uid.unwrap_or(0)) };
    true
}

/// Which messages the message list shows by their state (`pe_list_view_set_show`)
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeShow {
    All = 0,
    Unread = 1,
    Flagged = 2,
    WithAttachments = 3,
}

impl From<PeShow> for pe_core::Show {
    fn from(show: PeShow) -> Self {
        match show {
            PeShow::All => pe_core::Show::All,
            PeShow::Unread => pe_core::Show::Unread,
            PeShow::Flagged => pe_core::Show::Flagged,
            PeShow::WithAttachments => pe_core::Show::WithAttachments,
        }
    }
}

/// Writes the messages before and after one (a folder of 0 at an end); false for none found
///
/// # Safety
/// The four pointers must be valid.
#[allow(clippy::type_complexity)]
pub(crate) unsafe fn put_neighbours(
    found: Option<(Option<pe_store::MessageRef>, Option<pe_store::MessageRef>)>,
    previous_folder: *mut i64,
    previous_uid: *mut u64,
    next_folder: *mut i64,
    next_uid: *mut u64,
) -> bool {
    let Some((previous, next)) = found else {
        return false;
    };
    let parts = |r: Option<pe_store::MessageRef>| r.map_or((0, 0), |r| (r.folder, r.uid));
    // SAFETY: as the caller guarantees
    unsafe {
        (*previous_folder, *previous_uid) = parts(previous);
        (*next_folder, *next_uid) = parts(next);
    }
    true
}

/// What Next Unread does next, see `pe_list_view_next_unread_step`
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeNextUnread {
    /// Nothing unread anywhere else (or a failure)
    None = 0,
    /// Select the message `next_folder`, `next_uid` of the list
    Message = 1,
    /// Ask `question`; on yes show the folder `next_folder` and take the step again from its top (uid 0)
    Ask = 2,
}

/// Writes a step of Next Unread for C
///
/// # Safety
/// The three pointers must be valid.
pub(crate) unsafe fn put_next_unread(
    step: Option<pe_core::NextUnread>,
    next_folder: *mut i64,
    next_uid: *mut u64,
    question: *mut *mut c_char,
) -> PeNextUnread {
    // SAFETY: as the caller guarantees
    unsafe {
        *question = null_mut();
        match step {
            Some(pe_core::NextUnread::Message(found)) => {
                (*next_folder, *next_uid) = (found.folder, found.uid);
                PeNextUnread::Message
            }
            Some(pe_core::NextUnread::Ask {
                folder,
                question: asked,
            }) => {
                (*next_folder, *next_uid) = (folder, 0);
                *question = into_c_string(asked);
                PeNextUnread::Ask
            }
            _ => PeNextUnread::None,
        }
    }
}

/// Whether the message `uid` is (still) in `folder`: a single row looked up. False on failure.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_message_exists(core: *const PeCore, folder: i64, uid: u64) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.has_message(folder, uid).unwrap_or(false)) }
}

/// The one folder the text of a search narrows it to (`in:sent`), by the name the app gives it ("Sent Items"); NULL for
/// every folder. Free with `pe_string_free`.
///
/// # Safety
/// `text` must be NULL or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_search_place(text: *const c_char) -> *mut c_char {
    // SAFETY: as the caller guarantees
    let text = unsafe { arg(text) }.unwrap_or_default().to_string();
    guard(move || Core::search_place(&text).map(into_c_string))
        .flatten()
        .unwrap_or(null_mut())
}

/// How many messages the search does not know the text of yet (their text is fetched in the background, newest
/// first, after each sync); 0 also when the core can not say
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_search_unindexed_count(core: *const PeCore) -> u64 {
    // SAFETY: as the caller guarantees
    unsafe { with(core, 0, |core| core.unindexed_count().unwrap_or(0)) }
}

// ---- messages ----

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeSortField {
    /// The Date header, the received date without one
    Date = 0,
    Received = 1,
    From = 2,
    Subject = 3,
    Size = 4,
}

/// The order a list is in, from C
pub(crate) fn sort_of(field: PeSortField, ascending: bool) -> Sort {
    Sort {
        field: field.into(),
        ascending,
    }
}

impl From<PeSortField> for SortField {
    fn from(value: PeSortField) -> Self {
        match value {
            PeSortField::Date => SortField::Date,
            PeSortField::Received => SortField::Received,
            PeSortField::From => SortField::From,
            PeSortField::Subject => SortField::Subject,
            PeSortField::Size => SortField::Size,
        }
    }
}

/// A row of the message list
#[repr(C)]
pub struct PeMessage {
    /// The folder it is in (the list of a search in every folder has messages of many)
    pub folder: i64,
    pub uid: u64,
    /// Seconds since the Unix epoch, valid when `has_date`
    pub date: i64,
    pub has_date: bool,
    pub size: u64,
    pub subject: *const c_char,
    /// The name of the sender, the address when there is no name
    pub from: *const c_char,
    pub from_address: *const c_char,
    pub recipients: *const c_char,
    pub seen: bool,
    pub flagged: bool,
    /// The colour of its flag (Apple Mail's): 0 when not flagged, 1 red, 2 orange, 3 yellow, 4 green, 5 blue, 6
    /// purple, 7 gray
    pub flag_color: u8,
    pub answered: bool,
    pub has_attachments: bool,
    /// Whether the row is bold: the message is unread, or the row is a collapsed conversation's with an unread message.
    /// The apps read this rather than decide from `seen` and the thread numbers.
    pub bold: bool,
    /// Its row's place in a list grouped by conversation (`pe_list_view_set_grouped`), all 0 and false otherwise: the
    /// conversation, how many messages it has in the list and how many are unread. A conversation is one row, never
    /// expanded: the reading pane shows all of it.
    pub thread: i64,
    pub thread_count: u32,
    pub thread_unread: u32,
    /// The row stands for a conversation of several messages (it shows a chevron or a +, an indicator only, and an
    /// action on it acts on them all). The apps read this rather than decide from the numbers above.
    pub thread_collapsed: bool,
    /// What the row says after its subject when it stands for a conversation of several messages: how many it has in
    /// the list and how many are new, "(3)", "(3, 1 new)"; empty for any other row
    pub thread_label: *const c_char,
    /// The message selecting the row opens in the reading pane: a collapsed conversation's focus (its oldest unread
    /// message, else its newest, whose sender and first words the row shows), else the row's own message
    pub open_folder: i64,
    pub open_uid: u64,
    /// Selecting the row shows its whole conversation in the reading pane (`pe_conversation_view_start`), not its
    /// message alone: every row of a list grouped by conversation
    pub shows_conversation: bool,
    /// Its conversation's mark: watched (the Watch column's glasses) or ignored (the Watch column's sign, and the row
    /// grey)
    pub mark: PeThreadMark,
    /// The row is grey, as its conversation is ignored. The apps read this rather than decide from `mark`.
    pub dimmed: bool,
    /// A notice that a message was not delivered, or not yet (a bounce): the list shows its icon in the attachment
    /// column's place
    pub bounce: bool,
    /// The first words of what the sender wrote, for the Columns list's third line: empty while the core has not read
    /// its text yet, or when it has none. A collapsed conversation's row has its own (its first message's). Text
    /// from the sender: shown as text, never as markup
    pub snippet: *const c_char,
    /// The sender's picture in the Columns list: its kind, and the key `pe_picture_start` draws it by (0 for none,
    /// the same key for every row of one picture, so the apps keep its pixels by it). Never one in a Junk folder
    pub picture_kind: PePictureKind,
    pub picture: u64,
    /// One or two letters for a sender without a picture ("AL" for Ann Lee), empty when there is no letter
    pub initials: *const c_char,
    /// The message is signed or encrypted as a whole (OpenPGP, from its structure): the list marks it
    pub protection: PeProtection,
    /// What that mark says (its tooltip, and the row's words for a screen reader): Encrypted or Signed; empty for
    /// neither
    pub protection_words: *const c_char,
    /// `snippet` says the message's state ("Encrypted message"), not words its sender wrote: shown in the list's
    /// secondary style for a state (italic)
    pub snippet_is_state: bool,
    /// Its emoji reactions' badge, after the subject ("👍❤️ 3"; a collapsed conversation's are its messages'); empty
    /// for none
    pub reactions: *const c_char,
}

/// Whether a message is signed or encrypted as a whole (a list row), or how the part an attachment came from was
/// protected (`PeAttachment`: signed with a confirmed signature, or encrypted, signed or not)
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeProtection {
    None = 0,
    Signed = 1,
    Encrypted = 2,
}

impl From<pe_store::Protection> for PeProtection {
    fn from(protection: pe_store::Protection) -> Self {
        match protection {
            pe_store::Protection::None => PeProtection::None,
            pe_store::Protection::Signed => PeProtection::Signed,
            pe_store::Protection::Encrypted => PeProtection::Encrypted,
        }
    }
}

/// What picture a row of the list has: none (the apps draw the initials), a brand's logo, or a contact's picture
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PePictureKind {
    None = 0,
    Logo = 1,
    Contact = 2,
}

impl From<pe_core::senders::PictureKind> for PePictureKind {
    fn from(kind: pe_core::senders::PictureKind) -> Self {
        match kind {
            pe_core::senders::PictureKind::None => PePictureKind::None,
            pe_core::senders::PictureKind::Logo => PePictureKind::Logo,
            pe_core::senders::PictureKind::Contact => PePictureKind::Contact,
        }
    }
}

/// A conversation's mark (Message > Watch Conversation, Ignore Conversation)
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeThreadMark {
    None = 0,
    Watch = 1,
    Ignore = 2,
}

impl From<pe_core::ThreadMark> for PeThreadMark {
    fn from(mark: pe_core::ThreadMark) -> Self {
        match mark {
            pe_core::ThreadMark::None => PeThreadMark::None,
            pe_core::ThreadMark::Watch => PeThreadMark::Watch,
            pe_core::ThreadMark::Ignore => PeThreadMark::Ignore,
        }
    }
}

/// A page of the message list; free with `pe_message_list_free`
pub struct PeMessageList(Rows<PeMessage>);

/// The rows of a page of the message list, handed to C
pub(crate) fn message_list(messages: &[pe_store::Message]) -> *mut PeMessageList {
    handed(PeMessageList(Rows::new(messages, |m, strings| {
        let info = &m.info;
        let (picture_kind, picture) = pe_core::senders::picture(m);
        PeMessage {
            folder: m.folder_id,
            uid: info.uid,
            date: info.display_date().unwrap_or(0),
            has_date: info.display_date().is_some(),
            size: info.size.unwrap_or(0),
            subject: strings.add(&info.subject),
            from: strings.add(info.sender()),
            from_address: strings.add(&info.from_address),
            recipients: strings.add(&info.recipients),
            seen: info.seen(),
            flagged: info.flagged(),
            flag_color: info.flag_color().map_or(0, |c| c as u8),
            answered: info.answered(),
            has_attachments: info.has_attachments,
            bold: m.bold(),
            thread: m.thread.map_or(0, |t| t.thread),
            thread_count: m.thread.map_or(0, |t| t.count),
            thread_unread: m.thread.map_or(0, |t| t.unread),
            thread_collapsed: m.thread.is_some_and(|t| t.collapsed()),
            thread_label: strings.add(
                &m.thread
                    .filter(|t| t.collapsed())
                    .map(|t| pe_core::thread_count(t.count, t.unread))
                    .unwrap_or_default(),
            ),
            open_folder: m.opens_at().folder,
            open_uid: m.opens_at().uid,
            shows_conversation: m.thread.is_some(),
            bounce: info.bounce,
            mark: m.mark.into(),
            dimmed: m.dimmed(),
            snippet: strings.add(m.snippet.as_deref().unwrap_or_default()),
            picture_kind: picture_kind.into(),
            picture,
            initials: strings.add(&pe_core::initials(&info.from_name, &info.from_address)),
            protection: info.protection.into(),
            protection_words: strings.add(&pe_core::protection_words(info.protection).unwrap_or_default()),
            snippet_is_state: m.snippet_is_state,
            reactions: strings.add(&pe_core::reactions::badge(&m.reactions)),
        }
    })))
}

/// # Safety
/// `list` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_message_list_count(list: *const PeMessageList) -> usize {
    // SAFETY: as the caller guarantees
    Rows::count(unsafe { list.as_ref() }.map(|list| &list.0))
}

/// Row `index`, NULL past the end
///
/// # Safety
/// `list` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_message_list_get(list: *const PeMessageList, index: usize) -> *const PeMessage {
    // SAFETY: as the caller guarantees
    Rows::get(unsafe { list.as_ref() }.map(|list| &list.0), index)
}

/// # Safety
/// `list` must be NULL or a list that was not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_message_list_free(list: *mut PeMessageList) {
    // SAFETY: as the caller guarantees
    unsafe { take_back(list) }
}

// ---- background work ----

/// Syncs an account in the background: `SyncStarted`, what changed, `SyncFinished`. The user's own Send/Recv (and
/// the sync after a new password or sign-in): it goes at once whatever the account's state. The timer's syncs use
/// `pe_sync_scheduled`.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_sync(core: *const PeCore, account: i64) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.sync(account).is_ok()) }
}

/// Gets a message ready to show, in the background: `MessageReady` follows
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_message_open(core: *const PeCore, folder: i64, uid: u64) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.open_message(folder, uid).is_ok()) }
}

/// Marks a message read or unread: in the store now (`FolderChanged` follows), on the server in
/// the background
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_message_set_seen(core: *const PeCore, folder: i64, uid: u64, seen: bool) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.set_seen(folder, uid, seen).is_ok()) }
}

// ---- folders ----

/// Runs a folder change, handing its refusal (a name that can not be one, a special folder) to `error`
///
/// # Safety
/// `error` must be NULL or a valid pointer.
unsafe fn folder_change(
    core: *const PeCore,
    error: *mut *mut c_char,
    change: impl FnOnce(&Core) -> pe_core::Result<()>,
) -> bool {
    // SAFETY: as the caller guarantees
    let outcome = unsafe { with(core, Err(None), |core| change(core).map_err(Some)) };
    // SAFETY: as the caller guarantees
    unsafe { refused(error, outcome, "the folder could not be changed") }.is_some()
}

/// The value of `outcome`, or None with the reason in `error` when it is not NULL: the core's, or `fallback` when
/// there is none (a NULL handle, an argument that is not UTF-8)
///
/// # Safety
/// `error` must be NULL or a valid pointer.
pub(crate) unsafe fn refused<T>(
    error: *mut *mut c_char,
    outcome: Result<T, Option<pe_core::Error>>,
    fallback: &str,
) -> Option<T> {
    match outcome {
        Ok(value) => Some(value),
        Err(reason) => {
            if !error.is_null() {
                // shown alone, in an alert
                let text = pe_core::sentence(&reason.map_or_else(|| fallback.to_string(), |e| e.to_string()));
                // SAFETY: the caller gave a valid pointer
                unsafe { *error = into_c_string(text) };
            }
            None
        }
    }
}

/// Creates the folder `name` (UTF-8) in `parent`, or at the top of the account when `parent` is 0:
/// `FoldersChanged` follows once the server has it. False with the reason in `error` (NULL or a pointer to a
/// string to free with `pe_string_free`) for a name that can not be one.
///
/// # Safety
/// `core` must be a live handle, `name` a NUL-terminated string, `error` NULL or a valid pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_folder_create(
    core: *const PeCore,
    account: i64,
    parent: i64,
    name: *const c_char,
    error: *mut *mut c_char,
) -> bool {
    // SAFETY: as the caller guarantees
    let name = unsafe { arg(name) }.unwrap_or_default().to_string();
    let parent = (parent != 0).then_some(parent);
    // SAFETY: as the caller guarantees
    unsafe { folder_change(core, error, |core| core.create_folder(account, parent, &name)) }
}

/// Renames a folder to `name` (its subfolders go along): `FoldersChanged` follows. False with the reason for the
/// Inbox, a special folder or a name that can not be one.
///
/// # Safety
/// As `pe_folder_create`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_folder_rename(
    core: *const PeCore,
    folder: i64,
    name: *const c_char,
    error: *mut *mut c_char,
) -> bool {
    // SAFETY: as the caller guarantees
    let name = unsafe { arg(name) }.unwrap_or_default().to_string();
    // SAFETY: as the caller guarantees
    unsafe { folder_change(core, error, |core| core.rename_folder(folder, &name)) }
}

/// Deletes a folder and the messages in it: `FoldersChanged` follows. False with the reason for the Inbox and the
/// special folders.
///
/// # Safety
/// `core` must be a live handle, `error` NULL or a valid pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_folder_delete(core: *const PeCore, folder: i64, error: *mut *mut c_char) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { folder_change(core, error, |core| core.delete_folder(folder)) }
}

/// What to ask before emptying `folder` ("Delete the 12 messages in Deleted Items for good?"), NULL when it can not be
/// emptied or has nothing in it (Empty Folder is off then). Free with `pe_string_free`.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_folder_empty_question(core: *const PeCore, folder: i64) -> *mut c_char {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            core.empty_folder_question(folder)
                .ok()
                .flatten()
                .map_or(null_mut(), into_c_string)
        })
    }
}

/// Empties Deleted Items or Junk E-mail, after the window asked `pe_folder_empty_question`: every message of it
/// deleted for good (`FolderChanged` now, the server in the background). Returns what the status bar says, or NULL
/// with the reason in `error` (NULL or a pointer to a string to free with `pe_string_free`). Free the text with
/// `pe_string_free`.
///
/// # Safety
/// `core` must be a live handle, `error` NULL or a valid pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_folder_empty(core: *const PeCore, folder: i64, error: *mut *mut c_char) -> *mut c_char {
    // SAFETY: as the caller guarantees
    let outcome = unsafe { with(core, Err(None), |core| core.empty_folder(folder).map_err(Some)) };
    // SAFETY: as the caller guarantees
    unsafe { refused(error, outcome, "the folder could not be emptied") }.map_or(null_mut(), into_c_string)
}

// ---- the message view ----

#[repr(C)]
pub struct PeAttachment {
    /// The name the sender gave, for display, without control or direction characters
    pub filename: *const c_char,
    /// The name to save it under: no path, no reserved or unsafe characters
    pub safe_filename: *const c_char,
    pub mime_type: *const c_char,
    pub size: u64,
    /// Its size in words ("240 KB")
    pub size_text: *const c_char,
    /// What kind of file it is, for its icon
    pub kind: PeFileKind,
    /// Whether it may be opened from the message (`pe_attachment_open_start`): never a file that can run code, which
    /// can be saved
    pub can_open: bool,
    /// The strip's tooltip, shown as it is: the full name and size, and why it does not open when it does not
    pub tooltip: *const c_char,
    /// What to say when it is opened while `can_open` is false, naming it (empty when it opens)
    pub refusal: *const c_char,
    /// The strip menu's Show in Message for it (`pe_preview_show`): no item, checked, unchecked or greyed
    pub show_in_message: PeShowInMessage,
    /// The number of the part of a message with signed or encrypted parts it came from (1 for the first, as the
    /// page's labels and the Details window count them); 0 in any other message
    pub part: u32,
    /// How that part was protected: the strip marks a file of an encrypted part with a lock; `NONE` in any other
    /// message, and for a part whose signature could not be confirmed
    pub protection: PeProtection,
    /// What the strip says of that part ("From part 2: Encrypted. Signed by ..."), for the accessible description;
    /// `tooltip` ends with it already. Empty in any other message
    pub part_text: *const c_char,
    /// It holds OpenPGP public keys (a key file by its type or name, `kind` `KEY`, that pe-pgp reads as public keys
    /// only): the strip offers Import Key (`pe_pgp_import_attachment`)
    pub is_key: bool,
}

impl From<pe_core::Protection> for PeProtection {
    fn from(protection: pe_core::Protection) -> Self {
        match protection {
            pe_core::Protection::None => PeProtection::None,
            pe_core::Protection::Signed => PeProtection::Signed,
            pe_core::Protection::Encrypted => PeProtection::Encrypted,
        }
    }
}

/// What the strip menu's Show in Message says of a file
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeShowInMessage {
    /// Not a picture or PDF file: the menu has no such item for it
    None = 0,
    /// Drawn in the message: the item is checked, and choosing it takes the file out of the message
    On = 1,
    /// Not drawn, and it can be: unchecked, and choosing it draws the file in the message
    Off = 2,
    /// A tile that can not be drawn (a HEIC picture, a PDF file with a password, still downloading): unchecked and
    /// greyed
    Unavailable = 3,
}

impl From<pe_core::previews::ShowInMessage> for PeShowInMessage {
    fn from(state: pe_core::previews::ShowInMessage) -> Self {
        use pe_core::previews::ShowInMessage;
        match state {
            ShowInMessage::None => PeShowInMessage::None,
            ShowInMessage::On => PeShowInMessage::On,
            ShowInMessage::Off => PeShowInMessage::Off,
            ShowInMessage::Unavailable => PeShowInMessage::Unavailable,
        }
    }
}

/// What kind of file an attachment is: its icon in the strip
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeFileKind {
    Other = 0,
    Image = 1,
    Pdf = 2,
    Document = 3,
    Spreadsheet = 4,
    Presentation = 5,
    Archive = 6,
    Audio = 7,
    Video = 8,
    Calendar = 9,
    Contact = 10,
    Key = 11,
    Text = 12,
    Mail = 13,
    /// It can run code: never opened from a message
    Program = 14,
}

impl From<pe_core::opening::FileKind> for PeFileKind {
    fn from(kind: pe_core::opening::FileKind) -> Self {
        use pe_core::opening::FileKind;
        match kind {
            FileKind::Image => PeFileKind::Image,
            FileKind::Pdf => PeFileKind::Pdf,
            FileKind::Document => PeFileKind::Document,
            FileKind::Spreadsheet => PeFileKind::Spreadsheet,
            FileKind::Presentation => PeFileKind::Presentation,
            FileKind::Archive => PeFileKind::Archive,
            FileKind::Audio => PeFileKind::Audio,
            FileKind::Video => PeFileKind::Video,
            FileKind::Calendar => PeFileKind::Calendar,
            FileKind::Contact => PeFileKind::Contact,
            FileKind::Key => PeFileKind::Key,
            FileKind::Text => PeFileKind::Text,
            FileKind::Mail => PeFileKind::Mail,
            FileKind::Program => PeFileKind::Program,
            FileKind::Other => PeFileKind::Other,
        }
    }
}

/// What the calendar part of a message asks
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeInvitationKind {
    Request = 0,
    Update = 1,
    Cancel = 2,
    Reply = 3,
}

/// The event of a message's calendar part, as the reading pane shows it
#[repr(C)]
pub struct PeInvitation {
    pub kind: PeInvitationKind,
    pub summary: *const c_char,
    /// Seconds since the Unix epoch, valid when `has_start` / `has_end`; with `floating`, the time as written (shown
    /// as UTC, not converted)
    pub start: i64,
    pub end: i64,
    pub has_start: bool,
    pub has_end: bool,
    /// Dates without times; `end` is the day after the last
    pub all_day: bool,
    pub floating: bool,
    pub location: *const c_char,
    pub organizer: *const c_char,
    pub attendees: usize,
    /// How it repeats, in words; empty for once
    pub repeats: *const c_char,
}

/// How a message lets its reader leave its mailing list
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeUnsubscribe {
    /// It does not say
    None = 0,
    /// `pe_unsubscribe` does it (RFC 8058)
    OneClick = 1,
    /// A message to `unsubscribe_link` (a mailto: link, for `pe_mailto_draft`), written for the user to send
    Mail = 2,
    /// The page `unsubscribe_link` (https), opened in the browser
    Web = 3,
}

/// The header fields and the document of a message
#[repr(C)]
pub struct PeMessageInfo {
    pub subject: *const c_char,
    pub from: *const c_char,
    pub to: *const c_char,
    pub cc: *const c_char,
    /// Seconds since the Unix epoch, valid when `has_date`
    pub date: i64,
    pub has_date: bool,
    /// The sanitized document for the preview, with its CSP
    pub document: *const c_char,
    /// The document to print (for `pe_print_page`): `document` for most messages; for one with signed or encrypted
    /// parts, one document of every part's text with the labels as words, as a printer prints no frames; for one with
    /// previews, the message without them (`pe_print_start` makes the printout with its pictures)
    pub print_document: *const c_char,
    pub attachment_count: usize,
    /// The message has pictures on the internet, blocked until it is shown again with remote images allowed
    pub remote_images: bool,
    pub unsubscribe: PeUnsubscribe,
    /// The mailto: link or page of `unsubscribe` (Mail, Web), empty otherwise
    pub unsubscribe_link: *const c_char,
    /// Where it goes, for the window to say: the host, or the address of the message
    pub unsubscribe_target: *const c_char,
    /// The bar over a message of a mailing list (it names the list by a domain only), empty when it has none; after
    /// `ListsChanged`, `pe_list_bar` gives it as it is then
    pub list_bar: *const c_char,
    /// The bar's button, empty when it has none; it runs Unsubscribe as the menu command does (ask, then do)
    pub list_button: *const c_char,
    /// The event of its calendar part, NULL without one; owned by the view
    pub invitation: *const PeInvitation,
    /// The sender's brand has a BIMI logo the receiving server passed: `pe_logo_start` draws it
    pub has_logo: bool,
    /// Without a logo: the picture of the Address Book's card with the sender's address (a key of the list's,
    /// `pe_picture_start` draws it), when the provider confirmed the sender or gives no verdict, never in Junk E-mail;
    /// 0 for none. The reading pane shows it where it shows a logo
    pub picture: u64,
    /// A notice that a message was not delivered, or not yet: `document` starts with a card that explains it
    pub bounce: bool,
    /// The message the bounce returns is in the account (Sent Items first), at `bounced_folder` and `bounced_uid`:
    /// the card links to it, and a click on that link (`pe_reader_link` says `PE_READER_LINK_BOUNCED_MESSAGE`)
    /// selects it
    pub has_bounced_message: bool,
    pub bounced_folder: i64,
    pub bounced_uid: u64,
    /// The one-time code of the card at the top of `document`, empty without one: what its Copy (`pe_reader_link`
    /// says `PE_READER_LINK_COPY_CODE`) puts on the clipboard
    pub otp_code: *const c_char,
    /// Its pictures on the internet are shown (asked for, or loaded by themselves: Options' setting, a trusted
    /// sender the provider confirmed): no pictures bar then
    pub pictures_loaded: bool,
    /// The sender's address and domain in lower case, empty for a From that is no single address
    pub sender: *const c_char,
    pub sender_domain: *const c_char,
    /// The pictures bar's choices: "Always download pictures from ann@shop.com" and "... from everyone at shop.com"
    /// (`pe_trust_sender`), empty when the provider did not confirm the sender; then `pictures_unconfirmed` says why
    pub pictures_always_sender: *const c_char,
    pub pictures_always_domain: *const c_char,
    pub pictures_unconfirmed: *const c_char,
    /// A message with signed or encrypted parts: the colour of the bar over it (NONE: no bar), its words, whether the
    /// whole message is encrypted (the bar's lock), and the text of its Details window. Each part's label in
    /// `document` links to Details (`pe_reader_link` says `PE_READER_LINK_PART`); the app sizes each part's frame
    /// with `pe_measure_script`.
    pub protection: PeProtectionTone,
    pub protection_text: *const c_char,
    pub protection_encrypted: bool,
    pub protection_details: *const c_char,
    /// The parts of such a message: the page's frames load `part-N` beside the page's own address (served from
    /// memory as the page is; `pe_part_document` says which part an address asks for), whose document
    /// `pe_message_view_part` gives
    pub part_count: usize,
    /// The token of the previews of its attachments after the text, empty for a message with no picture or PDF file:
    /// the document server asks for their pictures with `pe_preview_ask` (their addresses are under `/pv/` of the
    /// page's origin; the parts of a signed or encrypted message each show their own files' previews in their own
    /// document under a token of their own, served the same way whichever frame asks), the strip's Show in Message
    /// names the view by it (`pe_preview_show`), Print starts the printout with it (`pe_print_start`), a preview's
    /// link is checked against it (`pe_preview_link`, a part's link too), and the window ends them with
    /// `pe_previews_end` when it shows another document or closes
    pub preview_token: *const c_char,
    /// The view is a conversation's (`pe_conversation_view_start`): the view is its selected message's (Reply,
    /// Forward, Print, the bars and Find act on it), and the stack's rows and frames are its entries
    /// (`pe_conversation_entry`, `conversation_entry_count` of them). Its messages, the folded middle's too; 0 for a
    /// message shown alone, whose one entry (its key 0, 0) the core makes from this view.
    pub conversation_count: usize,
    pub conversation_entry_count: usize,
    /// The words over the stack: its subject, and "7 messages, 2 unread · Ann, Bob, You" (empty for a message alone)
    pub conversation_subject: *const c_char,
    pub conversation_line: *const c_char,
}

/// One message of a conversation's stack: a row when folded, a frame when open (`pe_conversation_entry`). Its words
/// are the core's; the apps write `date` as their message list does.
#[repr(C)]
#[derive(Debug)]
pub struct PeConversationEntry {
    pub folder: i64,
    pub uid: u64,
    /// What `pe_conversation_click` takes for it
    pub index: usize,
    /// Who sent it: a name, an address, or "You" for the user's own (`own`)
    pub from: *const c_char,
    pub address: *const c_char,
    pub own: bool,
    /// Seconds since the Unix epoch, 0 for unknown
    pub date: i64,
    /// The date and time in full: an open frame's header, a row's tooltip
    pub when: *const c_char,
    /// Its first words, for a folded row
    pub words: *const c_char,
    /// "to Ann, Carol"
    pub to: *const c_char,
    /// A folded row's folder chip: the folder it is in when not the one the conversation was opened from; empty
    pub in_folder: *const c_char,
    /// An open frame's strip over its header: "Found in Sent Items"; empty
    pub found_in: *const c_char,
    /// "Draft", "Downloading…"; empty
    pub note: *const c_char,
    /// A draft: its frame offers Edit
    pub draft: bool,
    pub unread: bool,
    pub open: bool,
    /// Reply, Forward, Print and the bars act on it: its frame has the accent. Its view is the conversation's own.
    pub selected: bool,
    /// A folded row shows a paperclip
    pub attachments: bool,
    /// Its reactions' badge ("👍❤️ 3"), empty for none
    pub reactions: *const c_char,
    /// The sender's picture, drawn by `pe_picture_start` (0 for none: `initials`); `logo` a brand's, drawn square
    pub picture: u64,
    pub logo: bool,
    pub initials: *const c_char,
    /// Read messages of the folded middle right before this entry, one row ("14 more messages", `hidden_text`):
    /// `PE_CONVERSATION_CLICK_SHOW_MIDDLE` lists them. 0 for none.
    pub hidden_before: usize,
    pub hidden_text: *const c_char,
}

/// The colour of the security bar: green, blue, amber, grey; none without one
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeProtectionTone {
    None = 0,
    /// Signed by the sender with a key the user verified
    Verified = 1,
    /// Signed by the sender, or encrypted
    Good = 2,
    /// Something is not right
    Warning = 3,
    /// Not signed, or not confirmed
    Neutral = 4,
}

impl From<pe_html::PartTone> for PeProtectionTone {
    fn from(tone: pe_html::PartTone) -> Self {
        match tone {
            pe_html::PartTone::Verified => PeProtectionTone::Verified,
            pe_html::PartTone::Good => PeProtectionTone::Good,
            pe_html::PartTone::Warning => PeProtectionTone::Warning,
            pe_html::PartTone::Neutral => PeProtectionTone::Neutral,
        }
    }
}

/// A message as the preview shows it; free with `pe_message_view_free`
pub struct PeMessageView {
    info: PeMessageInfo,
    attachments: Vec<PeAttachment>,
    details: Vec<PeDetail>,
    parts: Vec<*const c_char>,
    /// A conversation's open messages still downloading
    waiting: Vec<pe_store::MessageRef>,
    /// A conversation's rows and frames, and the views of its open messages but the selected one
    entries: Vec<PeConversationEntry>,
    entry_views: Vec<Option<Box<PeMessageView>>>,
    _invitation: Option<Box<PeInvitation>>,
    _strings: Strings,
}

/// One line of a message's details (`pe_message_view_detail`): its label ("To") and its value, owned by the view
#[repr(C)]
pub struct PeDetail {
    pub label: *const c_char,
    pub value: *const c_char,
}

/// A view for C++: its strings and attachments owned by the handle
fn view_handle(view: pe_core::MessageView) -> *mut PeMessageView {
    handed(view_of(view))
}

/// [`view_handle`]'s view, the views of a conversation's open messages within it
fn view_of(mut view: pe_core::MessageView) -> PeMessageView {
    let mut strings = Strings::default();
    let stack = pe_core::conversation::take_entries(&mut view);
    let conversation = view.conversation.take();
    let (entries, entry_views): (Vec<PeConversationEntry>, Vec<Option<Box<PeMessageView>>>) = stack
        .into_iter()
        .map(|entry| {
            let row = PeConversationEntry {
                folder: entry.at.folder,
                uid: entry.at.uid,
                index: entry.index,
                from: strings.add(&entry.from),
                address: strings.add(&entry.address),
                own: entry.own,
                date: entry.date,
                when: strings.add(&entry.when),
                words: strings.add(&entry.words),
                to: strings.add(&entry.to),
                in_folder: strings.add(&entry.folder),
                found_in: strings.add(&entry.found_in),
                note: strings.add(&entry.note),
                draft: entry.draft,
                unread: entry.unread,
                open: entry.open,
                selected: entry.selected,
                attachments: entry.attachments,
                reactions: strings.add(&entry.reactions),
                picture: entry.picture,
                logo: entry.logo,
                initials: strings.add(&entry.initials),
                hidden_before: entry.hidden_before,
                hidden_text: strings.add(&entry.hidden_text),
            };
            (row, entry.view.map(|own| Box::new(view_of(*own))))
        })
        .unzip();
    let details: Vec<PeDetail> = view
        .details
        .iter()
        .map(|d| PeDetail {
            label: strings.add(&d.label),
            value: strings.add(&d.value),
        })
        .collect();
    let attachments: Vec<PeAttachment> = view
        .attachments
        .iter()
        .map(|a| PeAttachment {
            filename: strings.add(&a.filename),
            safe_filename: strings.add(&a.safe_filename),
            mime_type: strings.add(&a.mime_type),
            size: a.size,
            size_text: strings.add(&a.size_text),
            kind: a.kind.into(),
            can_open: a.kind.can_open(),
            tooltip: strings.add(&a.tooltip),
            refusal: strings.add(a.refusal.as_deref().unwrap_or_default()),
            show_in_message: a.show_in_message.into(),
            part: a.part.map_or(0, |part| part as u32 + 1),
            protection: a.protection.into(),
            part_text: strings.add(&a.part_text),
            is_key: a.is_key,
        })
        .collect();
    let invitation = view.invitation.as_ref().map(|event| {
        Box::new(PeInvitation {
            kind: match event.method {
                pe_core::calendar::Method::Request => PeInvitationKind::Request,
                pe_core::calendar::Method::Update => PeInvitationKind::Update,
                pe_core::calendar::Method::Cancel => PeInvitationKind::Cancel,
                pe_core::calendar::Method::Reply => PeInvitationKind::Reply,
            },
            summary: strings.add(&event.summary),
            start: event.start.unwrap_or(0),
            end: event.end.unwrap_or(0),
            has_start: event.start.is_some(),
            has_end: event.end.is_some(),
            all_day: event.all_day,
            floating: event.floating,
            location: strings.add(&event.location),
            organizer: strings.add(&event.organizer),
            attendees: event.attendees,
            repeats: strings.add(&event.repeats),
        })
    });
    let (unsubscribe, unsubscribe_link) = match &view.list.how {
        None => (PeUnsubscribe::None, ""),
        Some(Unsubscribe::OneClick { .. }) => (PeUnsubscribe::OneClick, ""),
        Some(Unsubscribe::Mail { link }) => (PeUnsubscribe::Mail, link.as_str()),
        Some(Unsubscribe::Web { url }) => (PeUnsubscribe::Web, url.as_str()),
    };
    let words = view
        .sender
        .as_ref()
        .map(pe_core::pictures::bar_words)
        .unwrap_or_default();
    let info = PeMessageInfo {
        subject: strings.add(&view.subject),
        from: strings.add(&view.from),
        to: strings.add(&view.to),
        cc: strings.add(&view.cc),
        date: view.date.unwrap_or(0),
        has_date: view.date.is_some(),
        document: strings.add(&view.document),
        print_document: strings.add(view.print_document.as_deref().unwrap_or(&view.document)),
        attachment_count: attachments.len(),
        remote_images: view.remote_images,
        unsubscribe,
        unsubscribe_link: strings.add(unsubscribe_link),
        unsubscribe_target: strings.add(&view.list.how.as_ref().map(Unsubscribe::target).unwrap_or_default()),
        list_bar: strings.add(view.list_bar.as_ref().map_or("", |bar| bar.text.as_str())),
        list_button: strings.add(view.list_bar.as_ref().map_or("", |bar| bar.button.as_str())),
        invitation: invitation.as_deref().map_or(null(), |i| i as *const PeInvitation),
        has_logo: view.has_logo,
        picture: view.picture,
        bounce: view.bounce,
        has_bounced_message: view.bounced_message.is_some(),
        bounced_folder: view.bounced_message.map_or(0, |m| m.folder),
        bounced_uid: view.bounced_message.map_or(0, |m| m.uid),
        otp_code: strings.add(view.otp_code.as_deref().unwrap_or_default()),
        pictures_loaded: view.pictures_loaded,
        sender: strings.add(view.sender.as_ref().map_or("", |s| s.address.as_str())),
        sender_domain: strings.add(view.sender.as_ref().map_or("", |s| s.domain.as_str())),
        pictures_always_sender: strings.add(&words.always_sender),
        pictures_always_domain: strings.add(&words.always_domain),
        pictures_unconfirmed: strings.add(&words.unconfirmed),
        protection: view
            .protection
            .as_ref()
            .map_or(PeProtectionTone::None, |p| p.tone.into()),
        protection_text: strings.add(view.protection.as_ref().map_or("", |p| p.text.as_str())),
        protection_encrypted: view.protection.as_ref().is_some_and(|p| p.encrypted),
        protection_details: strings.add(&view.protection.as_ref().map(|p| p.details()).unwrap_or_default()),
        part_count: view.part_documents.len(),
        preview_token: strings.add(view.preview_token.as_deref().unwrap_or_default()),
        conversation_count: conversation.as_ref().map_or(0, |c| c.count),
        conversation_entry_count: entries.len(),
        conversation_subject: strings.add(conversation.as_ref().map_or("", |c| c.subject.as_str())),
        conversation_line: strings.add(conversation.as_ref().map_or("", |c| c.line.as_str())),
    };
    let waiting = conversation.map(|c| c.waiting).unwrap_or_default();
    let parts = view
        .part_documents
        .iter()
        .map(|document| strings.add(document))
        .collect();
    PeMessageView {
        info,
        attachments,
        details,
        parts,
        waiting,
        entries,
        entry_views,
        _invitation: invitation,
        _strings: strings,
    }
}

/// Entry `index` of a conversation's view (`conversation_entry_count` of its info), NULL past the end
///
/// # Safety
/// `view` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_conversation_entry(view: *const PeMessageView, index: usize) -> *const PeConversationEntry {
    // SAFETY: as the caller guarantees
    unsafe { view.as_ref() }
        .and_then(|view| view.entries.get(index))
        .map_or(null(), |entry| entry as *const PeConversationEntry)
}

/// The view entry `index`'s frame shows: the conversation's own view for the selected entry, its own for any other
/// open one; NULL for a folded entry, one still downloading, or past the end. Owned by `view`: never freed by itself,
/// valid while `view` is.
///
/// # Safety
/// `view` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_conversation_entry_view(view: *const PeMessageView, index: usize) -> *const PeMessageView {
    // SAFETY: as the caller guarantees
    let Some(view) = (unsafe { view.as_ref() }) else {
        return null();
    };
    match (view.entries.get(index), view.entry_views.get(index)) {
        (Some(entry), _) if entry.selected => view as *const PeMessageView,
        (_, Some(Some(own))) => &**own as *const PeMessageView,
        _ => null(),
    }
}

/// Whether a new message's notification names its one-time code, when it has one the provider says its domain signed:
/// the app's setting (off unless the user turns it on), set as the app starts and when it changes
#[unsafe(no_mangle)]
pub extern "C" fn pe_set_codes_in_notifications(on: bool) {
    guard(|| pe_core::otp::set_in_notifications(on));
}

/// The UI tests only: a brand logo's BIMI-Location on the loopback address over plain http counts, so a release build
/// shows a logo the test serves itself. The apps call it only with their test switch (--test-hooks, the UI test)
#[unsafe(no_mangle)]
pub extern "C" fn pe_allow_loopback_logos_for_tests(on: bool) {
    guard(|| pe_core::bimi::allow_loopback_logos(on));
}

/// The UI tests only (with the apps' test switch): PDF previews off as after a PDF file ended the app, the notice in
/// the documents built from now on, and `PdfPreviewsOff` sent, without ending the app
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_pdf_previews_crashed_for_tests(core: *const PeCore) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.pdf_previews_crashed_for_tests().is_ok()) }
}

/// What `pe_set_codes_in_notifications` set last, for the UI tests
#[unsafe(no_mangle)]
pub extern "C" fn pe_codes_in_notifications() -> bool {
    guard(pe_core::otp::in_notifications).unwrap_or(false)
}

/// What a link clicked in the reading pane is to the app
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeReaderLink {
    /// A link of the message: the browser opens it, as before
    Other = 0,
    /// "Show the message that bounced" on a bounce's card: select the message at `bounced_folder` and
    /// `bounced_uid` of the view's `PeMessageInfo`
    BouncedMessage = 1,
    /// Copy on the card of a one-time code: put `otp_code` of the view's `PeMessageInfo` on the clipboard
    CopyCode = 2,
    /// Open in Calendar on the card of a calendar event: the event of the view (`pe_invitation_file`) opened in the
    /// calendar app
    OpenCalendar = 3,
    /// The label of a signed or encrypted part: the Details window of the message (`protection_details`)
    Part = 4,
    /// A preview of an attachment after the text: open the attachment `pe_preview_link` names, as a double-click in
    /// the strip does
    Attachment = 5,
    /// Find Key beside the label of a part signed by a key not known here (`inboxclassic:find-key?<fingerprint or
    /// key id>`): `pe_pgp_find_handle` with the link, then on its `KeysFound` `pe_pgp_find_result` and the view built
    /// again
    FindKey = 6,
}

/// Words an instant (seconds since the Unix epoch) for the event cards: its day in full (`time` false) or its time of
/// day, short (`time` true), in the reader's locale and time zone, or as written when `floating` (the seconds are
/// then the written time read as UTC). Writes UTF-8 into `out`, at most `capacity` bytes and no NUL needed, and
/// returns how many it wrote. Called on worker threads, so it must be safe to call from any thread at any time, and it
/// must not throw.
pub type PeFormatInstant = Option<
    unsafe extern "C" fn(
        context: *mut c_void,
        seconds: i64,
        floating: bool,
        time: bool,
        out: *mut c_char,
        capacity: usize,
    ) -> usize,
>;

struct InstantFormat {
    function: unsafe extern "C" fn(*mut c_void, i64, bool, bool, *mut c_char, usize) -> usize,
    context: *mut c_void,
}

// SAFETY: the C side promises a function and context that may be used from any thread
unsafe impl Send for InstantFormat {}
// SAFETY: as above
unsafe impl Sync for InstantFormat {}

impl InstantFormat {
    fn word(&self, seconds: i64, floating: bool, time: bool) -> String {
        let mut out = [0u8; 256];
        // SAFETY: as the caller of pe_set_instant_format promised; the buffer is ours and its size is told
        let written = unsafe {
            (self.function)(
                self.context,
                seconds,
                floating,
                time,
                out.as_mut_ptr().cast(),
                out.len(),
            )
        };
        String::from_utf8_lossy(&out[..written.min(out.len())]).into_owned()
    }
}

/// How the cards of calendar events word their days and times: the app's own words, as its windows show dates. Set
/// once as the app starts, before any message is shown; without it the cards say UTC dates and times as ISO 8601.
///
/// # Safety
/// `format` must be safe to call from any thread with `context` for as long as the process runs.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_set_instant_format(format: PeFormatInstant, context: *mut c_void) {
    let Some(function) = format else { return };
    let format = InstantFormat { function, context };
    guard(move || {
        pe_core::calendar::set_instant_format(move |seconds, floating, part| {
            format.word(seconds, floating, part == pe_core::calendar::InstantPart::Time)
        });
    });
}

/// What `uri`, a link clicked in the reading pane (the URI the web view's navigation names), is: one of the
/// document's own, which the app handles itself, or one to open in the browser. The web views cancel every navigation
/// as before; the app asks this first.
///
/// # Safety
/// `uri` must be NULL or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_reader_link(uri: *const c_char) -> PeReaderLink {
    // SAFETY: as the caller guarantees
    let Some(uri) = (unsafe { arg(uri) }) else {
        return PeReaderLink::Other;
    };
    guard(|| {
        if pe_html::is_bounced_message_link(uri) {
            PeReaderLink::BouncedMessage
        } else if pe_html::is_copy_code_link(uri) {
            PeReaderLink::CopyCode
        } else if pe_html::is_open_calendar_link(uri) {
            PeReaderLink::OpenCalendar
        } else if pe_html::part_link(uri).is_some() {
            PeReaderLink::Part
        } else if pe_html::find_key_link(uri).is_some() {
            PeReaderLink::FindKey
        } else if pe_html::is_preview_link(uri) {
            PeReaderLink::Attachment
        } else {
            PeReaderLink::Other
        }
    })
    .unwrap_or(PeReaderLink::Other)
}

/// The script the app runs in a message's page (page scripts stay off; the app's own runs) once it loaded, after
/// pictures loaded, when "..." unfolded and when the width or text size changed: each part's frame as tall as its
/// document. A static string, not freed.
#[unsafe(no_mangle)]
pub extern "C" fn pe_measure_script() -> *const c_char {
    static SCRIPT: std::sync::OnceLock<std::ffi::CString> = std::sync::OnceLock::new();
    SCRIPT
        .get_or_init(|| std::ffi::CString::new(pe_html::MEASURE_SCRIPT).unwrap_or_default())
        .as_ptr()
}

/// The script the app runs in a message's document in a frame of the reading pane's stack: its parts' frames sized,
/// then the document's height in CSS pixels, a number; the frame's web view is made that tall (times the text size's
/// zoom) and never scrolls by itself, but for a document taller than [`pe_stack_body_max`], which scrolls in a body
/// that tall. Run once it loaded, after its pictures loaded and when the width or the text
/// size changed. A static string, not freed.
#[unsafe(no_mangle)]
pub extern "C" fn pe_height_script() -> *const c_char {
    static SCRIPT: std::sync::OnceLock<std::ffi::CString> = std::sync::OnceLock::new();
    SCRIPT
        .get_or_init(|| std::ffi::CString::new(pe_html::HEIGHT_SCRIPT).unwrap_or_default())
        .as_ptr()
}

/// The tallest a body of the stack is made, in CSS pixels ([`pe_height_script`] says no more): a body measured this
/// tall scrolls by itself, so the app leaves the wheel over it to it
#[unsafe(no_mangle)]
pub extern "C" fn pe_stack_body_max() -> u32 {
    pe_html::STACK_BODY_MAX
}

/// The view of a message whose source is in the store (after `MessageReady`), NULL otherwise. Built on the
/// calling thread; the app's windows use `pe_message_view_start`, which builds it on a worker.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_message_view(
    core: *const PeCore,
    folder: i64,
    uid: u64,
    allow_remote_images: bool,
) -> *mut PeMessageView {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            match core.message_view(folder, uid, allow_remote_images) {
                Ok(Some(view)) => view_handle(view),
                _ => null_mut(),
            }
        })
    }
}

/// Builds the view of a message whose source is in the store (after `MessageReady`) off the window thread, its source
/// read there too: `ViewReady` with this request in `uid` follows. 0 on failure. Each reader (the reading pane, a
/// message window) cancels its own request (`pe_message_view_cancel`) before it asks for another; nothing else drops
/// it, so two readers of one message each get their view.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_message_view_start(
    core: *const PeCore,
    folder: i64,
    uid: u64,
    allow_remote_images: bool,
) -> u64 {
    // SAFETY: as the caller guarantees
    unsafe {
        with_shared(core, 0, |core| {
            core.message_view_start(folder, uid, allow_remote_images).unwrap_or(0)
        })
    }
}

/// Builds the view of the conversation of the message `folder`/`uid` (whose source is in the store, after
/// `MessageReady`) off the window thread, opened at it: the whole conversation in the reading pane, or the message
/// alone when it is in no conversation of several messages, or is signed or encrypted. `ViewReady` with this request
/// follows and `pe_message_view_result` gives the view, as for `pe_message_view_start`; `conversation_count` of its
/// info says which it is. `newest_first`: the Conversation order setting. 0 on failure.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_conversation_view_start(
    core: *const PeCore,
    folder: i64,
    uid: u64,
    allow_remote_images: bool,
    newest_first: bool,
) -> u64 {
    let focus = pe_store::MessageRef { folder, uid };
    // SAFETY: as the caller guarantees
    unsafe {
        with_shared(core, 0, |core| {
            core.conversation_view_start(focus, allow_remote_images, newest_first)
                .unwrap_or(0)
        })
    }
}

/// Whether a conversation's view waits for the message `folder`/`uid`, an open message still downloading: on its
/// `MessageReady` the reader builds the view again
///
/// # Safety
/// `view` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_message_view_waits_for(view: *const PeMessageView, folder: i64, uid: u64) -> bool {
    // SAFETY: as the caller guarantees
    let Some(view) = (unsafe { view.as_ref() }) else {
        return false;
    };
    guard(|| view.waiting.contains(&pe_store::MessageRef { folder, uid })).unwrap_or(false)
}

/// The message an operation on a conversation gives, into `out_folder` and `out_uid`; false for none
///
/// # Safety
/// `out_folder` and `out_uid` must be valid pointers or NULL.
unsafe fn give_message(found: Option<pe_store::MessageRef>, out_folder: *mut i64, out_uid: *mut u64) -> bool {
    let Some(found) = found else {
        return false;
    };
    // SAFETY: as the caller guarantees
    unsafe {
        if let (Some(f), Some(u)) = (out_folder.as_mut(), out_uid.as_mut()) {
            *f = found.folder;
            *u = found.uid;
            return true;
        }
    }
    false
}

/// What a click does in the conversation shown at the reader's message `folder`/`uid`
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeConversationClick {
    /// A message's row or frame clicked (`index` its entry's `index`): a folded one opens; either way it is selected
    Select = 0,
    /// A message's arrow: a folded one opens and is selected, an open one folds (the selection moves to the nearest
    /// open message when it was that one)
    Toggle = 1,
    /// Next Message in Conversation: the next one opened and selected (`index` unused)
    Next = 2,
    /// Previous Message in Conversation
    Previous = 3,
    /// Open All Messages: every one open, the selection stays
    OpenAll = 4,
    /// Fold All Messages: every one folded but the selected one
    FoldAll = 5,
    /// The folded middle's row: every message has its row from now on (the selection stays)
    ShowMiddle = 6,
}

/// A click in the conversation shown at the reader's message `folder`/`uid`. The message the reader shows now in
/// `out_folder` and `out_uid` (its conversation view built again with `pe_conversation_view_start`, its frames kept
/// where they are the same messages); false when there is none (no such message, Next past the last one, not a
/// conversation shown).
///
/// # Safety
/// `core` must be a live handle, `out_folder` and `out_uid` valid pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_conversation_click(
    core: *const PeCore,
    folder: i64,
    uid: u64,
    click: PeConversationClick,
    index: usize,
    out_folder: *mut i64,
    out_uid: *mut u64,
) -> bool {
    let focus = pe_store::MessageRef { folder, uid };
    // SAFETY: as the caller guarantees
    let found = unsafe {
        with(core, None, |core| match click {
            PeConversationClick::Select => core.conversation_select(focus, index),
            PeConversationClick::Toggle => core.conversation_toggle(focus, index),
            PeConversationClick::Next => core.conversation_step(focus, 1),
            PeConversationClick::Previous => core.conversation_step(focus, -1),
            PeConversationClick::OpenAll => core.conversation_open_all(focus, true),
            PeConversationClick::FoldAll => core.conversation_open_all(focus, false),
            PeConversationClick::ShowMiddle => {
                core.conversation_show_middle(focus);
                Some(focus)
            }
        })
    };
    // SAFETY: as the caller guarantees
    unsafe { give_message(found, out_folder, out_uid) }
}

/// The reader shows the conversation view of `folder`/`uid` (a moment after it came, as a message alone is marked
/// read then): the unread messages it showed open are marked read. False on failure.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_conversation_shown(core: *const PeCore, folder: i64, uid: u64) -> bool {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, false, |core| {
            core.conversation_shown(pe_store::MessageRef { folder, uid }).is_ok()
        })
    }
}

/// File > Print Conversation: one document of each message of the conversation of `folder`/`uid` (its header lines
/// and text, in the order of `newest_first`), made off the window thread as Print's printout with pictures is:
/// `PrintReady` follows with the request this returns, and `pe_print_result` gives the document for `pe_print_page`.
/// 0 when the message is in no conversation: Print prints it alone.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_conversation_print_start(
    core: *const PeCore,
    folder: i64,
    uid: u64,
    newest_first: bool,
) -> u64 {
    // SAFETY: as the caller guarantees
    unsafe {
        with_shared(core, 0, |core| {
            core.conversation_print_start(pe_store::MessageRef { folder, uid }, newest_first)
                .unwrap_or(0)
        })
    }
}

/// The view a request built, after its `ViewReady`, once; NULL when the message was not in the store. Free with
/// `pe_message_view_free`.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_message_view_result(core: *const PeCore, request: u64) -> *mut PeMessageView {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            core.message_view_result(request).map_or(null_mut(), view_handle)
        })
    }
}

/// Drops a view request no longer waited for (its reader shows another message or closed)
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_message_view_cancel(core: *const PeCore, request: u64) {
    // SAFETY: as the caller guarantees
    unsafe { with(core, (), |core| core.message_view_cancel(request)) }
}

/// # Safety
/// `view` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_message_view_info(view: *const PeMessageView) -> *const PeMessageInfo {
    // SAFETY: as the caller guarantees
    unsafe { view.as_ref() }.map_or(null(), |view| &view.info)
}

/// Attachment `index`, NULL past the end
///
/// # Safety
/// `view` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_message_view_attachment(view: *const PeMessageView, index: usize) -> *const PeAttachment {
    // SAFETY: as the caller guarantees
    unsafe { view.as_ref() }
        .and_then(|view| view.attachments.get(index))
        .map_or(null(), |row| row)
}

/// Line `index` of the message's details, as its header shows them clicked open (From, To, Cc, Reply-To, Date, how
/// it came in, who signed it, its OpenPGP state, each only when there is something to say), owned by the view; NULL
/// past the end
///
/// # Safety
/// `view` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_message_view_detail(view: *const PeMessageView, index: usize) -> *const PeDetail {
    // SAFETY: as the caller guarantees
    unsafe { view.as_ref() }
        .and_then(|view| view.details.get(index))
        .map_or(null(), |row| row)
}

/// The document of part `index` of a signed or encrypted message, owned by the view; NULL past the end. Empty for a
/// part with nothing to show (its frame is not in the page).
///
/// # Safety
/// `view` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_message_view_part(view: *const PeMessageView, index: usize) -> *const c_char {
    // SAFETY: as the caller guarantees
    unsafe { view.as_ref() }
        .and_then(|view| view.parts.get(index).copied())
        .unwrap_or(null())
}

/// Which part's document an address the page asks for is (`part-N` as its last segment), -1 for none
///
/// # Safety
/// `address` must be NULL or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_part_document(address: *const c_char) -> i64 {
    // SAFETY: as the caller guarantees
    let address = unsafe { arg(address) }.unwrap_or_default();
    guard(|| pe_html::part_document(address).map_or(-1, |index| index as i64)).unwrap_or(-1)
}

// ---- previews of attachments in the reading pane ----

/// A picture of a preview, to answer a web view with, owned by its `PePreviewAnswer`
#[repr(C)]
pub struct PePreviewPicture {
    /// `image/png` or `image/jpeg` (the core's own encode, never the sender's bytes)
    pub mime_type: *const c_char,
    pub bytes: *const u8,
    pub length: usize,
}

/// The answer to an ask: its picture (`pe_preview_answer_picture`); free with `pe_preview_answer_free`
pub struct PePreviewAnswer {
    picture: PePreviewPicture,
    _mime: CString,
    _bytes: std::sync::Arc<pe_core::previews::Picture>,
}

/// The document server of the reading pane (or a message's window) was asked for `address`, the whole URL or its
/// path: when it is a preview's picture of a view shown, the ask to wait for (keep the request, WebView2's deferral,
/// the `WKURLSchemeTask` or the `WebKitURISchemeRequest`, under it): `PreviewAnswered` with it in `uid` follows on a
/// worker thread, never on this one. 0 for any other address: answer "not found" now. Quick, for the window thread:
/// the message is read and the picture drawn off it.
///
/// # Safety
/// `core` must be a live handle; `address` NULL or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_preview_ask(core: *const PeCore, address: *const c_char) -> u64 {
    // SAFETY: as the caller guarantees
    let Some(address) = (unsafe { arg(address) }) else {
        return 0;
    };
    // SAFETY: as the caller guarantees
    unsafe { with_shared(core, 0, |core| core.preview_ask(address).unwrap_or(0)) }
}

/// The answer to `ask`, once, after its `PreviewAnswered`: the picture, or NULL to answer "not found" (the view's
/// previews ended, or the ask is unknown). A request the web view stopped meanwhile is not answered; free the answer
/// all the same.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_preview_answer(core: *const PeCore, ask: u64) -> *mut PePreviewAnswer {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            core.preview_answer(ask).map_or(null_mut(), |picture| {
                let mime = c_string(picture.mime.as_str().to_string());
                handed(PePreviewAnswer {
                    picture: PePreviewPicture {
                        mime_type: mime.as_ptr(),
                        bytes: picture.bytes.as_ptr(),
                        length: picture.bytes.len(),
                    },
                    _mime: mime,
                    _bytes: picture,
                })
            })
        })
    }
}

/// The picture of an answer, owned by it; NULL for a NULL answer
///
/// # Safety
/// `answer` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_preview_answer_picture(answer: *const PePreviewAnswer) -> *const PePreviewPicture {
    // SAFETY: as the caller guarantees
    unsafe { answer.as_ref() }.map_or(null(), |answer| &answer.picture)
}

/// # Safety
/// `answer` must be NULL or from `pe_preview_answer`, freed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_preview_answer_free(answer: *mut PePreviewAnswer) {
    // SAFETY: as the caller guarantees
    unsafe { take_back(answer) }
}

/// The attachment (its index in the view's list) a preview's link opens, after `pe_reader_link` said
/// `PE_READER_LINK_ATTACHMENT`, also one clicked in a part's frame of a signed or encrypted message; `token` is the
/// `preview_token` of the view the reader shows. -1 when the link is not of that view (another view's, even one still
/// shown, or none), or names a file its document does not show (a part's link names only its part's files). The
/// window opens it as a double-click in the strip does.
///
/// # Safety
/// `core` must be a live handle; `uri` and `token` NULL or NUL-terminated strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_preview_link(core: *const PeCore, uri: *const c_char, token: *const c_char) -> i64 {
    // SAFETY: as the caller guarantees
    let (Some(uri), Some(token)) = (unsafe { arg(uri) }, unsafe { arg(token) }) else {
        return -1;
    };
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, -1, |core| {
            core.preview_link(uri, token).map_or(-1, |index| index as i64)
        })
    }
}

/// The window no longer shows the document of the view with this `preview_token` (it shows another, or closed): its
/// pictures are not drawn or answered anymore, and an ask still waiting is answered with none
///
/// # Safety
/// `core` must be a live handle; `token` NULL or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_previews_end(core: *const PeCore, token: *const c_char) {
    // SAFETY: as the caller guarantees
    let Some(token) = (unsafe { arg(token) }).filter(|token| !token.is_empty()) else {
        return;
    };
    // SAFETY: as the caller guarantees
    unsafe { with(core, (), |core| core.previews_end(token)) }
}

/// The strip menu's Show in Message chosen for attachment `attachment` of the view with this `preview_token` (`show`:
/// draw it in the message, false: take it out), for as long as a window shows the message, never kept. True when that
/// changes the document: the window then builds the view again (`pe_message_view_start`, or `pe_file_view` for a
/// message file) into the frame it is in, which keeps its place in the stack. False for a file
/// whose item is greyed or already so, or a view no longer shown.
///
/// # Safety
/// `core` must be a live handle; `token` NULL or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_preview_show(
    core: *const PeCore,
    token: *const c_char,
    attachment: usize,
    show: bool,
) -> bool {
    // SAFETY: as the caller guarantees
    let Some(token) = (unsafe { arg(token) }) else {
        return false;
    };
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.preview_show(token, attachment, show)) }
}

/// Starts the printout of the view with this `preview_token`, its pictures in it (drawn first if they are not yet,
/// off the window thread): `PrintReady` with the request this returns follows, and `pe_print_result` gives the
/// document for `pe_print_page`. 0 for a view that shows no previews (an empty token, or one no longer shown): print
/// its `print_document` as it is.
///
/// # Safety
/// `core` must be a live handle; `token` NULL or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_print_start(core: *const PeCore, token: *const c_char) -> u64 {
    // SAFETY: as the caller guarantees
    let Some(token) = (unsafe { arg(token) }).filter(|token| !token.is_empty()) else {
        return 0;
    };
    // SAFETY: as the caller guarantees
    unsafe { with_shared(core, 0, |core| core.print_start(token).unwrap_or(0)) }
}

/// The document of the printout `request`, once, after its `PrintReady`: the message with the pictures of its
/// previews as `data:` addresses and a line for each file not printed, for `pe_print_page`. NULL when it was taken or
/// is unknown. Free with `pe_string_free`.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_print_result(core: *const PeCore, request: u64) -> *mut c_char {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            core.print_result(request).map_or(null_mut(), into_c_string)
        })
    }
}

/// Settings' "Show attachments in messages": pictures and PDF files after a message's text
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_show_previews(core: *const PeCore) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, true, |core| core.show_previews()) }
}

/// Turns previews on or off, for the documents built from now on
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_set_show_previews(core: *const PeCore, on: bool) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.set_show_previews(on).is_ok()) }
}

/// Settings' "Show PDF files in messages", under "Show attachments in messages": off when the user turned it off, or
/// when the core did after a PDF file ended the app (`PdfPreviewsOff`)
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_pdf_previews(core: *const PeCore) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, true, |core| core.pdf_previews().unwrap_or(true)) }
}

/// Turns PDF previews on or off; on again, the note that a PDF file ended the app is gone
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_set_pdf_previews(core: *const PeCore, on: bool) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.set_pdf_previews(on).is_ok()) }
}

/// # Safety
/// `view` must be NULL or a view that was not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_message_view_free(view: *mut PeMessageView) {
    // SAFETY: as the caller guarantees
    unsafe { take_back(view) }
}

/// Saves every attachment of a message into the folder `dir` (UTF-8, one the user chose), each under the name the core
/// made safe; a file of that name already there is kept and the new one numbered ("name (2).ext"). True when the
/// message is here, with how many were saved in `saved` and how many there are in `total` (either may be NULL).
///
/// # Safety
/// `core` must be a live handle, `dir` NULL or a NUL-terminated string, `saved` and `total` NULL or valid pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_save_attachments(
    core: *const PeCore,
    folder: i64,
    uid: u64,
    dir: *const c_char,
    saved: *mut usize,
    total: *mut usize,
) -> bool {
    // SAFETY: as the caller guarantees
    let Some(dir) = (unsafe { arg(dir) }) else {
        return false;
    };
    // SAFETY: as the caller guarantees
    let counts = unsafe {
        with(core, None, |core| {
            core.save_attachments(folder, uid, std::path::Path::new(dir))
                .ok()
                .flatten()
        })
    };
    let Some((done, all)) = counts else {
        return false;
    };
    // SAFETY: the caller gave NULL or valid pointers
    unsafe {
        if let Some(saved) = saved.as_mut() {
            *saved = done;
        }
        if let Some(total) = total.as_mut() {
            *total = all;
        }
    }
    true
}

/// What opening an attachment gave back: the path for the app to open, or why not
fn opened(
    found: pe_core::Result<Option<pe_core::opening::Opened>>,
    note: *mut *mut c_char,
    error: *mut *mut c_char,
) -> *mut c_char {
    match found {
        Ok(Some(opened)) => {
            if let (false, Some(text)) = (note.is_null(), opened.note) {
                // SAFETY: the caller gave NULL or a valid pointer
                unsafe { *note = into_c_string(text) };
            }
            into_c_string(opened.path.to_string_lossy().into_owned())
        }
        Ok(None) => null_mut(),
        Err(why) => {
            if !error.is_null() {
                // SAFETY: the caller gave NULL or a valid pointer
                unsafe { *error = into_c_string(why.to_string()) };
            }
            null_mut()
        }
    }
}

/// Writes attachment `index` of a message file a window shows (`pe_file_view`, its path UTF-8) into a private folder
/// for the app to open with the system's program; its path (free with `pe_string_free`). NULL when it is not there, or
/// refused (a file that can run code is never opened from a message: `error` then says why). `note`, when set, is to
/// be shown before opening. `note` and `error` may be NULL; free what they get.
///
/// # Safety
/// `core` must be a live handle, `path` NULL or a NUL-terminated string; `note` and `error` NULL or valid pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_file_attachment_open(
    core: *const PeCore,
    path: *const c_char,
    index: usize,
    note: *mut *mut c_char,
    error: *mut *mut c_char,
) -> *mut c_char {
    // SAFETY: as the caller guarantees
    let Some(path) = (unsafe { arg(path) }).map(str::to_string) else {
        return null_mut();
    };
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            opened(
                core.file_open_attachment(std::path::Path::new(&path), index),
                note,
                error,
            )
        })
    }
}

/// A new private folder of the user's for files the system opens (a calendar invitation), cleaned at start once a
/// day old; NULL on failure. Free with `pe_string_free`.
///
/// # Safety
/// `core` must be a live handle, `name` a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_private_folder(core: *const PeCore, name: *const c_char) -> *mut c_char {
    // SAFETY: as the caller guarantees
    let name = unsafe { arg(name) }.unwrap_or("files").to_string();
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            core.private_folder(&name)
                .map_or(null_mut(), |dir| into_c_string(dir.to_string_lossy().into_owned()))
        })
    }
}

/// An attachment's content handed to C, its length in `len` and its name in `filename`; NULL for none
///
/// # Safety
/// `len` and `filename` must be valid pointers.
unsafe fn attachment_out(found: Option<(String, Vec<u8>)>, len: *mut usize, filename: *mut *mut c_char) -> *mut u8 {
    let Some((name, data)) = found else {
        return null_mut();
    };
    let data = data.into_boxed_slice();
    // SAFETY: the caller gave valid pointers
    unsafe {
        *len = data.len();
        *filename = into_c_string(name);
    }
    Box::into_raw(data).cast()
}

/// Reads attachment `index` of a message off the window thread (parsed, and decrypted when the message is
/// encrypted, there): `ReadDone` with the request this returns in `uid` follows, then `pe_attachment_data_result`.
/// 0 on failure.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_attachment_data_start(core: *const PeCore, folder: i64, uid: u64, index: usize) -> u64 {
    // SAFETY: as the caller guarantees
    unsafe { with_shared(core, 0, |core| core.attachment_start(folder, uid, index).unwrap_or(0)) }
}

/// What `pe_attachment_data_start` read, once: the bytes (free with
/// `pe_bytes_free`), their length in `len` and the name to save them under in `filename` (free with
/// `pe_string_free`); NULL when the message or the attachment is not here, or for another request.
///
/// # Safety
/// `core` must be a live handle; `len` and `filename` must be valid pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_attachment_data_result(
    core: *const PeCore,
    request: u64,
    len: *mut usize,
    filename: *mut *mut c_char,
) -> *mut u8 {
    if len.is_null() || filename.is_null() {
        return null_mut();
    }
    // SAFETY: as the caller guarantees
    let found = unsafe { with(core, None, |core| core.attachment_result(request)) };
    // SAFETY: the caller gave valid pointers
    unsafe { attachment_out(found.map(|(name, _, data)| (name, data)), len, filename) }
}

/// Writes attachment `index` of a message into a private folder for the app to open with the system's program, off
/// the window thread: `ReadDone` with the request this returns in `uid` follows, then `pe_attachment_open_result`. 0
/// on failure.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_attachment_open_start(core: *const PeCore, folder: i64, uid: u64, index: usize) -> u64 {
    // SAFETY: as the caller guarantees
    unsafe {
        with_shared(core, 0, |core| {
            core.open_attachment_start(folder, uid, index).unwrap_or(0)
        })
    }
}

/// What `pe_attachment_open_start` wrote, once: the path to open (free with `pe_string_free`), or NULL when the
/// attachment is not here or refused (a file that can run code is never opened from a message: `error` then says
/// why). `note`, when set, is to be shown before opening (once: an encrypted message's file is stored decrypted while
/// it is open). `note` and `error` may be NULL; free what they get.
///
/// # Safety
/// `core` must be a live handle; `note` and `error` NULL or valid pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_attachment_open_result(
    core: *const PeCore,
    request: u64,
    note: *mut *mut c_char,
    error: *mut *mut c_char,
) -> *mut c_char {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            opened(core.open_attachment_result(request), note, error)
        })
    }
}

/// Drops a read started off the window thread that nobody waits for any more (`pe_message_draft_start`,
/// `pe_draft_open_start`, `pe_attachment_data_start`, `pe_attachment_open_start`)
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_read_cancel(core: *const PeCore, request: u64) {
    // SAFETY: as the caller guarantees
    unsafe { with(core, (), |core| core.read_cancel(request)) }
}

/// The content of attachment `index` of a message file a window shows (`pe_file_view`, its path UTF-8), NULL on
/// failure. `len` gets its length and `filename` the name to save it under (free it with `pe_string_free`). Free the
/// bytes with `pe_bytes_free`.
///
/// # Safety
/// `core` must be a live handle, `path` NULL or a NUL-terminated string; `len` and `filename` must be valid pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_file_attachment_data(
    core: *const PeCore,
    path: *const c_char,
    index: usize,
    len: *mut usize,
    filename: *mut *mut c_char,
) -> *mut u8 {
    if len.is_null() || filename.is_null() {
        return null_mut();
    }
    // SAFETY: as the caller guarantees
    let Some(path) = (unsafe { arg(path) }).map(str::to_string) else {
        return null_mut();
    };
    // SAFETY: as the caller guarantees
    let found = unsafe {
        with(core, None, |core| {
            core.file_attachment(std::path::Path::new(&path), index).ok().flatten()
        })
    };
    let Some((name, data)) = found else {
        return null_mut();
    };
    let data = data.into_boxed_slice();
    // SAFETY: the caller gave valid pointers
    unsafe {
        *len = data.len();
        *filename = into_c_string(name);
    }
    Box::into_raw(data).cast()
}

/// [`pe_save_attachments`] of a message file; false for a file that can not be read
///
/// # Safety
/// `core` must be a live handle, `path` and `dir` NULL or NUL-terminated strings, `saved` and `total` NULL or valid
/// pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_file_save_attachments(
    core: *const PeCore,
    path: *const c_char,
    dir: *const c_char,
    saved: *mut usize,
    total: *mut usize,
) -> bool {
    // SAFETY: as the caller guarantees
    let (Some(path), Some(dir)) = (unsafe { arg(path) }, unsafe { arg(dir) }) else {
        return false;
    };
    // SAFETY: as the caller guarantees
    let counts = unsafe {
        with(core, None, |core| {
            core.file_save_attachments(std::path::Path::new(path), std::path::Path::new(dir))
                .ok()
        })
    };
    let Some((done, all)) = counts else {
        return false;
    };
    // SAFETY: the caller gave NULL or valid pointers
    unsafe {
        if let Some(saved) = saved.as_mut() {
            *saved = done;
        }
        if let Some(total) = total.as_mut() {
            *total = all;
        }
    }
    true
}

/// The header block of a message for File > Properties, as text to show (line breaks `\r\n`, no control characters);
/// NULL when it is not in the store yet. Free with `pe_string_free`.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_message_headers(core: *const PeCore, folder: i64, uid: u64) -> *mut c_char {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| match core.message_headers(folder, uid) {
            Ok(Some(text)) => into_c_string(text),
            _ => null_mut(),
        })
    }
}

/// Whether the last message opened came from the store, with no connection used (downloaded ahead): for the UI tests
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_last_open_from_store(core: *const PeCore) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.last_open_from_store()) }
}

/// Whether `folder`/`uid` shows its text before the rest of it, which is still being downloaded: its attachments,
/// Save As, View Source and Forward wait for it (a `MessageReady` follows once it is here)
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_message_downloading(core: *const PeCore, folder: i64, uid: u64) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.message_downloading(folder, uid)) }
}

/// The source of a message for File > Save As, NULL when it is not in the store yet (after `MessageReady` it is).
/// `len` gets its length and `filename` a name to save it under made from its subject (`.eml`; free it with
/// `pe_string_free`). Free the bytes with `pe_bytes_free`.
///
/// # Safety
/// `core` must be a live handle; `len` and `filename` must be valid pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_message_source(
    core: *const PeCore,
    folder: i64,
    uid: u64,
    len: *mut usize,
    filename: *mut *mut c_char,
) -> *mut u8 {
    if len.is_null() || filename.is_null() {
        return null_mut();
    }
    // SAFETY: as the caller guarantees
    let found = unsafe { with(core, None, |core| core.message_source(folder, uid).ok().flatten()) };
    let Some((name, data)) = found else {
        return null_mut();
    };
    let data = data.into_boxed_slice();
    // SAFETY: the caller gave valid pointers
    unsafe {
        *len = data.len();
        *filename = into_c_string(name);
    }
    Box::into_raw(data).cast()
}

/// Puts the message saved in the file at `path` (UTF-8, an `.eml`) into a folder: `FolderChanged` follows once the
/// server has it. False with the reason in `error` (NULL or a pointer to a string to free with `pe_string_free`)
/// for a file that can not be read, is not a message or is too large.
///
/// # Safety
/// `core` must be a live handle, `path` a NUL-terminated string, `error` NULL or a valid pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_message_import(
    core: *const PeCore,
    folder: i64,
    path: *const c_char,
    error: *mut *mut c_char,
) -> bool {
    // SAFETY: as the caller guarantees
    let path = unsafe { arg(path) }.unwrap_or_default().to_string();
    // SAFETY: as the caller guarantees
    unsafe {
        folder_change(core, error, |core| {
            core.import_message(folder, std::path::Path::new(&path))
        })
    }
}

/// Frees bytes from `pe_attachment_data_result`, `pe_file_attachment_data` and `pe_message_source`
///
/// # Safety
/// `data` must be NULL or bytes from this library of `len` bytes, not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_bytes_free(data: *mut u8, len: usize) {
    if !data.is_null() {
        // SAFETY: a boxed slice of `len` bytes made by this library
        drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(data, len)) });
    }
}

// ---- writing ----

/// A message to send; strings are UTF-8, address lists as the user typed them
#[repr(C)]
pub struct PeOutgoing {
    pub to: *const c_char,
    pub cc: *const c_char,
    pub bcc: *const c_char,
    pub subject: *const c_char,
    /// The plain text, for a message without `html`
    pub text: *const c_char,
    /// What was written in the editor, as HTML, or NULL for a plain text message
    pub html: *const c_char,
    /// The `quote` of the draft, added after `html`, or NULL
    pub quote: *const c_char,
    /// From the draft of a reply, or NULL
    pub in_reply_to: *const c_char,
    /// From the draft of a reply, space separated, or NULL
    pub references: *const c_char,
    /// Paths of files to attach
    pub attachments: *const *const c_char,
    pub attachment_count: usize,
    /// The Message-ID of the draft it was saved as (from `pe_draft_save` or PeDraftInfo), or NULL
    pub message_id: *const c_char,
    /// The account whose Drafts has that copy when From changed to another account since, 0 otherwise: the copy
    /// there goes once the message is saved or queued in the account it goes from now
    pub draft_account: i64,
    /// The quoted message was plain text (PeDraftInfo.quote_text was there): with nothing formatted written, the
    /// message then goes as plain text
    pub quote_plain: bool,
    /// PeDraftInfo.quote_text while `quote` is the draft's own (not edited), NULL otherwise
    pub quote_text: *const c_char,
    /// One of the account's other addresses to send from (a `pe_from_choices` row's), NULL for its own
    pub from: *const c_char,
    /// Sign (the user's own switch; Encrypt signs whatever it says): with the key of the address it goes from
    pub sign: bool,
    /// Encrypt: to every recipient's key and the sender's; a recipient without one stops the send
    pub encrypt: bool,
    /// PeDraftInfo.quote_encrypted, kept for the window's life: it answers or forwards encrypted mail
    pub quote_encrypted: bool,
}

/// # Safety
/// `outgoing` must be NULL or valid, its strings NULL or NUL-terminated, `attachments` pointing to
/// `attachment_count` of them.
pub(crate) unsafe fn outgoing(outgoing: *const PeOutgoing) -> Option<Outgoing> {
    // SAFETY: as the caller guarantees
    let o = unsafe { outgoing.as_ref() }?;
    // NULL is empty, text that is not UTF-8 is refused rather than sent as nothing
    let text = |p: *const c_char| -> Option<String> {
        // SAFETY: as the caller guarantees
        if p.is_null() {
            Some(String::new())
        } else {
            unsafe { arg(p) }.map(str::to_string)
        }
    };
    let attachments = if o.attachments.is_null() || o.attachment_count == 0 {
        Vec::new()
    } else {
        // SAFETY: as the caller guarantees
        let paths = unsafe { std::slice::from_raw_parts(o.attachments, o.attachment_count) };
        // SAFETY: as the caller guarantees
        paths
            .iter()
            .map(|p| unsafe { arg(*p) }.map(std::path::PathBuf::from))
            .collect::<Option<Vec<_>>>()?
    };
    Some(Outgoing {
        to: text(o.to)?,
        cc: text(o.cc)?,
        bcc: text(o.bcc)?,
        subject: text(o.subject)?,
        text: text(o.text)?,
        // NULL is a plain text message, not an empty HTML one
        html: if o.html.is_null() { None } else { Some(text(o.html)?) },
        quote: Some(text(o.quote)?).filter(|q| !q.is_empty()),
        attachments,
        in_reply_to: Some(text(o.in_reply_to)?).filter(|r| !r.is_empty()),
        references: text(o.references)?.split_whitespace().map(str::to_string).collect(),
        message_id: Some(text(o.message_id)?).filter(|id| !id.is_empty()),
        draft_account: (o.draft_account != 0).then_some(o.draft_account),
        quote_plain: o.quote_plain,
        quote_text: Some(text(o.quote_text)?).filter(|t| !t.is_empty()),
        from: Some(text(o.from)?).filter(|f| !f.is_empty()),
        sign: o.sign,
        encrypt: o.encrypt,
        quote_encrypted: o.quote_encrypted,
        // the window's own: what the user saves is never marked as an agent's
        agent: None,
        calendar: None,
    })
}

/// A choice of the From list: an account, or one of its other addresses
#[repr(C)]
pub struct PeFromChoice {
    pub account: i64,
    /// The other address, for PeOutgoing.from; NULL for the account's own
    pub address: *const c_char,
    /// The words shown: `Name <address>`
    pub label: *const c_char,
}

/// The From list of a compose window; free with `pe_from_choices_free`
pub struct PeFromChoices(Rows<PeFromChoice>);

/// What a message can go from: each account in order, with its other addresses after it; NULL on failure
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_from_choices(core: *const PeCore) -> *mut PeFromChoices {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            let Ok(choices) = core.from_choices() else {
                return null_mut();
            };
            handed(PeFromChoices(Rows::new(
                &choices,
                |(account, address, label), strings| PeFromChoice {
                    account: *account,
                    address: address.as_deref().map_or(null(), |a| strings.add(a)),
                    label: strings.add(label),
                },
            )))
        })
    }
}

/// # Safety
/// `list` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_from_choices_count(list: *const PeFromChoices) -> usize {
    // SAFETY: as the caller guarantees
    Rows::count(unsafe { list.as_ref() }.map(|list| &list.0))
}

/// Row `index`, NULL past the end
///
/// # Safety
/// `list` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_from_choices_get(list: *const PeFromChoices, index: usize) -> *const PeFromChoice {
    // SAFETY: as the caller guarantees
    Rows::get(unsafe { list.as_ref() }.map(|list| &list.0), index)
}

/// # Safety
/// `list` must be NULL or a list that was not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_from_choices_free(list: *mut PeFromChoices) {
    // SAFETY: as the caller guarantees
    unsafe { take_back(list) }
}

/// The other addresses an account sends from, as Account Properties shows them: `Name <address>`, comma separated. Free with
/// `pe_string_free`.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_account_addresses(core: *const PeCore, account: i64) -> *mut c_char {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            core.account_addresses_text(account).map_or(null_mut(), into_c_string)
        })
    }
}

/// Sets the other addresses an account sends from, comma separated or a line each (`Name <address>` or the address alone);
/// false with the reason in `error` (free it with `pe_string_free`) for one that is no address
///
/// # Safety
/// `core` must be a live handle, `text` a valid string, `error` NULL or a valid pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_set_account_addresses(
    core: *const PeCore,
    account: i64,
    text: *const c_char,
    error: *mut *mut c_char,
) -> bool {
    // SAFETY: as the caller guarantees
    let Some(text) = (unsafe { arg(text) }) else {
        return false;
    };
    // SAFETY: as the caller guarantees
    let result = unsafe {
        with(core, Err(None), |core| {
            core.set_account_addresses_text(account, text).map_err(Some)
        })
    };
    // SAFETY: as the caller guarantees
    unsafe { refused(error, result, "the addresses could not be saved") }.is_some()
}

/// The names whose verdicts on its mail an account trusts (Account Properties' "Trust verdicts from"): its own, or its
/// provider's, comma separated. Free with `pe_string_free`.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_account_verifiers(core: *const PeCore, account: i64) -> *mut c_char {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            core.account_verifiers_text(account).map_or(null_mut(), into_c_string)
        })
    }
}

/// Sets the names whose verdicts an account trusts, separated by commas or spaces; empty, or the provider's own, goes
/// back to the provider's. Every message's verdict is read again in the background. False with the reason in `error`
/// (free it with `pe_string_free`) when it could not be saved.
///
/// # Safety
/// `core` must be a live handle, `text` a valid string, `error` NULL or a valid pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_set_account_verifiers(
    core: *const PeCore,
    account: i64,
    text: *const c_char,
    error: *mut *mut c_char,
) -> bool {
    // SAFETY: as the caller guarantees
    let Some(text) = (unsafe { arg(text) }) else {
        return false;
    };
    // SAFETY: as the caller guarantees
    let result = unsafe {
        with(core, Err(None), |core| {
            core.set_account_verifiers_text(account, text).map_err(Some)
        })
    };
    // SAFETY: as the caller guarantees
    unsafe { refused(error, result, "the names could not be saved") }.is_some()
}

/// Sends a message from an account: it goes into the Outbox (`OutboxChanged`), and from there to the server now.
/// `MessageSent` when the server took it; `Failed` with the server's answer
/// when it did not, the message waiting in the Outbox. A recipient that is no address or a file that is not there
/// fails right away: false, with the reason in `error` when it is not NULL (free it with `pe_string_free`).
///
/// # Safety
/// `core` must be a live handle, `message` a valid message, `error` NULL or a valid pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_message_send(
    core: *const PeCore,
    account: i64,
    message: *const PeOutgoing,
    error: *mut *mut c_char,
) -> bool {
    // SAFETY: as the caller guarantees
    let result = match unsafe { outgoing(message) } {
        // SAFETY: as the caller guarantees
        Some(message) => unsafe { with(core, Err(None), |core| core.send(account, message).map_err(Some)) },
        None => Err(None),
    };
    // SAFETY: as the caller guarantees
    unsafe { refused(error, result, "the message could not be sent") }.is_some()
}

// ---- the Outbox ----

/// A message waiting in the Outbox
#[repr(C)]
pub struct PeQueued {
    pub id: i64,
    pub account: i64,
    pub subject: *const c_char,
    pub recipients: *const c_char,
    /// Seconds since the Unix epoch
    pub created: i64,
    /// Why the last try did not work, NULL before the first
    pub problem: *const c_char,
    /// It waits until then before it goes (one an AI agent sent, or the user's while Undo Send can take it back),
    /// seconds since the Unix epoch; 0 when it does not
    pub not_before: i64,
    /// The user sent it, and it waits to be taken back (Undo Send); else an AI agent's wait
    pub undoable: bool,
}

/// The Outbox; free with `pe_outbox_free`
pub struct PeOutbox(Rows<PeQueued>);

/// What waits in the Outbox, of every account, oldest first; NULL on failure
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_outbox(core: *const PeCore) -> *mut PeOutbox {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            let Ok(queued) = core.outbox() else {
                return null_mut();
            };
            handed(PeOutbox(Rows::new(&queued, |q, strings| PeQueued {
                id: q.id,
                account: q.account_id,
                subject: strings.add(&q.subject),
                recipients: strings.add(&q.recipients),
                created: q.created,
                problem: q.problem.as_deref().map_or(null(), |p| strings.add(p)),
                not_before: q.not_before.unwrap_or(0),
                undoable: q.undoable,
            })))
        })
    }
}

/// # Safety
/// `list` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_outbox_count(list: *const PeOutbox) -> usize {
    // SAFETY: as the caller guarantees
    Rows::count(unsafe { list.as_ref() }.map(|list| &list.0))
}

/// Row `index`, NULL past the end
///
/// # Safety
/// `list` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_outbox_get(list: *const PeOutbox, index: usize) -> *const PeQueued {
    // SAFETY: as the caller guarantees
    Rows::get(unsafe { list.as_ref() }.map(|list| &list.0), index)
}

/// # Safety
/// `list` must be NULL or a list that was not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_outbox_free(list: *mut PeOutbox) {
    // SAFETY: as the caller guarantees
    unsafe { take_back(list) }
}

/// Takes a message out of the Outbox without sending it: `OutboxChanged`
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_outbox_delete(core: *const PeCore, id: i64) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.outbox_delete(id).is_ok()) }
}

/// Sends what waits in the Outbox now
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_outbox_send(core: *const PeCore) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.outbox_send().is_ok()) }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeDraftKind {
    Reply = 0,
    ReplyAll = 1,
    Forward = 2,
}

/// The fields a compose window starts with
#[repr(C)]
pub struct PeDraftInfo {
    pub to: *const c_char,
    pub cc: *const c_char,
    pub subject: *const c_char,
    /// The quoted message, for `pe_editor_document` and PeOutgoing; empty for a new message
    pub quote: *const c_char,
    /// The quote starts folded behind "..." (a reply) or open (a forward)
    pub quote_folded: bool,
    /// The quote as plain text (the original's own lines) when the message replied to or forwarded was plain text,
    /// NULL otherwise: for PeOutgoing (`quote_plain` and, while the quote is not edited, `quote_text`)
    pub quote_text: *const c_char,
    /// For PeOutgoing, NULL when there is none
    pub in_reply_to: *const c_char,
    /// For PeOutgoing, space separated
    pub references: *const c_char,
    pub bcc: *const c_char,
    /// What was written, for `pe_editor_document`: a saved draft opened again; empty otherwise
    pub body: *const c_char,
    /// The files of a saved draft opened again, written out to the temporary folder, to attach again
    pub attachments: *const *const c_char,
    pub attachment_count: usize,
    /// For PeOutgoing: a saved draft opened again; NULL otherwise
    pub message_id: *const c_char,
    /// The account's other address it goes from (a reply's to the message sent to it, a saved draft's), to choose
    /// in From; NULL for the account's own
    pub from: *const c_char,
    /// Sign and Encrypt start so: on for a reply to or a forward of encrypted mail, as saved for a draft
    pub sign: bool,
    pub encrypt: bool,
    /// It answers or forwards encrypted mail: for PeOutgoing.quote_encrypted, for as long as the window is open
    pub quote_encrypted: bool,
    /// A saved draft an AI agent wrote: the line the window shows over the message, naming the agent and asking the
    /// user to check the recipients and the text; NULL for the user's own
    pub agent_note: *const c_char,
}

/// A draft; free with `pe_draft_free`
pub struct PeDraft {
    info: PeDraftInfo,
    _strings: Strings,
    _attachments: Vec<*const c_char>,
}

/// A draft handed to C
pub(crate) fn draft_handle(draft: &pe_core::Draft) -> *mut PeDraft {
    let mut strings = Strings::default();
    let attachments: Vec<*const c_char> = draft
        .attachments
        .iter()
        .map(|path| strings.add(&path.to_string_lossy()))
        .collect();
    let info = PeDraftInfo {
        to: strings.add(&draft.to),
        cc: strings.add(&draft.cc),
        subject: strings.add(&draft.subject),
        quote: strings.add(&draft.quote),
        quote_folded: draft.quote_folded,
        quote_text: draft.quote_text.as_deref().map_or(null(), |text| strings.add(text)),
        in_reply_to: draft.in_reply_to.as_deref().map_or(null(), |r| strings.add(r)),
        references: strings.add(&draft.references.join(" ")),
        bcc: strings.add(&draft.bcc),
        body: strings.add(&draft.body),
        // the pointers are into the Vec's buffer on the heap, which moving the Vec does not move
        attachments: attachments.as_ptr(),
        attachment_count: attachments.len(),
        message_id: draft.message_id.as_deref().map_or(null(), |id| strings.add(id)),
        from: draft.from.as_deref().map_or(null(), |from| strings.add(from)),
        sign: draft.sign,
        encrypt: draft.encrypt,
        quote_encrypted: draft.quote_encrypted,
        agent_note: pe_core::agents::draft_note(draft).map_or(null(), |note| strings.add(&note)),
    };
    handed(PeDraft {
        info,
        _strings: strings,
        _attachments: attachments,
    })
}

/// A reply, a reply to all or a forward of a message whose source is in the store (after `MessageReady`), made off the
/// window thread (the message parsed, and decrypted when it is encrypted, there): `ReadDone` with the request this
/// returns in `uid` follows, then `pe_draft_result`. 0 on failure.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_message_draft_start(core: *const PeCore, folder: i64, uid: u64, kind: PeDraftKind) -> u64 {
    let kind = match kind {
        PeDraftKind::Reply => DraftKind::Reply,
        PeDraftKind::ReplyAll => DraftKind::ReplyAll,
        PeDraftKind::Forward => DraftKind::Forward,
    };
    // SAFETY: as the caller guarantees
    unsafe { with_shared(core, 0, |core| core.draft_start(folder, uid, kind).unwrap_or(0)) }
}

/// A saved draft of the Drafts folder (its source in the store, after `MessageReady`) to go on writing, read off the
/// window thread: `ReadDone` with the request this returns in `uid` follows, then `pe_draft_result`. 0 on failure.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_draft_open_start(core: *const PeCore, folder: i64, uid: u64) -> u64 {
    // SAFETY: as the caller guarantees
    unsafe { with_shared(core, 0, |core| core.reopen_draft_start(folder, uid).unwrap_or(0)) }
}

/// The draft `pe_message_draft_start` or `pe_draft_open_start` made, once, after its `ReadDone`; NULL when the
/// message was not in the store, or for another request. Free with `pe_draft_free`.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_draft_result(core: *const PeCore, request: u64) -> *mut PeDraft {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            core.draft_result(request)
                .map_or(null_mut(), |draft| draft_handle(&draft))
        })
    }
}

/// The view of a message file (`.eml`) opened from Finder or File Explorer, for a message window of no folder; NULL
/// with the reason in `error` (NULL or a pointer to a string to free with `pe_string_free`) for a file that can not
/// be read, is not a message or is too large. Free with `pe_message_view_free`.
///
/// # Safety
/// `core` must be a live handle, `path` a NUL-terminated string, `error` NULL or a valid pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_file_view(
    core: *const PeCore,
    path: *const c_char,
    allow_remote_images: bool,
    error: *mut *mut c_char,
) -> *mut PeMessageView {
    // SAFETY: as the caller guarantees
    let path = unsafe { arg(path) }.unwrap_or_default().to_string();
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            match core.file_view(std::path::Path::new(&path), allow_remote_images) {
                Ok(view) => view_handle(view),
                Err(failure) => {
                    if !error.is_null() {
                        *error = into_c_string(failure.to_string());
                    }
                    null_mut()
                }
            }
        })
    }
}

/// A reply, a reply to all or a forward of a message file, from `account`; NULL for a file that can not be read or
/// is no message. Free with `pe_draft_free`.
///
/// # Safety
/// `core` must be a live handle, `path` a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_file_draft(
    core: *const PeCore,
    path: *const c_char,
    account: i64,
    kind: PeDraftKind,
) -> *mut PeDraft {
    let kind = match kind {
        PeDraftKind::Reply => DraftKind::Reply,
        PeDraftKind::ReplyAll => DraftKind::ReplyAll,
        PeDraftKind::Forward => DraftKind::Forward,
    };
    // SAFETY: as the caller guarantees
    let path = unsafe { arg(path) }.unwrap_or_default().to_string();
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            match core.file_draft(std::path::Path::new(&path), account, kind) {
                Ok(draft) => draft_handle(&draft),
                Err(_) => null_mut(),
            }
        })
    }
}

/// A new message from a `mailto:` link (RFC 6068): its addresses, subject and body; NULL for what is no such link.
/// Free with `pe_draft_free`.
///
/// # Safety
/// `link` must be NULL or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_mailto_draft(link: *const c_char) -> *mut PeDraft {
    // SAFETY: as the caller guarantees
    let Some(link) = (unsafe { arg(link) }).map(str::to_string) else {
        return null_mut();
    };
    guard(move || pe_core::mailto::draft(&link).map_or(null_mut(), |draft| draft_handle(&draft))).unwrap_or(null_mut())
}

/// The word of a message that says a file is attached when none is ("attached"), for the question before sending;
/// NULL when it has a file or says nothing of one. Free with `pe_string_free`.
///
/// # Safety
/// `message` must be a valid message.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_forgotten_attachment(message: *const PeOutgoing) -> *mut c_char {
    // SAFETY: as the caller guarantees; with files attached there is nothing to ask, so the message is not copied
    if message.is_null() || unsafe { (*message).attachment_count } > 0 {
        return null_mut();
    }
    // SAFETY: as the caller guarantees
    let Some(message) = (unsafe { outgoing(message) }) else {
        return null_mut();
    };
    guard(|| pe_core::attachment_words::forgotten(&message).map_or(null_mut(), |word| into_c_string(word.to_string())))
        .unwrap_or(null_mut())
}

/// Whether Edit > Undo takes back a message sent (`pe_undo_send`) rather than a move (`pe_undo`)
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_undo_is_send(core: *const PeCore) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.undo_is_send()) }
}

/// What the status bar says while the message the user sent last waits, counting down ("Sending “Plans” in 8
/// seconds"), NULL once it went or was taken back: ask once a second after `SendWaiting`, and stop at NULL. Free with
/// `pe_string_free`.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_send_waiting_text(core: *const PeCore) -> *mut c_char {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            core.send_waiting_text().map_or(null_mut(), into_c_string)
        })
    }
}

/// Takes back the message the user sent last while it waits (`SendWaiting`): out of the Outbox, as a draft to open
/// again from its account, in `account`; NULL when it went already. `status` gets what the status bar says either
/// way (free with `pe_string_free`). Free the draft with `pe_draft_free`.
///
/// # Safety
/// `core` must be a live handle, `account` and `status` NULL or valid pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_undo_send(
    core: *const PeCore,
    account: *mut i64,
    status: *mut *mut c_char,
) -> *mut PeDraft {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            let Ok((taken, said)) = core.undo_send() else {
                return null_mut();
            };
            if !status.is_null() {
                // SAFETY: the caller gave a valid pointer
                *status = into_c_string(said);
            }
            match taken {
                Some((from, draft)) => {
                    if !account.is_null() {
                        // SAFETY: the caller gave a valid pointer
                        *account = from;
                    }
                    draft_handle(&draft)
                }
                None => null_mut(),
            }
        })
    }
}

/// Quitting: what the user sent and still waits goes now, not at the next start
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_send_waiting_now(core: *const PeCore) {
    // SAFETY: as the caller guarantees
    unsafe { with(core, (), |core| drop(core.send_waiting_now())) }
}

/// Saves a message being written in the Drafts folder of `account`, in place of the copy saved before (the one with
/// `message->message_id`), in the background: `Failed` when that does not work. True with the draft's Message-ID in
/// `message_id`, to pass in PeOutgoing from then on; false with the reason in `error` (an account without a Drafts
/// folder). Free both with `pe_string_free`; either may be NULL when not wanted.
///
/// # Safety
/// `core` must be a live handle, `message` a valid message, `message_id` and `error` NULL or valid pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_draft_save(
    core: *const PeCore,
    account: i64,
    message: *const PeOutgoing,
    message_id: *mut *mut c_char,
    error: *mut *mut c_char,
) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { draft_save(core, account, message, message_id, error, false) }
}

/// `pe_draft_save` and `pe_draft_autosave`
///
/// # Safety
/// As theirs.
unsafe fn draft_save(
    core: *const PeCore,
    account: i64,
    message: *const PeOutgoing,
    message_id: *mut *mut c_char,
    error: *mut *mut c_char,
    automatic: bool,
) -> bool {
    // SAFETY: as the caller guarantees
    let result = match unsafe { outgoing(message) } {
        // SAFETY: as the caller guarantees
        Some(message) => unsafe {
            with(core, Err(None), |core| {
                if automatic {
                    core.autosave_draft(account, message).map_err(Some)
                } else {
                    core.save_draft(account, message).map_err(Some)
                }
            })
        },
        None => Err(None),
    };
    // SAFETY: as the caller guarantees
    let Some(id) = (unsafe { refused(error, result, "the message could not be saved") }) else {
        return false;
    };
    if !message_id.is_null() {
        // SAFETY: the caller gave a valid pointer
        unsafe { *message_id = into_c_string(id) };
    }
    true
}

/// `pe_draft_save` while the user writes, without being asked (`pe_autosave_wait` says when): the same, but a copy
/// that could not be saved is told only by `DraftSaved` with the reason, never by `Failed`
///
/// # Safety
/// `core` must be a live handle, `message` a valid message, `message_id` and `error` NULL or valid pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_draft_autosave(
    core: *const PeCore,
    account: i64,
    message: *const PeOutgoing,
    message_id: *mut *mut c_char,
    error: *mut *mut c_char,
) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { draft_save(core, account, message, message_id, error, true) }
}

/// How many milliseconds a compose window waits before it saves by itself (`pe_draft_autosave`), just after a
/// change, when the oldest change not saved yet was `unsaved_ms` ago: start the timer again with this at each change
#[unsafe(no_mangle)]
pub extern "C" fn pe_autosave_wait(unsaved_ms: u64) -> u64 {
    pe_core::autosave_wait(unsaved_ms)
}

/// Removes the draft with `message_id` from the Drafts of `account` in the background: the copy only the automatic
/// saving made, of a message closed without saving. Its copy kept for a crash goes too.
///
/// # Safety
/// `core` must be a live handle, `message_id` a valid string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_draft_discard(core: *const PeCore, account: i64, message_id: *const c_char) -> bool {
    // SAFETY: as the caller guarantees
    let Some(message_id) = (unsafe { arg(message_id) }) else {
        return false;
    };
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.discard_draft(account, message_id).is_ok()) }
}

/// The window of the message whose draft has `message_id` closed (sent, saved or not kept): its copy kept for a
/// crash goes
///
/// # Safety
/// `core` must be a live handle, `message_id` a valid string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_compose_closed(core: *const PeCore, message_id: *const c_char) {
    // SAFETY: as the caller guarantees
    let Some(message_id) = (unsafe { arg(message_id) }) else {
        return;
    };
    // SAFETY: as the caller guarantees
    unsafe { with(core, (), |core| drop(core.compose_closed(message_id))) }
}

/// The messages that were being written when Inbox Classic last ended without closing their windows; free with
/// `pe_recovered_free`
pub struct PeRecovered(Vec<(i64, pe_core::Draft)>);

/// The messages a crash left being written, oldest first, to open again; NULL on failure
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_recovered(core: *const PeCore) -> *mut PeRecovered {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| match core.recovered() {
            Ok(drafts) => handed(PeRecovered(drafts)),
            Err(_) => null_mut(),
        })
    }
}

/// # Safety
/// `list` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_recovered_count(list: *const PeRecovered) -> usize {
    // SAFETY: as the caller guarantees
    unsafe { list.as_ref() }.map_or(0, |list| list.0.len())
}

/// Message `index` as a draft to open (free with `pe_draft_free`), its account in `account`; NULL past the end
///
/// # Safety
/// `list` must be NULL or live, `account` NULL or a valid pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_recovered_get(list: *const PeRecovered, index: usize, account: *mut i64) -> *mut PeDraft {
    // SAFETY: as the caller guarantees
    let Some((from, draft)) = unsafe { list.as_ref() }.and_then(|list| list.0.get(index)) else {
        return null_mut();
    };
    if !account.is_null() {
        // SAFETY: the caller gave a valid pointer
        unsafe { *account = *from };
    }
    draft_handle(draft)
}

/// # Safety
/// `list` must be NULL or a list that was not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_recovered_free(list: *mut PeRecovered) {
    // SAFETY: as the caller guarantees
    unsafe { take_back(list) }
}

/// # Safety
/// `draft` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_draft_info(draft: *const PeDraft) -> *const PeDraftInfo {
    // SAFETY: as the caller guarantees
    unsafe { draft.as_ref() }.map_or(null(), |draft| &draft.info)
}

/// # Safety
/// `draft` must be NULL or a draft that was not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_draft_free(draft: *mut PeDraft) {
    // SAFETY: as the caller guarantees
    unsafe { take_back(draft) }
}

// ---- finding the servers of an address ----

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeAutoconfigSource {
    /// The provider's own configuration file
    Provider = 0,
    /// Thunderbird's database of providers
    Ispdb = 1,
    /// Nothing was found: `imap.` and `smtp.` the domain
    Guess = 2,
    /// The provider that receives the domain's mail (its MX), a provider Inbox Classic knows
    Mx = 3,
    /// The domain's SRV records (RFC 6186)
    Srv = 4,
    /// Microsoft Autodiscover (Exchange)
    Autodiscover = 5,
}

/// The servers found for an address
#[repr(C)]
pub struct PeAutoconfigInfo {
    pub imap_host: *const c_char,
    pub imap_port: u16,
    pub imap_security: PeSecurity,
    pub smtp_host: *const c_char,
    pub smtp_port: u16,
    pub smtp_security: PeSecurity,
    pub username: *const c_char,
    /// The provider takes OAuth 2.0
    pub oauth2: bool,
    pub source: PeAutoconfigSource,
    /// The provider wants an app password rather than the account's password: its name, or NULL when not
    pub app_password_provider: *const c_char,
    /// The https page that tells how to make one, NULL with the provider
    pub app_password_instructions: *const c_char,
    /// A note about the provider's sign-in, or NULL
    pub app_password_warning: *const c_char,
}

/// A lookup's result; free with `pe_autoconfig_free`
pub struct PeAutoconfig {
    info: PeAutoconfigInfo,
    _strings: Strings,
}

/// Looks up the servers of `email` (UTF-8) in the background; `AutoconfigDone` with this request in `uid`
/// follows. 0 on failure. `password` (NULL for none) answers a Microsoft Autodiscover server that asks for it,
/// over https and to that server only.
///
/// # Safety
/// `core` must be a live handle, `email` a NUL-terminated string, `password` NULL or one.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_autoconfig_start(
    core: *const PeCore,
    email: *const c_char,
    password: *const c_char,
) -> u64 {
    // SAFETY: as the caller guarantees
    let Some(email) = (unsafe { arg(email) }) else {
        return 0;
    };
    // SAFETY: as the caller guarantees
    let password = unsafe { arg(password) };
    // SAFETY: as the caller guarantees
    unsafe { with(core, 0, |core| core.autoconfig(email, password).unwrap_or(0)) }
}

/// The result of a lookup after its `AutoconfigDone`, once; NULL for an address without a domain
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_autoconfig_result(core: *const PeCore, request: u64) -> *mut PeAutoconfig {
    let security = |s: pe_autoconfig::ServerSecurity| match s {
        pe_autoconfig::ServerSecurity::Tls => PeSecurity::Tls,
        pe_autoconfig::ServerSecurity::StartTls => PeSecurity::StartTls,
    };
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            let Some(found) = core.autoconfig_result(request) else {
                return null_mut();
            };
            let mut strings = Strings::default();
            let hint = found.app_password.as_ref();
            let info = PeAutoconfigInfo {
                imap_host: strings.add(&found.imap.host),
                imap_port: found.imap.port,
                imap_security: security(found.imap.security),
                smtp_host: strings.add(&found.smtp.host),
                smtp_port: found.smtp.port,
                smtp_security: security(found.smtp.security),
                username: strings.add(&found.username),
                oauth2: found.oauth2,
                source: match found.source {
                    pe_autoconfig::Source::Provider => PeAutoconfigSource::Provider,
                    pe_autoconfig::Source::Ispdb => PeAutoconfigSource::Ispdb,
                    pe_autoconfig::Source::Guess => PeAutoconfigSource::Guess,
                    pe_autoconfig::Source::Mx => PeAutoconfigSource::Mx,
                    pe_autoconfig::Source::Srv => PeAutoconfigSource::Srv,
                    pe_autoconfig::Source::Autodiscover => PeAutoconfigSource::Autodiscover,
                },
                app_password_provider: hint.map_or(null(), |h| strings.add(h.provider)),
                app_password_instructions: hint.map_or(null(), |h| strings.add(h.instructions)),
                app_password_warning: hint.and_then(|h| h.warning).map_or(null(), |w| strings.add(w)),
            };
            handed(PeAutoconfig {
                info,
                _strings: strings,
            })
        })
    }
}

/// Stops a lookup the user no longer waits for
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_autoconfig_cancel(core: *const PeCore, request: u64) {
    // SAFETY: as the caller guarantees
    unsafe { with(core, (), |core| core.autoconfig_cancel(request)) }
}

/// # Safety
/// `result` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_autoconfig_info(result: *const PeAutoconfig) -> *const PeAutoconfigInfo {
    // SAFETY: as the caller guarantees
    unsafe { result.as_ref() }.map_or(null(), |result| &result.info)
}

/// # Safety
/// `result` must be NULL or a result that was not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_autoconfig_free(result: *mut PeAutoconfig) {
    // SAFETY: as the caller guarantees
    unsafe { take_back(result) }
}

// ---- signing in through the browser ----

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeOAuthProvider {
    None = 0,
    /// The built-in Google client
    Google = 1,
    /// The built-in Microsoft client
    Microsoft = 2,
    /// A sign-in app the user added, named by its id next to this
    App = 3,
}

/// What `provider` and `app` (for APP) name, None for NONE
fn sign_in_with(provider: PeOAuthProvider, app: i64) -> Option<SignInWith> {
    match provider {
        PeOAuthProvider::Google => Some(SignInWith::Builtin(pe_oauth::ProviderKind::Google)),
        PeOAuthProvider::Microsoft => Some(SignInWith::Builtin(pe_oauth::ProviderKind::Microsoft)),
        PeOAuthProvider::App => Some(SignInWith::App(app)),
        PeOAuthProvider::None => None,
    }
}

/// The provider and app id of the C API for `with`
fn sign_in_pair(with: SignInWith) -> (PeOAuthProvider, i64) {
    match with {
        SignInWith::Builtin(pe_oauth::ProviderKind::Google) => (PeOAuthProvider::Google, 0),
        SignInWith::Builtin(pe_oauth::ProviderKind::Microsoft) => (PeOAuthProvider::Microsoft, 0),
        SignInWith::Builtin(pe_oauth::ProviderKind::Oidc) => (PeOAuthProvider::None, 0),
        SignInWith::App(id) => (PeOAuthProvider::App, id),
    }
}

/// The provider of an IMAP server that this build can sign in to through the browser; None when there is
/// none or this build has no client ID for it
///
/// # Safety
/// `core` must be a live handle, `imap_host` a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_oauth_provider_for(core: *const PeCore, imap_host: *const c_char) -> PeOAuthProvider {
    // SAFETY: as the caller guarantees
    let Some(host) = (unsafe { arg(imap_host) }) else {
        return PeOAuthProvider::None;
    };
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, PeOAuthProvider::None, |core| {
            core.oauth_provider_for(host)
                .map_or(PeOAuthProvider::None, |kind| sign_in_pair(SignInWith::Builtin(kind)).0)
        })
    }
}

/// Starts signing in with `provider` (and for APP, the sign-in app `app`) for `email`. `url` gets the page to open
/// in the browser (free it with `pe_string_free`); `SignInDone` with the returned request in `uid` follows. 0 on
/// failure.
///
/// # Safety
/// `core` must be a live handle, `email` a NUL-terminated string, `url` a valid pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_sign_in_begin(
    core: *const PeCore,
    provider: PeOAuthProvider,
    app: i64,
    email: *const c_char,
    url: *mut *mut c_char,
) -> u64 {
    let Some(with) = sign_in_with(provider, app) else {
        return 0;
    };
    // SAFETY: as the caller guarantees
    let Some(email) = (unsafe { arg(email) }) else {
        return 0;
    };
    if url.is_null() {
        return 0;
    }
    // SAFETY: as the caller guarantees
    let started = unsafe { self::with(core, None, |core| core.sign_in_begin(with, email).ok()) };
    let Some((request, page)) = started else {
        return 0;
    };
    // SAFETY: the caller gave a valid pointer
    unsafe { *url = into_c_string(page) };
    request
}

/// Whether a sign-in after its `SignInDone` got what an account needs; when not, `reason` gets why (free
/// it with `pe_string_free`) when it is not NULL
///
/// # Safety
/// `core` must be a live handle, `reason` NULL or a valid pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_sign_in_result(core: *const PeCore, request: u64, reason: *mut *mut c_char) -> bool {
    // SAFETY: as the caller guarantees
    let result = unsafe {
        with(core, Err("the engine is closed".to_string()), |core| {
            core.sign_in_result(request)
        })
    };
    match result {
        Ok(()) => true,
        Err(why) => {
            if !reason.is_null() {
                // SAFETY: the caller gave a valid pointer
                unsafe { *reason = into_c_string(why) };
            }
            false
        }
    }
}

/// Stops a sign-in the user no longer waits for
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_sign_in_cancel(core: *const PeCore, request: u64) {
    // SAFETY: as the caller guarantees
    unsafe { with(core, (), |core| core.sign_in_cancel(request)) }
}

/// Adds the account the finished sign-in `request` was for, at the provider's servers, named `name` (NULL or empty:
/// as its owner is named at the provider); its id, or 0
///
/// # Safety
/// `core` must be a live handle, `name` NULL or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_account_add_signed_in(core: *const PeCore, request: u64, name: *const c_char) -> i64 {
    // SAFETY: as the caller guarantees
    let name = unsafe { arg(name) }.unwrap_or_default().to_string();
    // SAFETY: as the caller guarantees
    unsafe { with(core, 0, |core| core.add_signed_in_account(request, &name).unwrap_or(0)) }
}

// ---- sign-in apps ----

/// A sign-in app as the Sign-in Apps manager lists it: a built-in client (`provider` GOOGLE or MICROSOFT, `id` 0),
/// or one the user added (`provider` APP)
#[repr(C)]
pub struct PeSignInApp {
    pub provider: PeOAuthProvider,
    pub id: i64,
    pub name: *const c_char,
    /// The issuer, or for a built-in client the host of its sign-in page
    pub issuer: *const c_char,
    /// Offered for new accounts
    pub enabled: bool,
    /// The addresses of the accounts that sign in with it, separated by ", "; empty when none
    pub used_by: *const c_char,
    /// For a built-in client: why it may be off, and what to do instead. Empty for an added app
    pub off_reason: *const c_char,
    /// What an added app was saved with (empty and 0 for a built-in client); never its secret
    pub client_id: *const c_char,
    pub has_secret: bool,
    pub scopes: *const c_char,
    pub imap_host: *const c_char,
    pub imap_port: u16,
    pub imap_security: PeSecurity,
    pub smtp_host: *const c_char,
    pub smtp_port: u16,
    pub smtp_security: PeSecurity,
}

/// The sign-in apps; free with `pe_sign_in_app_list_free`
pub struct PeSignInAppList(Rows<PeSignInApp>);

/// The sign-in apps, the built-in Microsoft and Google clients first; NULL on failure
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_sign_in_apps(core: *const PeCore) -> *mut PeSignInAppList {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            let Ok(entries) = core.sign_in_apps() else {
                return null_mut();
            };
            handed(PeSignInAppList(Rows::new(&entries, |e, strings| {
                let (provider, id) = sign_in_pair(e.with);
                let app = e.app.clone().unwrap_or_default();
                let off_reason = match e.with {
                    SignInWith::Builtin(kind) => pe_core::builtin_off_text(kind),
                    SignInWith::App(_) => String::new(),
                };
                PeSignInApp {
                    provider,
                    id,
                    name: strings.add(&e.name),
                    issuer: strings.add(&e.issuer),
                    enabled: e.enabled,
                    used_by: strings.add(&e.used_by.join(", ")),
                    off_reason: strings.add(&off_reason),
                    client_id: strings.add(&app.client_id),
                    has_secret: app.has_secret,
                    scopes: strings.add(&app.scopes),
                    imap_host: strings.add(&app.imap_host),
                    imap_port: app.imap_port,
                    imap_security: app.imap_security.into(),
                    smtp_host: strings.add(&app.smtp_host),
                    smtp_port: app.smtp_port,
                    smtp_security: app.smtp_security.into(),
                }
            })))
        })
    }
}

/// # Safety
/// `list` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_sign_in_app_list_count(list: *const PeSignInAppList) -> usize {
    // SAFETY: as the caller guarantees
    Rows::count(unsafe { list.as_ref() }.map(|list| &list.0))
}

/// Row `index`, NULL past the end
///
/// # Safety
/// `list` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_sign_in_app_list_get(list: *const PeSignInAppList, index: usize) -> *const PeSignInApp {
    // SAFETY: as the caller guarantees
    Rows::get(unsafe { list.as_ref() }.map(|list| &list.0), index)
}

/// # Safety
/// `list` must be NULL or a list that was not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_sign_in_app_list_free(list: *mut PeSignInAppList) {
    // SAFETY: as the caller guarantees
    unsafe { take_back(list) }
}

/// Turns a sign-in app on or off for new accounts (accounts that use it keep working); false when there is no such
/// app
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_sign_in_app_set_enabled(
    core: *const PeCore,
    provider: PeOAuthProvider,
    app: i64,
    enabled: bool,
) -> bool {
    let Some(with) = sign_in_with(provider, app) else {
        return false;
    };
    // SAFETY: as the caller guarantees
    unsafe { self::with(core, false, |core| core.set_sign_in_enabled(with, enabled).is_ok()) }
}

/// Reads the discovery document of `issuer` in the background: `SignInAppChecked` with the returned request in
/// `uid` follows. 0 with the reason in `error` (NULL or a pointer to a string to free with `pe_string_free`) when the
/// issuer is no address to read it from.
///
/// # Safety
/// `core` must be a live handle, `issuer` a NUL-terminated string, `error` NULL or a valid pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_sign_in_app_check(
    core: *const PeCore,
    issuer: *const c_char,
    error: *mut *mut c_char,
) -> u64 {
    // SAFETY: as the caller guarantees
    let issuer = unsafe { arg(issuer) };
    // SAFETY: as the caller guarantees
    let outcome = unsafe {
        with(core, Err(None), |core| {
            issuer.map_or(Err(None), |issuer| core.sign_in_app_check(issuer).map_err(Some))
        })
    };
    // SAFETY: as the caller guarantees
    unsafe { refused(error, outcome, "the issuer could not be checked") }.unwrap_or(0)
}

/// What the check `request` found, taken: true with what it found in `text`, or false with why the issuer can not be
/// used (free `text` with `pe_string_free`; it stays NULL while the check runs or when there is no such check)
///
/// # Safety
/// `core` must be a live handle, `text` a valid pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_sign_in_app_check_result(
    core: *const PeCore,
    request: u64,
    text: *mut *mut c_char,
) -> bool {
    if text.is_null() {
        return false;
    }
    // SAFETY: as the caller guarantees
    let result = unsafe { with(core, None, |core| core.sign_in_app_check_result(request)) };
    let (ok, said) = match result {
        Some(Ok(found)) => (
            true,
            format!(
                "Sign-in page: {}\r\nToken endpoint: {}",
                found.authorize_url, found.token_url
            ),
        ),
        Some(Err(reason)) => (false, reason),
        None => return false,
    };
    // SAFETY: the caller gave a valid pointer
    unsafe { *text = into_c_string(said) };
    ok
}

/// Stops a check the editor no longer waits for
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_sign_in_app_check_cancel(core: *const PeCore, request: u64) {
    // SAFETY: as the caller guarantees
    unsafe { with(core, (), |core| core.sign_in_app_check_cancel(request)) }
}

/// A sign-in app as the editor saves it (UTF-8)
#[repr(C)]
pub struct PeSignInAppForm {
    pub name: *const c_char,
    pub issuer: *const c_char,
    pub client_id: *const c_char,
    /// Separated by spaces
    pub scopes: *const c_char,
    pub imap_host: *const c_char,
    pub imap_port: u16,
    pub imap_security: PeSecurity,
    pub smtp_host: *const c_char,
    pub smtp_port: u16,
    pub smtp_security: PeSecurity,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeSecretChange {
    Keep = 0,
    Set = 1,
    Remove = 2,
}

/// Saves a sign-in app: a new one when `id` is 0 (turned on), else app `id`, whose accounts move to its servers.
/// Its issuer has to be checked first (`pe_sign_in_app_check`). `secret` is the client secret for SET. The app's id,
/// or 0 with the reason in `error` (NULL or a pointer to a string to free with `pe_string_free`).
///
/// # Safety
/// `core` must be a live handle, `form` a valid form with NUL-terminated strings, `secret` NULL or a NUL-terminated
/// string, `error` NULL or a valid pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_sign_in_app_save(
    core: *const PeCore,
    id: i64,
    form: *const PeSignInAppForm,
    change: PeSecretChange,
    secret: *const c_char,
    error: *mut *mut c_char,
) -> i64 {
    // SAFETY: as the caller guarantees
    let form = unsafe { sign_in_app_form(form) };
    // SAFETY: as the caller guarantees
    let secret = unsafe { arg(secret) };
    let change = match (change, secret) {
        (PeSecretChange::Set, Some(secret)) => Some(pe_core::SecretChange::Set(secret)),
        (PeSecretChange::Set, None) => None,
        (PeSecretChange::Keep, _) => Some(pe_core::SecretChange::Keep),
        (PeSecretChange::Remove, _) => Some(pe_core::SecretChange::Remove),
    };
    // SAFETY: as the caller guarantees
    let outcome = unsafe {
        with(core, Err(None), |core| match (form, change) {
            (Some(form), Some(change)) => core
                .save_sign_in_app((id != 0).then_some(id), &form, change)
                .map_err(Some),
            _ => Err(None),
        })
    };
    // SAFETY: as the caller guarantees
    unsafe { refused(error, outcome, "the sign-in app could not be saved") }.unwrap_or(0)
}

/// # Safety
/// `form` must be NULL or point to a form whose strings are NUL-terminated.
unsafe fn sign_in_app_form(form: *const PeSignInAppForm) -> Option<pe_core::SignInAppForm> {
    // SAFETY: as the caller guarantees
    let f = unsafe { form.as_ref() }?;
    // SAFETY: as the caller guarantees
    let text = |p| unsafe { arg(p) }.map(str::to_string);
    Some(pe_core::SignInAppForm {
        name: text(f.name)?,
        issuer: text(f.issuer)?,
        client_id: text(f.client_id)?,
        scopes: text(f.scopes)?,
        imap_host: text(f.imap_host)?,
        imap_port: f.imap_port,
        imap_security: f.imap_security.into(),
        smtp_host: text(f.smtp_host)?,
        smtp_port: f.smtp_port,
        smtp_security: f.smtp_security.into(),
    })
}

/// Removes a sign-in app and its secret; false with the reason in `error` (NULL or a pointer to a string to free
/// with `pe_string_free`), as while accounts sign in with it
///
/// # Safety
/// `core` must be a live handle, `error` NULL or a valid pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_sign_in_app_remove(core: *const PeCore, id: i64, error: *mut *mut c_char) -> bool {
    // SAFETY: as the caller guarantees
    let outcome = unsafe { with(core, Err(None), |core| core.remove_sign_in_app(id).map_err(Some)) };
    // SAFETY: as the caller guarantees
    unsafe { refused(error, outcome, "the sign-in app could not be removed") }.is_some()
}

/// What the editor fills a sign-in app in with for a provider, everything but the client
#[repr(C)]
pub struct PeSignInPreset {
    /// `Google`, `Microsoft`
    pub name: *const c_char,
    pub issuer: *const c_char,
    pub scopes: *const c_char,
    pub imap_host: *const c_char,
    pub imap_port: u16,
    pub imap_security: PeSecurity,
    pub smtp_host: *const c_char,
    pub smtp_port: u16,
    pub smtp_security: PeSecurity,
}

/// The presets; free with `pe_sign_in_preset_list_free`
pub struct PeSignInPresetList(Rows<PeSignInPreset>);

fn preset_security(security: pe_net::Security) -> PeSecurity {
    match security {
        pe_net::Security::Tls => PeSecurity::Tls,
        pe_net::Security::StartTls => PeSecurity::StartTls,
        pe_net::Security::Plain => PeSecurity::Plain,
    }
}

/// The providers the editor can fill a sign-in app in for
#[unsafe(no_mangle)]
pub extern "C" fn pe_sign_in_presets() -> *mut PeSignInPresetList {
    guard(|| {
        let presets = pe_oauth::Preset::all();
        handed(PeSignInPresetList(Rows::new(&presets, |p, strings| PeSignInPreset {
            name: strings.add(p.name),
            issuer: strings.add(p.issuer),
            scopes: strings.add(&p.scopes.join(" ")),
            imap_host: strings.add(&p.imap.host),
            imap_port: p.imap.port,
            imap_security: preset_security(p.imap.security),
            smtp_host: strings.add(&p.smtp.host),
            smtp_port: p.smtp.port,
            smtp_security: preset_security(p.smtp.security),
        })))
    })
    .unwrap_or(null_mut())
}

/// # Safety
/// `list` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_sign_in_preset_list_count(list: *const PeSignInPresetList) -> usize {
    // SAFETY: as the caller guarantees
    Rows::count(unsafe { list.as_ref() }.map(|list| &list.0))
}

/// Row `index`, NULL past the end
///
/// # Safety
/// `list` must be NULL or live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_sign_in_preset_list_get(
    list: *const PeSignInPresetList,
    index: usize,
) -> *const PeSignInPreset {
    // SAFETY: as the caller guarantees
    Rows::get(unsafe { list.as_ref() }.map(|list| &list.0), index)
}

/// # Safety
/// `list` must be NULL or a list that was not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_sign_in_preset_list_free(list: *mut PeSignInPresetList) {
    // SAFETY: as the caller guarantees
    unsafe { take_back(list) }
}

/// The redirect URI to register a client of `issuer` with (`http://localhost`, `http://127.0.0.1` for Google); free
/// with `pe_string_free`
///
/// # Safety
/// `issuer` must be NULL or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_sign_in_redirect_uri(issuer: *const c_char) -> *mut c_char {
    // SAFETY: as the caller guarantees
    let issuer = unsafe { arg(issuer) }.unwrap_or_default().to_string();
    guard(move || into_c_string(pe_oauth::ProviderKind::of_issuer(issuer.trim()).redirect_uri())).unwrap_or(null_mut())
}

/// How to register a client with the provider of `issuer`, for the editor; free with `pe_string_free`
///
/// # Safety
/// `issuer` must be NULL or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_sign_in_register_hint(issuer: *const c_char) -> *mut c_char {
    // SAFETY: as the caller guarantees
    let issuer = unsafe { arg(issuer) }.unwrap_or_default().to_string();
    guard(move || into_c_string(pe_core::register_hint(issuer.trim()))).unwrap_or(null_mut())
}

// ---- trusted senders ----

/// A sender whose pictures load by themselves
#[repr(C)]
pub struct PeTrustedSender {
    pub id: i64,
    /// The address or the domain
    pub value: *const c_char,
    pub domain: bool,
    /// How Options lists it: the address, or "Everyone at shop.com"
    pub label: *const c_char,
}

/// The list of `pe_trusted_senders`
pub struct PeTrustedSenderList(Rows<PeTrustedSender>);

/// Trusts `value`, an address or (with `domain`) a whole domain: their pictures load by themselves when the
/// provider confirms the message is theirs. False for a value that is no address (or no domain).
///
/// # Safety
/// `core` must be a live handle, `value` NULL or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_trust_sender(core: *const PeCore, value: *const c_char, domain: bool) -> bool {
    // SAFETY: as the caller guarantees
    let value = unsafe { arg(value) }.unwrap_or_default().to_string();
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.trust_sender(&value, domain).is_ok()) }
}

/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_untrust_sender(core: *const PeCore, id: i64) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.untrust_sender(id).is_ok()) }
}

/// The trusted senders, in alphabetical order; NULL on failure. Free with `pe_trusted_sender_list_free`.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_trusted_senders(core: *const PeCore) -> *mut PeTrustedSenderList {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, null_mut(), |core| {
            let Ok(found) = core.trusted_senders() else {
                return null_mut();
            };
            handed(PeTrustedSenderList(Rows::new(&found, |t, strings| PeTrustedSender {
                id: t.id,
                value: strings.add(&t.value),
                domain: t.domain,
                label: strings.add(&pe_core::pictures::trusted_label(t)),
            })))
        })
    }
}

/// # Safety
/// `list` must be NULL or a list that was not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_trusted_sender_list_count(list: *const PeTrustedSenderList) -> usize {
    // SAFETY: as the caller guarantees
    Rows::count(unsafe { list.as_ref() }.map(|list| &list.0))
}

/// The row at `index`, NULL past the end; it lives as long as the list
///
/// # Safety
/// `list` must be NULL or a list that was not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_trusted_sender_list_get(
    list: *const PeTrustedSenderList,
    index: usize,
) -> *const PeTrustedSender {
    // SAFETY: as the caller guarantees
    Rows::get(unsafe { list.as_ref() }.map(|list| &list.0), index)
}

/// # Safety
/// `list` must be NULL or a list that was not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_trusted_sender_list_free(list: *mut PeTrustedSenderList) {
    // SAFETY: as the caller guarantees
    unsafe { take_back(list) }
}

/// What Settings' "Download messages ahead" downloads
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeDownloadAhead {
    /// The last 30 days' messages up to 1 MB, out of the box
    Recent = 0,
    All = 1,
    /// Only when opened
    Never = 2,
}

impl From<pe_core::Ahead> for PeDownloadAhead {
    fn from(ahead: pe_core::Ahead) -> Self {
        match ahead {
            pe_core::Ahead::Recent => PeDownloadAhead::Recent,
            pe_core::Ahead::All => PeDownloadAhead::All,
            pe_core::Ahead::Never => PeDownloadAhead::Never,
        }
    }
}

impl From<PeDownloadAhead> for pe_core::Ahead {
    fn from(ahead: PeDownloadAhead) -> Self {
        match ahead {
            PeDownloadAhead::Recent => pe_core::Ahead::Recent,
            PeDownloadAhead::All => pe_core::Ahead::All,
            PeDownloadAhead::Never => pe_core::Ahead::Never,
        }
    }
}

/// Settings' "Download messages ahead"
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_download_ahead(core: *const PeCore) -> PeDownloadAhead {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, PeDownloadAhead::Recent, |core| {
            core.download_ahead().unwrap_or_default().into()
        })
    }
}

/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_set_download_ahead(core: *const PeCore, ahead: PeDownloadAhead) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.set_download_ahead(ahead.into()).is_ok()) }
}

/// Settings' "Downloaded messages kept for each account", the place of the limit in the choices
/// ([`pe_download_limit_text`])
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_download_limit_index(core: *const PeCore) -> usize {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, 0, |core| {
            pe_core::download_limit_index(core.download_limit_mb().unwrap_or(pe_store::DEFAULT_LIMIT_MB))
        })
    }
}

/// Sets the limit to the choice at `index`
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_set_download_limit_index(core: *const PeCore, index: usize) -> bool {
    let Some(&megabytes) = pe_core::DOWNLOAD_LIMITS_MB.get(index) else {
        return false;
    };
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.set_download_limit_mb(megabytes).is_ok()) }
}

/// How many limits Settings offers
#[unsafe(no_mangle)]
pub extern "C" fn pe_download_limit_count() -> usize {
    pe_core::DOWNLOAD_LIMITS_MB.len()
}

/// The words of the limit at `index` ("500 MB", "2 GB"), NULL past the last; freed with `pe_string_free`
#[unsafe(no_mangle)]
pub extern "C" fn pe_download_limit_text(index: usize) -> *mut c_char {
    guard(|| {
        pe_core::DOWNLOAD_LIMITS_MB.get(index).map_or(null_mut(), |&megabytes| {
            into_c_string(pe_core::download_limit_text(megabytes))
        })
    })
    .unwrap_or(null_mut())
}

/// Options' "Show messages on a dark background when the system is dark"
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_dark_messages(core: *const PeCore) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.dark_messages()) }
}

/// Turns dark messages on or off, for the documents built from now on
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_set_dark_messages(core: *const PeCore, on: bool) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.set_dark_messages(on).is_ok()) }
}

/// The documents follow a dark window as the setting says: the Mac and Windows call it once at start
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_follow_dark_windows(core: *const PeCore) {
    // SAFETY: as the caller guarantees
    unsafe { with(core, (), |core| core.follow_dark_windows()) }
}

/// View > Text Size: the size in use, 0 (Largest) to 4 (Smallest), in the order of its commands
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_text_size(core: *const PeCore) -> usize {
    // SAFETY: as the caller guarantees
    unsafe { with(core, pe_core::TEXT_SIZE_MEDIUM, |core| core.text_size()) }
}

/// Chooses the size at `size` (as `pe_text_size` counts)
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_set_text_size(core: *const PeCore, size: usize) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.set_text_size(size).is_ok()) }
}

/// The zoom of the web views that show and write messages for the size in use: 1.0 for Medium
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_text_zoom(core: *const PeCore) -> f64 {
    // SAFETY: as the caller guarantees
    unsafe { with(core, 1.0, |core| core.text_zoom()) }
}

/// Options' "Wait before sending", the place of the wait in the choices ([`pe_send_delay_text`])
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_send_delay_index(core: *const PeCore) -> usize {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, 0, |core| {
            pe_core::send_delay_index(core.send_delay().unwrap_or(0))
        })
    }
}

/// Sets the wait to the choice at `index`
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_set_send_delay_index(core: *const PeCore, index: usize) -> bool {
    let Some(&seconds) = pe_core::SEND_DELAYS.get(index) else {
        return false;
    };
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.set_send_delay(seconds).is_ok()) }
}

/// How many waits Options offers
#[unsafe(no_mangle)]
pub extern "C" fn pe_send_delay_count() -> usize {
    pe_core::SEND_DELAYS.len()
}

/// The words of the wait at `index` ("Off", "10 seconds"), NULL past the last; freed with `pe_string_free`
#[unsafe(no_mangle)]
pub extern "C" fn pe_send_delay_text(index: usize) -> *mut c_char {
    guard(|| {
        pe_core::SEND_DELAYS
            .get(index)
            .map_or(null_mut(), |&seconds| into_c_string(pe_core::send_delay_text(seconds)))
    })
    .unwrap_or(null_mut())
}

/// Options' "Download pictures in all messages" (never in Junk E-mail)
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_always_load_pictures(core: *const PeCore) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.always_load_pictures().unwrap_or(false)) }
}

/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_set_always_load_pictures(core: *const PeCore, on: bool) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.set_always_load_pictures(on).is_ok()) }
}
