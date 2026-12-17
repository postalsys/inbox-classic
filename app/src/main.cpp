// Inbox Classic: the main window in the Outlook Express layout, folders on the left, the message list on the top
// right and the reading pane below it, with splitters between them. All mail data comes from the Rust core
// (core.h); this file draws the frame and hands the core's events to the panes.
#include <objbase.h>
#include <shellapi.h>
#include <shlobj.h>
#include <windowsx.h>

#include <algorithm>
#include <functional>
#include <set>
#include <utility>

#include "app.h"
#include "icons.h"
#include "webview.h"

#define WIDEN2(text) L##text
#define WIDEN(text) WIDEN2(text)
#define APP_VERSION_W WIDEN(APP_VERSION)

namespace {

const wchar_t* kMainClass = L"InboxClassicMain";
const wchar_t* kTitle = L"Inbox Classic";
// sync every account this often, in milliseconds
constexpr UINT kSyncInterval = 10 * 60 * 1000;
constexpr UINT_PTR TIMER_SYNC = 2;

HWND g_main = nullptr;
HWND g_toolbar = nullptr;
HWND g_status = nullptr;
// the status bar's Undo of the message that waits to be sent, and whether one waits (the countdown runs)
HWND g_undoSend = nullptr;
bool g_sendWaiting = false;
// what the rules sorted since the last sync finished (new mail of IDLE, or of the sync): the status bar says it again
// when the sync is done, rather than "Done"
std::wstring g_rulesSaid;
HACCEL g_accelerators = nullptr;
core::Core g_core;
Mailbox g_mailbox;

// pane sizes in pixels at 96 DPI, kept for the next start (not by the UI test)
int g_treeWidth = 200;
int g_listHeight = 260;
// View > Folder List: the folder tree beside the messages, or none (the toolbar's Folders button turns it on and off);
// kept for the next start
bool g_folderList = true;
// View > Layout: what the user chose (kept, "Layout"), and what the window shows now (pe_layout_for); the list's width
// beside the reading pane in Columns, at 96 DPI, kept as the others
PeLayoutMode g_layoutMode = PE_LAYOUT_MODE_AUTOMATIC;
PeLayout g_layout = PE_LAYOUT_CLASSIC;
int g_listWidth = 360;
constexpr int kGap = 4;
// the splitter being dragged: 0 none, 1 between the tree and the rest, 2 between the list and the reading pane
int g_dragging = 0;
// an account's dialog asked for (wParam the account's id), shown once the event that asked for it is over, so the
// tree and the bar over the list show the state behind it
constexpr UINT WM_ACCOUNT_PROMPT = WM_APP + 63;
// the accounts whose WM_ACCOUNT_PROMPT is posted and not handled yet: two refusals in a row ask for one dialog, which
// shows the state as it is then
std::vector<int64_t> g_promptsPosted;
// the account whose sign-in dialog is open, and those waiting for theirs: one dialog at a time
int64_t g_prompting = 0;
std::vector<int64_t> g_promptQueue;

// ---- the core's events ----

// called on a worker thread: copies the event and posts it to the window thread, never waits
void OnCoreEvent(void* context, const PeEvent* event) noexcept {
    try {
        auto* copy = new UiEvent{event->kind, event->account, event->folder, event->uid, event->failure,
                                 event->message ? core::Widen(event->message) : std::wstring(),
                                 event->detail ? std::string(event->detail) : std::string(), event->count};
        if (!PostMessageW(static_cast<HWND>(context), WM_CORE_EVENT, 0, reinterpret_cast<LPARAM>(copy))) {
            delete copy;
        }
    } catch (...) {
        // out of memory: the event is lost, the next sync shows the state again
    }
}

// whether the status bar holds a sync's words ("Checking", "Done", a failure) rather than the answer to something the
// user did ("Copied the code", "3 contacts saved to ...", "not in this message"): a sync in the background replaces
// only its own words, so the user's answer stays until the user does something else
bool g_statusIsSync = true;

void ShowStatus(const std::wstring& text) {
    SendMessageW(g_status, SB_SETTEXTW, 0, reinterpret_cast<LPARAM>(text.c_str()));
}

// what an idle status bar says: nothing, as Windows 11's own, or the core's words: an account that needs a sign-in
// or can not connect ("Work needs you to sign in"), or the last failure of a connected account's work ("Work: ...")
// until it syncs without one
std::wstring DoneText() {
    core::String text(g_core ? pe_accounts_status_text(g_core.get()) : nullptr);
    return text ? Text(text.get()) : L"";
}

// the status bar's words while an account's folders are downloaded the first time ("Downloading messages for Work:
// 1,240 of 52,310"), empty when none is: in place of "Checking for new messages" and the idle words
std::wstring DownloadText() {
    core::String text(g_core ? pe_download_status_text(g_core.get()) : nullptr);
    return text ? Text(text.get()) : L"";
}

// the answer to something the user did; one that is over (a search found, a download done) leaves the idle words
// (DoneText), which a sync may replace
void SetStatus(const std::wstring& text) {
    ShowStatus(text.empty() ? DoneText() : text);
    g_statusIsSync = text.empty();
}

// a sync's words: shown unless the user's answer is there, or always (`over`: a failure, what the rules did)
void SetSyncStatus(const std::wstring& text, bool over = false) {
    if (over || g_statusIsSync) {
        ShowStatus(text);
        g_statusIsSync = true;
    }
}

// a sync the user asked for: its words replace whatever the status bar said
void SyncAsked() {
    g_statusIsSync = true;
}

std::wstring StatusText(int part = 0) {
    size_t length = LOWORD(SendMessageW(g_status, SB_GETTEXTLENGTHW, part, 0));
    std::wstring text(length + 1, L'\0');
    SendMessageW(g_status, SB_GETTEXTW, part, reinterpret_cast<LPARAM>(text.data()));
    text.resize(length);
    return text;
}

// the selected folder in the title: "Inbox - Inbox Classic"
void ShowFolderName() {
    std::wstring name = g_mailbox.SelectedName();
    g_mailbox.UpdateSearchBar();
    SetWindowTextW(g_main, name.empty() ? kTitle : (name + L" - " + kTitle).c_str());
}

// the toolbar's Junk button, Not Junk for a message in a Junk folder
// where the main toolbar's buttons end with all of them shown, and which are separators (FitToolbar)
struct ToolbarEdge {
    int right;
    bool separator;
};
std::vector<ToolbarEdge> g_toolbarEdges;
// the top and bottom of the buttons, measured with them
int g_buttonsTop = 0;
int g_buttonsBottom = 0;
// how many of the main toolbar's buttons are shown; the rest are in the menu of the chevron after them
int g_toolbarShown = 0;
HWND g_chevron = nullptr;
// while the chevron's menu is open: drawn pressed
bool g_chevronDown = false;
void Layout();
void LayoutStatus();
void ColumnsNote();

void UpdateJunkButton() {
    if (!SetJunkButton(g_toolbar, g_mailbox.InJunk())) {
        return;
    }
    // the Find box and the buttons fitted to the row again
    g_toolbarEdges.clear();
    Layout();
}

// the toolbar's Folders pressed while the folder list is shown
void UpdateFolderListButton() {
    SendMessageW(g_toolbar, TB_CHECKBUTTON, IDM_FOLDER_LIST, MAKELONG(g_folderList ? TRUE : FALSE, 0));
}

// the toolbar's Unread pressed while the list shows unread messages only
void UpdateUnreadOnlyButton() {
    SendMessageW(g_toolbar, TB_CHECKBUTTON, IDM_HIDE_READ, MAKELONG(g_mailbox.UnreadOnly() ? TRUE : FALSE, 0));
}

// whether a command on messages can run with this many selected; -1 for a command that is not on messages
int CommandFitsSelection(unsigned id) {
    size_t selected = g_mailbox.SelectedCount();
    if (id == IDM_ARCHIVE) {
        return g_mailbox.CanArchive() ? 1 : 0;
    }
    if (CommandNeedsOne(id)) {
        return selected == 1 ? 1 : 0;
    }
    if (CommandNeedsSome(id)) {
        return selected > 0 ? 1 : 0;
    }
    return -1;
}

// the toolbar's buttons for messages off with none selected, those for one message while several are
void UpdateSelectionButtons() {
    int count = static_cast<int>(SendMessageW(g_toolbar, TB_BUTTONCOUNT, 0, 0));
    for (int i = 0; i < count; i++) {
        TBBUTTON button = {};
        SendMessageW(g_toolbar, TB_GETBUTTON, i, reinterpret_cast<LPARAM>(&button));
        int fits = CommandFitsSelection(static_cast<unsigned>(button.idCommand));
        if (fits >= 0) {
            SendMessageW(g_toolbar, TB_ENABLEBUTTON, button.idCommand, MAKELONG(fits ? TRUE : FALSE, 0));
        }
    }
}

// an edit control has the keyboard: Ctrl+A and Ctrl+Z are its own there (the Find box)
HWND FocusedEdit() {
    HWND focus = GetFocus();
    wchar_t name[16] = L"";
    if (focus && GetClassNameW(focus, name, 16) && _wcsicmp(name, WC_EDITW) == 0) {
        return focus;
    }
    return nullptr;
}

// the Edit and Message menus as they open: Undo names what it takes back, and with several messages selected what
// works on one message alone is off
// whether `menu` itself has an item `id` (not one of its submenus, which MF_BYCOMMAND would search too)
bool HasOwnItem(HMENU menu, UINT id) {
    for (int i = 0, count = GetMenuItemCount(menu); i < count; i++) {
        if (GetMenuItemID(menu, i) == id) {
            return true;
        }
    }
    return false;
}

void UpdateMenu(HMENU menu) {
    // the Flag submenu as it opens; the menu it is in is updated as any other
    if (HasOwnItem(menu, IDM_FLAG_CLEAR)) {
        g_mailbox.UpdateFlagMenu(menu);
        return;
    }
    // View > Layout and View > Sort By (also the menu of "Sorted by"): the one in use checked
    if (HasOwnItem(menu, IDM_LAYOUT_AUTOMATIC)) {
        CheckMenuRadioItem(menu, IDM_LAYOUT_AUTOMATIC, IDM_LAYOUT_COLUMNS, IDM_LAYOUT_AUTOMATIC + static_cast<UINT>(g_layoutMode),
                           MF_BYCOMMAND);
        return;
    }
    if (HasOwnItem(menu, IDM_TEXT_SIZE_LARGEST)) {
        CheckMenuRadioItem(menu, IDM_TEXT_SIZE_LARGEST, IDM_TEXT_SIZE_SMALLEST,
                           IDM_TEXT_SIZE_LARGEST + static_cast<UINT>(pe_text_size(g_core.get())), MF_BYCOMMAND);
        return;
    }
    if (HasOwnItem(menu, IDM_SORT_DATE)) {
        g_mailbox.UpdateSortMenu(menu);
        return;
    }
    for (int i = 0, count = GetMenuItemCount(menu); i < count; i++) {
        UINT id = GetMenuItemID(menu, i);
        if (id == IDM_UNSUBSCRIBE) {
            EnableMenuItem(menu, id, MF_BYCOMMAND | (g_mailbox.CanUnsubscribe() ? MF_ENABLED : MF_GRAYED));
        } else if (int fits = CommandFitsSelection(id); fits >= 0) {
            EnableMenuItem(menu, id, MF_BYCOMMAND | (fits ? MF_ENABLED : MF_GRAYED));
        } else if (id == IDM_NEXT_IN_CONVERSATION || id == IDM_PREVIOUS_IN_CONVERSATION || id == IDM_OPEN_ALL_MESSAGES ||
                   id == IDM_FOLD_ALL_MESSAGES) {
            EnableMenuItem(menu, id, MF_BYCOMMAND | (g_mailbox.ShowsConversation() ? MF_ENABLED : MF_GRAYED));
        } else if (id == IDM_HIDE_IGNORED) {
            CheckMenuItem(menu, id, MF_BYCOMMAND | (g_mailbox.HideIgnored() ? MF_CHECKED : MF_UNCHECKED));
        } else if (id == IDM_HIDE_READ) {
            CheckMenuItem(menu, id, MF_BYCOMMAND | (g_mailbox.UnreadOnly() ? MF_CHECKED : MF_UNCHECKED));
        } else if (id == IDM_FOLDER_LIST) {
            CheckMenuItem(menu, id, MF_BYCOMMAND | (g_folderList ? MF_CHECKED : MF_UNCHECKED));
        } else if (id == IDM_EMPTY_FOLDER) {
            EnableMenuItem(menu, id, MF_BYCOMMAND | (g_mailbox.CanEmptyFolder() ? MF_ENABLED : MF_GRAYED));
        } else if (id == IDM_MARK_ALL_READ) {
            EnableMenuItem(menu, id, MF_BYCOMMAND | (g_mailbox.CanMarkAllRead() ? MF_ENABLED : MF_GRAYED));
        } else if (id == IDM_NEW_FOLDER) {
            EnableMenuItem(menu, id, MF_BYCOMMAND | (g_mailbox.CanNewFolder() ? MF_ENABLED : MF_GRAYED));
        } else if (id == IDM_SIGN_IN_AGAIN) {
            // off while the account it is for needs no sign-in the user can give
            EnableMenuItem(menu, id, MF_BYCOMMAND | (CanSignInAgain(g_core.get(), g_mailbox.SignInAccount()) ? MF_ENABLED : MF_GRAYED));
        }
    }
    if (HasOwnItem(menu, IDM_WATCH_CONVERSATION)) {
        g_mailbox.UpdateConversationMarks(menu);
    }
    if (GetMenuState(menu, IDM_UNDO, MF_BYCOMMAND) == static_cast<UINT>(-1)) {
        return;
    }
    // in the Find box, its own undo
    bool inEdit = FocusedEdit() != nullptr;
    std::wstring label = inEdit ? std::wstring() : g_mailbox.UndoLabel();
    bool can = inEdit || !label.empty();
    std::wstring text = label.empty() ? MenuItem(PE_TEXT_CMD_UNDO, L"Ctrl+Z") : L"&" + label + L"\t" + Shortcut(L"Ctrl+Z");
    ModifyMenuW(menu, IDM_UNDO, MF_BYCOMMAND | MF_STRING | (can ? MF_ENABLED : MF_GRAYED), IDM_UNDO, text.c_str());
}

void ShowCounts() {
    // a folder clicked whose list is not read yet: the counts stay until it is, rather than blink
    if (!g_mailbox.ListPending()) {
        std::wstring counts = g_mailbox.Counts();
        SendMessageW(g_status, SB_SETTEXTW, 2, reinterpret_cast<LPARAM>(counts.c_str()));
        LayoutStatus();
    }
    // the folder bar says how many a search found
    ShowFolderName();
}

// the selection of the list taken, or another folder: Junk or Not Junk, the buttons for one message, the counts
void OnSelectionTaken() {
    UpdateJunkButton();
    UpdateSelectionButtons();
    ShowCounts();
}

// ---- the tray ----

// File > Exit, the tray's Exit or Windows shutting down: closing ends the app rather than hiding it in the tray
bool g_exiting = false;
// Options chose another language and Restart Now: the app starts again once it has closed
bool g_restart = false;

const wchar_t* kNotifyPreference = L"NewMailNotifications";
// Tools > Notify of New Mail, read once
bool g_notify = GetPreference(kNotifyPreference, 1) != 0;
// Tools > Options: whether a new message's notification names its sign-in code (the core does it, off unless chosen)
const wchar_t* kCodesPreference = L"CodesInNotifications";
const wchar_t* kTrayNotePreference = L"TrayNoteShown";
// Tools > Options > Appearance: a PeAppearance, the system's unless chosen
const wchar_t* kAppearancePreference = L"Appearance";

// the appearance chosen (Options, an import), kept for the next start, every window in its colors at once
void SetAppearance(PeAppearance appearance) {
    SetPreference(kAppearancePreference, static_cast<DWORD>(appearance));
    look::SetAppearance(appearance);
}

// the new mail notifications on or off (Tools, the tray's menu, Options), kept for the next start
void SetNotify(bool on) {
    g_notify = on;
    SetPreference(kNotifyPreference, on ? 1 : 0);
    CheckMenuItem(GetMenu(g_main), IDM_NOTIFY, MF_BYCOMMAND | (on ? MF_CHECKED : MF_UNCHECKED));
}

}  // namespace

// a contact's picture changed: the list's rows read again
void ContactPictureChanged() {
    g_mailbox.ReloadRows();
}

// the window back from the tray (or the taskbar), in front
void ShowMain() {
    if (IsIconic(g_main)) {
        ShowWindow(g_main, SW_RESTORE);
    } else {
        ShowWindow(g_main, SW_SHOW);
    }
    SetForegroundWindow(g_main);
    // started in the tray: shown now for the first time
    g_mailbox.SelectStart();
}

namespace {

// the window's close button: the app keeps checking mail from the tray; the first time it says so
void HideToTray() {
    ShowWindow(g_main, SW_HIDE);
    if (!GetPreference(kTrayNotePreference, 0)) {
        SetPreference(kTrayNotePreference, 1);
        TrayNotify(g_main, core::T(PE_TEXT_UI_STILL_RUNNING), core::T(PE_TEXT_WIN_STILL_RUNNING_DETAIL), 0, 0);
    }
}

// the heading of the last new mail notification and its text, until the UI test asks for them (kTestNotification)
std::wstring g_lastNotification;
std::wstring g_lastNotificationText;

// new mail: a notification, unless the window is in front (the list shows it) or notifications are off
void NotifyNewMail(const UiEvent& event) {
    if (!g_notify) {
        return;
    }
    if (IsWindowVisible(g_main) && !IsIconic(g_main) && GetForegroundWindow() == g_main) {
        return;
    }
    // the core's words: who it is from over its subject, or how many over the newest, a watched conversation's
    // saying so in the title
    std::wstring text = core::Widen(event.detail.c_str());
    g_lastNotification = event.message;
    g_lastNotificationText = text;
    TrayNotify(g_main, event.message, text, event.folder, event.uid);
}

void TrayMenu() {
    HMENU menu = CreatePopupMenu();
    AppendMenuW(menu, MF_STRING, IDM_OPEN, MenuItem(PE_TEXT_CMD_OPEN).c_str());
    SetMenuDefaultItem(menu, IDM_OPEN, FALSE);
    AppendMenuW(menu, MF_STRING, IDM_SYNC, MenuItem(PE_TEXT_TRAY_CHECK).c_str());
    AppendMenuW(menu, MF_STRING | (g_notify ? MF_CHECKED : 0), IDM_NOTIFY, MenuItem(PE_TEXT_CMD_NOTIFY).c_str());
    AppendMenuW(menu, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(menu, MF_STRING, IDM_EXIT, MenuItem(PE_TEXT_CMD_EXIT).c_str());
    POINT at;
    GetCursorPos(&at);
    // in front, or the menu would not close when clicked away from
    SetForegroundWindow(g_main);
    TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_BOTTOMALIGN, at.x, at.y, 0, g_main, nullptr);
    PostMessageW(g_main, WM_NULL, 0, 0);
    DestroyMenu(menu);
}

// the last message sent, as the outgoing pane says it once the Outbox is empty
std::wstring g_lastSent;
// the app closes once the compose windows that were saving on closing are gone
bool g_quitAfterCompose = false;
// the control that had the keyboard when the main window went to the background, to have it again on coming back
HWND g_lastFocus = nullptr;

// "Subject" in quotes, or "(no subject)"
std::wstring Quoted(const std::wstring& subject) {
    return subject.empty() ? core::T(PE_TEXT_UI_NO_SUBJECT) : core::T(PE_TEXT_UI_QUOTED, {{"subject", subject}});
}

// the outgoing pane of the status bar, and its tip: the whole text, as a long subject is cut short
void SetOutgoing(const std::wstring& text) {
    SendMessageW(g_status, SB_SETTEXTW, 1, reinterpret_cast<LPARAM>(text.c_str()));
    SendMessageW(g_status, SB_SETTIPTEXTW, 1, reinterpret_cast<LPARAM>(text.c_str()));
}

// no message waits to be sent any more: the countdown stops, its Undo goes
void EndSendWaiting() {
    g_sendWaiting = false;
    KillTimer(g_main, TIMER_SEND_WAITING);
    ShowWindow(g_undoSend, SW_HIDE);
}

// the countdown of the message that waits to be sent, in the core's words, with its Undo; false once none waits
bool ShowSendWaiting() {
    if (!g_sendWaiting) {
        return false;
    }
    core::String text(pe_send_waiting_text(g_core.get()));
    if (!text) {
        EndSendWaiting();
        return false;
    }
    SetOutgoing(Text(text.get()));
    if (!IsWindowVisible(g_undoSend)) {
        LayoutStatus();
        ShowWindow(g_undoSend, SW_SHOWNA);
    }
    return true;
}

// the outgoing pane of the status bar, which other work does not write over: what is being sent, what waits in the
// Outbox and why, or the last message sent
void ShowOutbox() {
    // a message waiting to be sent says how long, with its Undo
    if (ShowSendWaiting()) {
        return;
    }
    core::Outbox outbox(pe_outbox(g_core.get()));
    size_t waiting = pe_outbox_count(outbox.get());
    std::wstring text = g_lastSent;
    if (waiting > 0) {
        const PeQueued* first = pe_outbox_get(outbox.get(), 0);
        std::wstring subject = first && first->subject ? Text(first->subject) : L"";
        bool failed = first && first->problem && *first->problem;
        if (waiting > 1) {
            text = core::T(PE_TEXT_UI_OUTBOX_WAITING, {{"count", std::to_wstring(waiting)}});
        } else if (failed) {
            text = core::T(PE_TEXT_UI_OUTBOX_WAITS, {{"subject", Quoted(subject)}});
        } else {
            text = core::T(PE_TEXT_UI_OUTBOX_SENDING, {{"subject", Quoted(subject)}});
        }
    }
    SetOutgoing(text);
}

// every account synced: the user's Send/Recv (`pe_sync`), or the timer's (`pe_sync_scheduled`, which leaves an account
// whose sign-in was refused alone for a while)
void SyncAll(bool scheduled = false) {
    core::AccountList accounts(pe_accounts(g_core.get()));
    for (size_t i = 0; i < pe_account_list_count(accounts.get()); i++) {
        int64_t account = pe_account_list_get(accounts.get(), i)->id;
        if (scheduled) {
            pe_sync_scheduled(g_core.get(), account);
        } else {
            pe_sync(g_core.get(), account);
        }
    }
}

// a new message from `account`, or from the account of the selected folder when 0
void NewMessage(int64_t account = 0);

// the menu beside Create Mail (a message from one account) or Send/Recv (all accounts, or one), under the button
void AccountMenu(const NMTOOLBARW* button) {
    bool sync = button->iItem == IDM_SYNC;
    HMENU menu = CreatePopupMenu();
    if (sync) {
        AppendMenuW(menu, MF_STRING, 1, MenuItem(PE_TEXT_CMD_SYNC, L"F5").c_str());
        AppendMenuW(menu, MF_SEPARATOR, 0, nullptr);
    }
    core::AccountList accounts(pe_accounts(g_core.get()));
    size_t count = pe_account_list_count(accounts.get());
    const UINT first = 100;
    for (size_t i = 0; i < count; i++) {
        const PeAccount* account = pe_account_list_get(accounts.get(), i);
        std::wstring label = MenuText(Text(account->label));
        std::wstring item = sync ? label : core::T(PE_TEXT_UI_FROM_ACCOUNT, {{"account", label}});
        AppendMenuW(menu, MF_STRING, first + static_cast<UINT>(i), item.c_str());
    }
    if (count == 0) {
        AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, core::T(PE_TEXT_TRAY_NO_ACCOUNTS).c_str());
    }
    RECT bounds = button->rcButton;
    MapWindowPoints(g_toolbar, nullptr, reinterpret_cast<POINT*>(&bounds), 2);
    UINT chosen = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_LEFTALIGN | TPM_TOPALIGN, bounds.left, bounds.bottom, 0, g_main, nullptr);
    DestroyMenu(menu);
    if (chosen == 1) {
        SyncAsked();
        SyncAll();
    } else if (chosen >= first && chosen < first + count) {
        int64_t account = pe_account_list_get(accounts.get(), chosen - first)->id;
        if (sync) {
            SyncAsked();
            pe_sync(g_core.get(), account);
        } else {
            NewMessage(account);
        }
    }
}

// the password of an account asked for again (`hint` under the field: the provider's word on app passwords), kept and
// the account synced
void EnterPassword(int64_t account, const std::wstring& hint) {
    std::wstring password;
    if (PasswordDialog(g_main, g_mailbox.AccountName(account), hint, password)) {
        std::string utf8 = core::Narrow(password);
        pe_account_set_password(g_core.get(), account, utf8.c_str());
        SecureZeroMemory(utf8.data(), utf8.size());
        SecureZeroMemory(password.data(), password.size() * sizeof(wchar_t));
        pe_sync(g_core.get(), account);
    }
}

// what an account's state asks of the user, as the bar's button, a click on its mark and Sign In Again do it
void RunStatusAction(int64_t account) {
    core::AccountStatus status(g_core.get(), account);
    switch (status->action) {
    case PE_STATUS_ACTION_SIGN_IN_AGAIN:
        SignInAgainInBrowser(g_main, g_core.get(), account, g_mailbox.AccountEmail(account));
        break;
    case PE_STATUS_ACTION_ENTER_PASSWORD:
        EnterPassword(account, Text(status->password_hint));
        break;
    case PE_STATUS_ACTION_COPY_ADMIN_LINK:
        // for the organization's administrator, who approves the app there; the status bar says what to do with it,
        // until the next sync says something
        if (CopyText(g_main, Text(status->admin_link))) {
            SetSyncStatus(core::T(PE_TEXT_ACCOUNT_STATE_ADMIN_LINK_COPIED), true);
        }
        break;
    case PE_STATUS_ACTION_HELP:
        OpenHelpTopic(status->help_topic ? status->help_topic : "");
        break;
    case PE_STATUS_ACTION_SYNC_NOW:
        SyncAsked();
        pe_sync(g_core.get(), account);
        break;
    case PE_STATUS_ACTION_NONE:
        break;
    }
}

// Sign In Again of the menus and Properties: the sign-in the account takes, the password or the browser's
void SignInAgain(int64_t account) {
    core::AccountStatus status(g_core.get(), account);
    if (status->sign_in_action == PE_STATUS_ACTION_ENTER_PASSWORD) {
        EnterPassword(account, Text(status->password_hint));
    } else if (status->sign_in_action == PE_STATUS_ACTION_SIGN_IN_AGAIN) {
        SignInAgainInBrowser(g_main, g_core.get(), account, g_mailbox.AccountEmail(account));
    }
}

// the one dialog of an account's state, when the core asks for it (AccountStateChanged with count 1): the password, a
// question before the browser sign-in, or the bar's words with its button; Cancel leaves the tree's mark, the bar
// over the list and the status bar to say it
void PromptFor(int64_t account) {
    core::AccountStatus status(g_core.get(), account);
    std::wstring bar = Text(status->bar);
    switch (status->prompt) {
    case PE_PROMPT_PASSWORD:
        EnterPassword(account, Text(status->password_hint));
        break;
    case PE_PROMPT_BROWSER_SIGN_IN: {
        std::wstring text = bar + L"\n\n" + core::T(PE_TEXT_UI_SIGN_IN_AGAIN_ASK);
        if (MessageBoxApp(g_main, text.c_str(), kTitle, MB_YESNO | MB_ICONQUESTION) == IDYES) {
            SignInAgainInBrowser(g_main, g_core.get(), account, g_mailbox.AccountEmail(account));
        }
        break;
    }
    case PE_PROMPT_INFORM: {
        // what can not be fixed by signing in here: the bar's words, its button beside OK
        std::wstring button = Text(status->button);
        if (button.empty()) {
            MessageBoxApp(g_main, bar.c_str(), kTitle, MB_OK | MB_ICONWARNING);
        } else if (constexpr int kAct = 100; AskAnswers(g_main, bar, {{button, kAct}, {core::T(PE_TEXT_UI_OK), IDOK}}, IDOK) == kAct) {
            RunStatusAction(account);
        }
        break;
    }
    case PE_PROMPT_NONE:
        break;
    }
}

// the dialogs of the accounts, one at a time: an account whose dialog comes while another's is open waits for it
void Prompt(int64_t account) {
    if (account == g_prompting || std::ranges::find(g_promptQueue, account) != g_promptQueue.end()) {
        return;
    }
    g_promptQueue.push_back(account);
    if (g_prompting) {
        return;
    }
    while (!g_promptQueue.empty()) {
        g_prompting = g_promptQueue.front();
        g_promptQueue.erase(g_promptQueue.begin());
        PromptFor(g_prompting);
        g_prompting = 0;
    }
}

// the app preferences an import or a sync brought, set (below)
void ApplySetupPrefs(HWND owner, const std::vector<SetupPref>& prefs);

// SettingsSyncChanged: Options' Sync tab and the sync windows show it; what the syncs brought taken, the app
// preferences another computer changed set as an import sets them, the notice said in the status bar
void SyncChanged() {
    OptionsSyncChanged();
    SyncWindowsChanged();
    using News = std::unique_ptr<PeSyncNews, core::Deleter<pe_settings_sync_news_free>>;
    News news(pe_settings_sync_news(g_core.get()));
    std::vector<SetupPref> prefs;
    for (size_t i = 0; i < pe_settings_sync_news_prefs_count(news.get()); i++) {
        const PeSyncPref* pref = pe_settings_sync_news_pref(news.get(), i);
        prefs.push_back({pref->name ? pref->name : "", pref->value ? pref->value : "", false});
    }
    ApplySetupPrefs(g_main, prefs);
    std::wstring notice = Text(pe_settings_sync_news_notice(news.get()));
    if (!notice.empty()) {
        SetStatus(notice);
    }
}

// AccountStateChanged: the status bar, the tray icon and its tooltip follow, and the compose windows of the account
// (the tree and the bar over the list follow it themselves). With `ask` (count 1) the account's one dialog, or while
// the window is in the tray or minimized a notification, whose click brings the dialog
void AccountStateChanged(int64_t account, bool ask) {
    SetSyncStatus(DoneText());
    uint32_t needing = 0;
    core::String summary(pe_accounts_summary(g_core.get(), &needing));
    TrayAttention(g_main, needing, summary ? Text(summary.get()) : L"");
    ComposeAccountStateChanged(account);
    if (!ask) {
        return;
    }
    // on the screen: the dialog (over another app's window it waits on the taskbar); in the tray or minimized: the
    // notification
    if (IsWindowVisible(g_main) && !IsIconic(g_main)) {
        if (std::ranges::find(g_promptsPosted, account) == g_promptsPosted.end()) {
            g_promptsPosted.push_back(account);
            PostMessageW(g_main, WM_ACCOUNT_PROMPT, static_cast<WPARAM>(account), 0);
        }
        return;
    }
    core::AccountStatus status(g_core.get(), account);
    std::wstring title = Text(status->notification_title);
    if (!title.empty()) {
        g_lastNotification = title;
        g_lastNotificationText = Text(status->notification_text);
        TrayNotifyAccount(g_main, title, g_lastNotificationText, account);
    }
}

void OnEvent(const UiEvent& event) {
    // the picture of a preview, for the page that asked for it: nothing else changed
    if (event.kind == PE_EVENT_KIND_PREVIEW_ANSWERED) {
        Preview::Answered(g_core.get(), event.uid);
        return;
    }
    switch (event.kind) {
    case PE_EVENT_KIND_PDF_PREVIEWS_OFF:
        // the documents say so themselves; Options, should it be open, shows the setting off
        OptionsPdfPreviewsOff();
        break;
    case PE_EVENT_KIND_SYNC_STARTED: {
        // a first download under way says how far it is rather than that mail is checked
        std::wstring downloading = DownloadText();
        SetSyncStatus(downloading.empty() ? core::T(PE_TEXT_UI_CHECKING, {{"account", g_mailbox.AccountName(event.account)}})
                                          : downloading);
        break;
    }
    case PE_EVENT_KIND_DOWNLOAD_PROGRESS:
        // how far the first download of an account is; once it ended, SyncFinished says the rest
        if (std::wstring downloading = DownloadText(); !downloading.empty()) {
            SetSyncStatus(downloading);
        }
        break;
    case PE_EVENT_KIND_SYNC_FINISHED:
        // what the rules did, else another account's first download still under way, else "Done" or the core's words
        // for the accounts (a failure stays until it syncs without)
        if (g_rulesSaid.empty()) {
            std::wstring downloading = DownloadText();
            SetSyncStatus(downloading.empty() ? DoneText() : downloading);
        } else {
            SetSyncStatus(g_rulesSaid, true);
        }
        g_rulesSaid.clear();
        // how much text the search still has to read
        ShowFolderName();
        break;
    case PE_EVENT_KIND_AUTOCONFIG_DONE:
    case PE_EVENT_KIND_SIGN_IN_DONE:
    case PE_EVENT_KIND_SIGN_IN_APP_CHECKED:
        RequestDone(event.uid);
        break;
    case PE_EVENT_KIND_NEW_MAIL:
        NotifyNewMail(event);
        break;
    case PE_EVENT_KIND_UNSUBSCRIBED:
        if (std::wstring said = g_mailbox.Unsubscribed(event.uid, event.message); !said.empty()) {
            SetStatus(said);
        }
        break;
    case PE_EVENT_KIND_SEND_WAITING:
        // counted down in the status bar, with an Undo, until it goes
        g_sendWaiting = true;
        SetTimer(g_main, TIMER_SEND_WAITING, 1000, nullptr);
        ShowOutbox();
        break;
    case PE_EVENT_KIND_MESSAGE_SENT:
        // shown by the OutboxChanged that follows it
        g_lastSent = core::T(PE_TEXT_UI_SENT_AT, {{"subject", Quoted(event.message)}, {"time", TimeNow()}});
        // a draft saved earlier is gone once sent: the status bar no longer says it is in Drafts
        if (StatusText() == core::T(PE_TEXT_UI_DRAFT_SAVED)) {
            SetStatus(L"");
        }
        break;
    case PE_EVENT_KIND_DRAFT_SAVED:
        // the window that saved it says so; one that closed after saving leaves it to the status bar
        if (!ComposeDraftSaved(event.detail, event.message)) {
            SetStatus(event.message.empty() ? core::T(PE_TEXT_UI_DRAFT_SAVED)
                                            : core::T(PE_TEXT_UI_DRAFT_NOT_SAVED, {{"reason", event.message}}));
        }
        break;
    case PE_EVENT_KIND_OUTBOX_CHANGED:
        ShowOutbox();
        break;
    case PE_EVENT_KIND_AGENT_ASK:
        // the question with the window it is about, in front
        ShowMain();
        AgentQuestion(g_main, g_core.get(), event.uid);
        break;
    case PE_EVENT_KIND_AGENT_LOG_CHANGED:
        AgentsChanged();
        break;
    case PE_EVENT_KIND_ACCOUNTS_CHANGED:
        // accounts added by an import: the folder list with them (the core syncs them)
        g_mailbox.Reload();
        break;
    case PE_EVENT_KIND_SETTINGS_CHANGED:
        // settings an import replaced: the text size of the messages (the rest is read where it is used)
        webview::SetTextZoom(pe_text_zoom(g_core.get()));
        break;
    case PE_EVENT_KIND_ADDRESS_BOOK_CHANGED:
        // contacts an import added: an open Address Book, and the list's pictures of their addresses
        AddressBookChanged();
        ContactPictureChanged();
        break;
    case PE_EVENT_KIND_KEYS_CHANGED:
        // keys an import added: what the message shown says of its signature and encryption (as the Mac and Linux
        // do), the Encryption Keys window reading them when it opens; the Address Book's marks below
        g_mailbox.ReopenShown();
        break;
    case PE_EVENT_KIND_KEYS_FOUND:
        // the core learned what was found; the window that looked keys up says what (a reading pane's Find Key, below
        // with the panes' events), every compose window shows its recipients' keys again
        ContactKeysFound(event.uid, event.count > 0);
        ComposeKeysFound(event.uid);
        break;
    case PE_EVENT_KIND_KEY_PUBLISHED:
        // what keys.openpgp.org did, over the Encryption Keys window that asked
        KeyPublished(g_core.get(), event.uid);
        break;
    case PE_EVENT_KIND_RULES_APPLIED:
        g_rulesSaid = core::T(PE_TEXT_UI_RULES_APPLIED, {{"count", std::to_wstring(event.count)}});
        SetSyncStatus(g_rulesSaid, true);
        break;
    case PE_EVENT_KIND_SETTINGS_SYNC_READY: {
        // what the others wrote applied here and what changed here sent, with the app preferences as they are now
        core::SetupExport prefs = AppPrefsExport();
        pe_settings_sync_continue(g_core.get(), prefs.get());
        break;
    }
    case PE_EVENT_KIND_SETTINGS_SYNC_CHANGED:
        SyncChanged();
        break;
    case PE_EVENT_KIND_TRANSFERRING:
        // how far messages going to another account are, and what was done once they all went; how far a large
        // message opened is
        SetStatus(event.message);
        break;
    case PE_EVENT_KIND_FAILED:
        // in the core's words, which keep it until the account syncs without a failure (the dialog of a refused
        // sign-in comes with AccountStateChanged)
        SetSyncStatus(DoneText(), true);
        break;
    case PE_EVENT_KIND_ACCOUNT_STATE_CHANGED:
        AccountStateChanged(event.account, event.count == 1);
        break;
    case PE_EVENT_KIND_UPDATE_CHECKED:
        UpdateChecked(g_main, g_core.get(), event.uid);
        break;
    default:
        break;
    }
    g_mailbox.OnEvent(event);
    // the messages open in windows of their own: shown once ready, closed once gone
    MessageWindowsEvent(event);
    // the open Message Inspectors: their message downloaded, the server's BODYSTRUCTURE here
    InspectorsEvent(g_core.get(), event);
    // the Address Book's key marks, when keys were learned
    if ((event.kind == PE_EVENT_KIND_KEYS_FOUND && event.count > 0) || event.kind == PE_EVENT_KIND_KEYS_CHANGED) {
        AddressBookKeysChanged();
    }
    // the tray and the taskbar button: what is unread in the Inboxes, when a folder changed
    if (event.kind == PE_EVENT_KIND_FOLDER_CHANGED || event.kind == PE_EVENT_KIND_SYNC_FINISHED) {
        TrayCount(g_main, pe_inbox_unread(g_core.get()));
    }
    ShowCounts();
}

// ---- the frame ----

HMENU BuildMenu() {
    HMENU file = CreatePopupMenu();
    AppendMenuW(file, MF_STRING, IDM_NEW_ACCOUNT, MenuItem(PE_TEXT_CMD_NEW_ACCOUNT).c_str());
    AppendMenuW(file, MF_STRING, IDM_ACCOUNTS, MenuItem(PE_TEXT_CMD_ACCOUNTS).c_str());
    HMENU folder = CreatePopupMenu();
    AppendMenuW(folder, MF_STRING, IDM_NEW_FOLDER, MenuItem(PE_TEXT_CMD_NEW_FOLDER).c_str());
    AppendMenuW(folder, MF_STRING, IDM_RENAME_FOLDER, MenuItem(PE_TEXT_CMD_RENAME_FOLDER).c_str());
    AppendMenuW(folder, MF_STRING, IDM_DELETE_FOLDER, MenuItem(PE_TEXT_CMD_DELETE_FOLDER).c_str());
    AppendMenuW(folder, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(folder, MF_STRING, IDM_EMPTY_FOLDER, MenuItem(PE_TEXT_CMD_EMPTY_FOLDER).c_str());
    AppendMenuW(file, MF_POPUP, reinterpret_cast<UINT_PTR>(folder), MenuItem(PE_TEXT_MENU_FOLDER).c_str());
    AppendMenuW(file, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(file, MF_STRING, IDM_SAVE_AS, MenuItem(PE_TEXT_CMD_SAVE_AS).c_str());
    AppendMenuW(file, MF_STRING, IDM_IMPORT, MenuItem(PE_TEXT_CMD_IMPORT).c_str());
    AppendMenuW(file, MF_STRING, IDM_IMPORT_ADDRESS_BOOK, MenuItem(PE_TEXT_CMD_IMPORT_ADDRESS_BOOK).c_str());
    AppendMenuW(file, MF_STRING, IDM_EXPORT_ADDRESS_BOOK, MenuItem(PE_TEXT_CMD_EXPORT_ADDRESS_BOOK).c_str());
    AppendMenuW(file, MF_STRING, IDM_IMPORT_SETUP, MenuItem(PE_TEXT_CMD_IMPORT_SETUP).c_str());
    AppendMenuW(file, MF_STRING, IDM_EXPORT_SETUP, MenuItem(PE_TEXT_CMD_EXPORT_SETUP).c_str());
    AppendMenuW(file, MF_STRING, IDM_PRINT, MenuItem(PE_TEXT_CMD_PRINT, L"Ctrl+P").c_str());
    AppendMenuW(file, MF_STRING, IDM_PRINT_CONVERSATION, MenuItem(PE_TEXT_CMD_PRINT_CONVERSATION).c_str());
    AppendMenuW(file, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(file, MF_STRING, IDM_PROPERTIES, DialogMenuItem(PE_TEXT_CMD_PROPERTIES, L"Alt+Enter").c_str());
    AppendMenuW(file, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(file, MF_STRING, IDM_EXIT, MenuItem(PE_TEXT_CMD_EXIT).c_str());
    HMENU compose = CreatePopupMenu();
    AppendMenuW(compose, MF_STRING, IDM_NEW_MAIL, MenuItem(PE_TEXT_CMD_NEW_MAIL, L"Ctrl+N").c_str());
    AppendMenuW(compose, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(compose, MF_STRING, IDM_REPLY, MenuItem(PE_TEXT_CMD_REPLY, L"Ctrl+R").c_str());
    AppendMenuW(compose, MF_STRING, IDM_REPLY_ALL, MenuItem(PE_TEXT_CMD_REPLY_ALL, L"Ctrl+Shift+R").c_str());
    AppendMenuW(compose, MF_STRING, IDM_FORWARD, MenuItem(PE_TEXT_CMD_FORWARD, L"Ctrl+F").c_str());
    AppendMenuW(compose, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(compose, MF_STRING, IDM_FLAG, MenuItem(PE_TEXT_CMD_FLAG).c_str());
    AppendMenuW(compose, MF_POPUP, reinterpret_cast<UINT_PTR>(g_mailbox.FlagMenu()), MenuItem(PE_TEXT_UI_MENU_FLAG).c_str());
    AppendMenuW(compose, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(compose, MF_STRING, IDM_ARCHIVE, MenuItem(PE_TEXT_CMD_ARCHIVE, L"A").c_str());
    AppendMenuW(compose, MF_STRING, IDM_JUNK, MenuItem(PE_TEXT_CMD_JUNK, L"Ctrl+J").c_str());
    AppendMenuW(compose, MF_STRING, IDM_NOT_JUNK, MenuItem(PE_TEXT_CMD_NOT_JUNK).c_str());
    AppendMenuW(compose, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(compose, MF_STRING, IDM_WATCH_CONVERSATION, MenuItem(PE_TEXT_CMD_WATCH_CONVERSATION, L"W").c_str());
    AppendMenuW(compose, MF_STRING, IDM_IGNORE_CONVERSATION, MenuItem(PE_TEXT_CMD_IGNORE_CONVERSATION, L"K").c_str());
    AppendMenuW(compose, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(compose, MF_STRING, IDM_CREATE_RULE_FROM_MESSAGE, MenuItem(PE_TEXT_CMD_CREATE_RULE_FROM_MESSAGE).c_str());
    AppendMenuW(compose, MF_STRING, IDM_UNSUBSCRIBE, MenuItem(PE_TEXT_CMD_UNSUBSCRIBE).c_str());
    // Message > Advanced: the Message Inspector and what it is for
    AppendMenuW(compose, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(compose, MF_POPUP, reinterpret_cast<UINT_PTR>(Mailbox::AdvancedMenu()), MenuItem(PE_TEXT_MENU_ADVANCED).c_str());
    HMENU edit = CreatePopupMenu();
    AppendMenuW(edit, MF_STRING | MF_GRAYED, IDM_UNDO, MenuItem(PE_TEXT_CMD_UNDO, L"Ctrl+Z").c_str());
    AppendMenuW(edit, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(edit, MF_STRING, IDM_SELECT_ALL, MenuItem(PE_TEXT_CMD_SELECT_ALL, L"Ctrl+A").c_str());
    AppendMenuW(edit, MF_STRING, IDM_FIND, MenuItem(PE_TEXT_CMD_FIND, L"Ctrl+Shift+F").c_str());
    AppendMenuW(edit, MF_STRING, IDM_FIND_IN_MESSAGE, MenuItem(PE_TEXT_CMD_FIND_IN_MESSAGE, L"F3").c_str());
    AppendMenuW(edit, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(edit, MF_STRING, IDM_MARK_READ, MenuItem(PE_TEXT_CMD_MARK_READ, L"Ctrl+Q").c_str());
    AppendMenuW(edit, MF_STRING, IDM_MARK_UNREAD, MenuItem(PE_TEXT_CMD_MARK_UNREAD).c_str());
    AppendMenuW(edit, MF_STRING, IDM_MARK_ALL_READ, MenuItem(PE_TEXT_CMD_MARK_ALL_READ, L"Ctrl+Shift+A").c_str());
    AppendMenuW(edit, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(edit, MF_STRING, IDM_MOVE, MenuItem(PE_TEXT_CMD_MOVE, L"Ctrl+Shift+V").c_str());
    AppendMenuW(edit, MF_STRING, IDM_COPY, MenuItem(PE_TEXT_CMD_COPY).c_str());
    AppendMenuW(edit, MF_STRING, IDM_DELETE, MenuItem(PE_TEXT_CMD_DELETE, L"Del").c_str());
    HMENU view = CreatePopupMenu();
    // checked as the menus open (UpdateMenu)
    HMENU layout = CreatePopupMenu();
    AppendMenuW(layout, MF_STRING, IDM_LAYOUT_AUTOMATIC, MenuItem(PE_TEXT_CMD_LAYOUT_AUTOMATIC).c_str());
    AppendMenuW(layout, MF_STRING, IDM_LAYOUT_CLASSIC, MenuItem(PE_TEXT_CMD_LAYOUT_CLASSIC).c_str());
    AppendMenuW(layout, MF_STRING, IDM_LAYOUT_COLUMNS, MenuItem(PE_TEXT_CMD_LAYOUT_COLUMNS).c_str());
    AppendMenuW(view, MF_POPUP, reinterpret_cast<UINT_PTR>(layout), MenuItem(PE_TEXT_MENU_LAYOUT).c_str());
    AppendMenuW(view, MF_STRING, IDM_FOLDER_LIST, MenuItem(PE_TEXT_CMD_FOLDER_LIST, L"F9").c_str());
    AppendMenuW(view, MF_POPUP, reinterpret_cast<UINT_PTR>(Mailbox::SortMenu()), MenuItem(PE_TEXT_MENU_SORT_BY).c_str());
    // checked as the menu opens (UpdateMenu); no keys, so it never changes by accident
    HMENU textSize = CreatePopupMenu();
    AppendMenuW(textSize, MF_STRING, IDM_TEXT_SIZE_LARGEST, MenuItem(PE_TEXT_CMD_TEXT_SIZE_LARGEST).c_str());
    AppendMenuW(textSize, MF_STRING, IDM_TEXT_SIZE_LARGER, MenuItem(PE_TEXT_CMD_TEXT_SIZE_LARGER).c_str());
    AppendMenuW(textSize, MF_STRING, IDM_TEXT_SIZE_MEDIUM, MenuItem(PE_TEXT_CMD_TEXT_SIZE_MEDIUM).c_str());
    AppendMenuW(textSize, MF_STRING, IDM_TEXT_SIZE_SMALLER, MenuItem(PE_TEXT_CMD_TEXT_SIZE_SMALLER).c_str());
    AppendMenuW(textSize, MF_STRING, IDM_TEXT_SIZE_SMALLEST, MenuItem(PE_TEXT_CMD_TEXT_SIZE_SMALLEST).c_str());
    AppendMenuW(view, MF_POPUP, reinterpret_cast<UINT_PTR>(textSize), MenuItem(PE_TEXT_MENU_TEXT_SIZE).c_str());
    AppendMenuW(view, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(view, MF_STRING, IDM_NEXT_MESSAGE, MenuItem(PE_TEXT_CMD_NEXT_MESSAGE, L"Ctrl+.").c_str());
    AppendMenuW(view, MF_STRING, IDM_PREVIOUS_MESSAGE, MenuItem(PE_TEXT_CMD_PREVIOUS_MESSAGE, L"Ctrl+,").c_str());
    AppendMenuW(view, MF_STRING, IDM_NEXT_UNREAD, MenuItem(PE_TEXT_CMD_NEXT_UNREAD, L"N").c_str());
    AppendMenuW(view, MF_STRING, IDM_GO_TO_FOLDER, MenuItem(PE_TEXT_CMD_GO_TO_FOLDER, L"Ctrl+Y").c_str());
    AppendMenuW(view, MF_SEPARATOR, 0, nullptr);
    // the conversation in the reading pane, as the Mac's and Linux's View menus have it
    AppendMenuW(view, MF_STRING, IDM_NEXT_IN_CONVERSATION, MenuItem(PE_TEXT_CMD_NEXT_IN_CONVERSATION, L"Alt+Down").c_str());
    AppendMenuW(view, MF_STRING, IDM_PREVIOUS_IN_CONVERSATION, MenuItem(PE_TEXT_CMD_PREVIOUS_IN_CONVERSATION, L"Alt+Up").c_str());
    AppendMenuW(view, MF_STRING, IDM_OPEN_ALL_MESSAGES, MenuItem(PE_TEXT_CMD_OPEN_ALL_MESSAGES).c_str());
    AppendMenuW(view, MF_STRING, IDM_FOLD_ALL_MESSAGES, MenuItem(PE_TEXT_CMD_FOLD_ALL_MESSAGES).c_str());
    AppendMenuW(view, MF_SEPARATOR, 0, nullptr);
    // checked once the list has read the setting (CreateChildren)
    AppendMenuW(view, MF_STRING, IDM_HIDE_IGNORED, MenuItem(PE_TEXT_CMD_HIDE_IGNORED).c_str());
    AppendMenuW(view, MF_STRING, IDM_HIDE_READ, MenuItem(PE_TEXT_CMD_HIDE_READ).c_str());
    AppendMenuW(view, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(view, MF_STRING, IDM_PICTURES, MenuItem(PE_TEXT_CMD_PICTURES).c_str());
    AppendMenuW(view, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(view, MF_STRING, IDM_VIEW_SOURCE, MenuItem(PE_TEXT_CMD_VIEW_SOURCE, L"Ctrl+U").c_str());
    HMENU tools = CreatePopupMenu();
    AppendMenuW(tools, MF_STRING, IDM_SYNC, MenuItem(PE_TEXT_CMD_SYNC, L"F5").c_str());
    AppendMenuW(tools, MF_STRING | MF_GRAYED, IDM_SIGN_IN_AGAIN, DialogMenuItem(PE_TEXT_CMD_SIGN_IN_AGAIN).c_str());
    AppendMenuW(tools, MF_STRING, IDM_OUTBOX, MenuItem(PE_TEXT_CMD_OUTBOX).c_str());
    AppendMenuW(tools, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(tools, MF_STRING, IDM_ADDRESS_BOOK, MenuItem(PE_TEXT_CMD_ADDRESS_BOOK, L"Ctrl+Shift+B").c_str());
    AppendMenuW(tools, MF_STRING, IDM_ADD_SENDER_TO_BOOK, MenuItem(PE_TEXT_CMD_ADD_SENDER_TO_BOOK).c_str());
    AppendMenuW(tools, MF_STRING, IDM_MESSAGE_RULES, MenuItem(PE_TEXT_CMD_MESSAGE_RULES).c_str());
    AppendMenuW(tools, MF_STRING, IDM_ENCRYPTION_KEYS, MenuItem(PE_TEXT_CMD_ENCRYPTION_KEYS).c_str());
    AppendMenuW(tools, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(tools, MF_STRING, IDM_AI_AGENTS, MenuItem(PE_TEXT_CMD_AI_AGENTS).c_str());
    AppendMenuW(tools, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(tools, MF_STRING | (g_notify ? MF_CHECKED : 0), IDM_NOTIFY, MenuItem(PE_TEXT_CMD_NOTIFY).c_str());
    AppendMenuW(tools, MF_STRING, IDM_DEFAULT_APP, MenuItem(PE_TEXT_CMD_DEFAULT_APP).c_str());
    AppendMenuW(tools, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(tools, MF_STRING, IDM_OPTIONS, MenuItem(PE_TEXT_CMD_OPTIONS).c_str());
    HMENU help = CreatePopupMenu();
    AppendMenuW(help, MF_STRING, IDM_HELP, MenuItem(PE_TEXT_CMD_HELP, L"F1").c_str());
    AppendMenuW(help, MF_SEPARATOR, 0, nullptr);
    if (!UpdatesFromStore()) {
        AppendMenuW(help, MF_STRING, IDM_CHECK_FOR_UPDATES, MenuItem(PE_TEXT_WIN_CHECK_UPDATES).c_str());
    }
    AppendMenuW(help, MF_STRING, IDM_ABOUT, MenuItem(PE_TEXT_CMD_ABOUT).c_str());
    HMENU bar = CreateMenu();
    AppendMenuW(bar, MF_POPUP, reinterpret_cast<UINT_PTR>(file), MenuItem(PE_TEXT_MENU_FILE).c_str());
    AppendMenuW(bar, MF_POPUP, reinterpret_cast<UINT_PTR>(edit), MenuItem(PE_TEXT_MENU_EDIT).c_str());
    AppendMenuW(bar, MF_POPUP, reinterpret_cast<UINT_PTR>(view), MenuItem(PE_TEXT_MENU_VIEW).c_str());
    AppendMenuW(bar, MF_POPUP, reinterpret_cast<UINT_PTR>(tools), MenuItem(PE_TEXT_MENU_TOOLS).c_str());
    AppendMenuW(bar, MF_POPUP, reinterpret_cast<UINT_PTR>(compose), MenuItem(PE_TEXT_MENU_MESSAGE).c_str());
    AppendMenuW(bar, MF_POPUP, reinterpret_cast<UINT_PTR>(help), MenuItem(PE_TEXT_MENU_HELP).c_str());
    return bar;
}

HACCEL BuildAccelerators() {
    ACCEL keys[] = {
        {FVIRTKEY, VK_F5, IDM_SYNC},
        {FVIRTKEY, VK_F9, IDM_FOLDER_LIST},
        {FVIRTKEY | FCONTROL, 'Q', IDM_MARK_READ},
        {FVIRTKEY | FCONTROL, 'J', IDM_JUNK},
        {FVIRTKEY | FCONTROL | FSHIFT, 'A', IDM_MARK_ALL_READ},
        {FVIRTKEY | FCONTROL, 'N', IDM_NEW_MAIL},
        {FVIRTKEY | FCONTROL, 'R', IDM_REPLY},
        {FVIRTKEY | FCONTROL | FSHIFT, 'R', IDM_REPLY_ALL},
        {FVIRTKEY | FCONTROL, 'F', IDM_FORWARD},
        {FVIRTKEY | FCONTROL | FSHIFT, 'V', IDM_MOVE},
        {FVIRTKEY | FCONTROL | FSHIFT, 'F', IDM_FIND},
        {FVIRTKEY | FCONTROL, 'P', IDM_PRINT},
        {FVIRTKEY | FALT, VK_RETURN, IDM_PROPERTIES},
        {FVIRTKEY | FCONTROL, 'U', IDM_VIEW_SOURCE},
        {FVIRTKEY | FCONTROL | FALT, 'I', IDM_INSPECT_MESSAGE},
        {FVIRTKEY | FCONTROL, 'A', IDM_SELECT_ALL},
        {FVIRTKEY | FCONTROL, 'Z', IDM_UNDO},
        {FVIRTKEY | FCONTROL, VK_OEM_PERIOD, IDM_NEXT_MESSAGE},
        {FVIRTKEY | FCONTROL, VK_OEM_COMMA, IDM_PREVIOUS_MESSAGE},
        // the conversation in the reading pane: its next and previous message
        {FVIRTKEY | FALT, VK_DOWN, IDM_NEXT_IN_CONVERSATION},
        {FVIRTKEY | FALT, VK_UP, IDM_PREVIOUS_IN_CONVERSATION},
        {FVIRTKEY | FCONTROL, 'Y', IDM_GO_TO_FOLDER},
        {FVIRTKEY, VK_F3, IDM_FIND_IN_MESSAGE},
        {FVIRTKEY | FCONTROL | FSHIFT, 'B', IDM_ADDRESS_BOOK},
    };
    return CreateAcceleratorTableW(keys, static_cast<int>(std::size(keys)));
}

void CreateToolbar(HWND hwnd) {
    // the search field lies on the toolbar: clipped out of it, so a repaint of the buttons never covers the field
    g_toolbar = CreateBar(hwnd, CCS_NODIVIDER | CCS_TOP | WS_CLIPSIBLINGS, 0, BarIcons::Big);
    struct Button {
        WORD id;
        PeText text;
        int icon;
        // BTNS_DROPDOWN: a menu of the accounts beside it, as Outlook Express has
        BYTE style = BTNS_BUTTON;
    };
    // in groups as Outlook Express has them: writing, answering, the message, getting mail, read state (0 separates)
    Button buttons[] = {
        // the folder list on and off, pressed while it is shown (UpdateFolderListButton), as the Mac's and Linux's
        // sidebar buttons
        {IDM_FOLDER_LIST, PE_TEXT_UI_FOLDERS, ICON_PANEL_LEFT},
        {0, PE_TEXT_MENU_FILE, 0},
        {IDM_NEW_MAIL, PE_TEXT_UI_TB_CREATE_MAIL, ICON_MAIL_ADD, BTNS_DROPDOWN},
        {0, PE_TEXT_MENU_FILE, 0},
        {IDM_REPLY, PE_TEXT_UI_TB_REPLY, ICON_ARROW_REPLY},
        {IDM_REPLY_ALL, PE_TEXT_UI_TB_REPLY_ALL, ICON_ARROW_REPLY_ALL},
        {IDM_FORWARD, PE_TEXT_UI_TB_FORWARD, ICON_ARROW_FORWARD},
        {0, PE_TEXT_MENU_FILE, 0},
        {IDM_PRINT, PE_TEXT_UI_TB_PRINT, ICON_PRINT},
        {IDM_DELETE, PE_TEXT_UI_TB_DELETE, ICON_DELETE},
        {IDM_ARCHIVE, PE_TEXT_UI_TB_ARCHIVE, ICON_ARCHIVE},
        // Not Junk in place of it in a Junk folder (UpdateJunkButton)
        {IDM_JUNK, PE_TEXT_UI_TB_JUNK, ICON_MAIL_PROHIBITED},
        {0, PE_TEXT_MENU_FILE, 0},
        {IDM_SYNC, PE_TEXT_UI_TB_SYNC, ICON_ARROW_SYNC, BTNS_DROPDOWN},
        {0, PE_TEXT_MENU_FILE, 0},
        {IDM_MARK_READ, PE_TEXT_UI_TB_MARK_READ, ICON_MAIL_READ},
        {IDM_MARK_UNREAD, PE_TEXT_UI_TB_MARK_UNREAD, ICON_MAIL_UNREAD},
        // pressed while on (UpdateUnreadOnlyButton)
        {IDM_HIDE_READ, PE_TEXT_UI_TOOL_UNREAD_ONLY, ICON_FILTER},
    };
    for (const Button& button : buttons) {
        std::wstring label = button.id ? core::T(button.text) : std::wstring();
        AddButton(g_toolbar, button.id, button.id ? label.c_str() : nullptr, button.style, button.icon);
    }
    // the command bar: labels beside the main actions' icons only, the rest a tooltip, as Explorer's
    for (int id : {IDM_FOLDER_LIST, IDM_PRINT, IDM_MARK_READ, IDM_MARK_UNREAD, IDM_HIDE_READ}) {
        IconOnly(g_toolbar, id);
    }
    SendMessageW(g_toolbar, TB_AUTOSIZE, 0, 0);
    // a static, so a click leaves the keyboard where it was
    g_chevron = CreateChild(hwnd, L"STATIC", L"", SS_OWNERDRAW | SS_NOTIFY, IDC_TOOLBAR_MORE, {});
    look::TrackHover(g_chevron);
    ShowWindow(g_chevron, SW_HIDE);
}

int ChevronWidth() {
    return Scale(16);
}

// the chevron right after the last button shown, as a rebar puts it; hidden while every button fits
void PlaceChevron(int buttons) {
    if (g_toolbarShown >= buttons) {
        ShowWindow(g_chevron, SW_HIDE);
        return;
    }
    POINT at = {g_toolbarShown > 0 ? g_toolbarEdges[g_toolbarShown - 1].right + Scale(2) : 0, g_buttonsTop};
    MapWindowPoints(g_toolbar, g_main, &at, 1);
    SetWindowPos(g_chevron, HWND_TOP, at.x, at.y, ChevronWidth(), g_buttonsBottom - g_buttonsTop, SWP_NOACTIVATE | SWP_SHOWWINDOW);
}

// a flat button's face, sunk while its menu is open, with » near its top as the rebar's chevron has it
void DrawChevron(const DRAWITEMSTRUCT& item) {
    RECT face = look::FlatButton(item, g_chevronDown);
    face.top += Scale(4);
    HGDIOBJ old = SelectObject(item.hDC, UiFont());
    SetBkMode(item.hDC, TRANSPARENT);
    SetTextColor(item.hDC, look::Color(look::Role::FaceText));
    DrawTextW(item.hDC, L"\u00BB", 1, &face, DT_CENTER | DT_TOP | DT_SINGLELINE | DT_NOPREFIX);
    SelectObject(item.hDC, old);
}

// the buttons that do not fit, in a menu under the chevron: their words, on or off as the buttons are
void ShowHiddenButtons() {
    int buttons = static_cast<int>(SendMessageW(g_toolbar, TB_BUTTONCOUNT, 0, 0));
    HMENU menu = CreatePopupMenu();
    bool separate = false;
    for (int i = g_toolbarShown; i < buttons; i++) {
        TBBUTTON button = {};
        SendMessageW(g_toolbar, TB_GETBUTTON, i, reinterpret_cast<LPARAM>(&button));
        if (button.fsStyle & BTNS_SEP) {
            separate = GetMenuItemCount(menu) > 0;
            continue;
        }
        if (separate) {
            AppendMenuW(menu, MF_SEPARATOR, 0, nullptr);
            separate = false;
        }
        std::wstring label(static_cast<size_t>(SendMessageW(g_toolbar, TB_GETBUTTONTEXTW, button.idCommand, 0)), L'\0');
        SendMessageW(g_toolbar, TB_GETBUTTONTEXTW, button.idCommand, reinterpret_cast<LPARAM>(label.data()));
        bool enabled = (button.fsState & TBSTATE_ENABLED) != 0;
        bool checked = (button.fsState & TBSTATE_CHECKED) != 0;
        AppendMenuW(menu, MF_STRING | (enabled ? 0 : MF_GRAYED) | (checked ? MF_CHECKED : 0), button.idCommand, label.c_str());
    }
    RECT at;
    GetWindowRect(g_chevron, &at);
    g_chevronDown = true;
    InvalidateRect(g_chevron, nullptr, TRUE);
    TrackPopupMenu(menu, TPM_LEFTALIGN | TPM_TOPALIGN, at.left, at.bottom, 0, g_main, nullptr);
    g_chevronDown = false;
    InvalidateRect(g_chevron, nullptr, TRUE);
    DestroyMenu(menu);
}

RECT ContentArea() {
    RECT client;
    GetClientRect(g_main, &client);
    RECT bar;
    GetWindowRect(g_toolbar, &bar);
    client.top += bar.bottom - bar.top;
    GetWindowRect(g_status, &bar);
    client.bottom -= bar.bottom - bar.top;
    return client;
}

// where the panes go: the tree width and the list height as Layout clamps them, and where the list and the reading
// pane start (at the left edge while the folder list is hidden), in pixels
struct Panes {
    RECT area;
    int treeWidth;
    int listHeight;
    int right;
    // the list's width beside the reading pane in Columns
    int listWidth;
};

Panes Measure() {
    RECT area = ContentArea();
    int width = area.right - area.left;
    int height = area.bottom - area.top;
    int treeWidth = std::clamp(Scale(g_treeWidth), Scale(80), std::max(Scale(80), width - Scale(200)));
    int listHeight = std::clamp(Scale(g_listHeight), Scale(60), std::max(Scale(60), height - Scale(120)));
    int right = g_folderList ? area.left + treeWidth + Scale(kGap) : area.left;
    // at least 280, at most half of what the folders leave: the reading pane takes what the window gains
    int listWidth = std::clamp(Scale(g_listWidth), Scale(280), std::max(Scale(280), static_cast<int>(area.right - right) / 2));
    return {area, treeWidth, listHeight, right, listWidth};
}

// how many buttons end before `right`, from the end without every button past it and a separator that would be last
int ButtonsBefore(int right) {
    int buttons = static_cast<int>(g_toolbarEdges.size()), shown = buttons;
    while (shown > 0 && (g_toolbarEdges[shown - 1].right > right || (shown < buttons && g_toolbarEdges[shown - 1].separator))) {
        shown--;
    }
    return shown;
}

// the Find box gives way to the buttons' longer words in other languages, down to its least width; the buttons that
// still run under it are hidden from the end, in the menu of the chevron after the others
void FitToolbar(const RECT& bar) {
    // by index: the separators share the command id 0
    auto stateOf = [](int index) {
        TBBUTTON button = {};
        SendMessageW(g_toolbar, TB_GETBUTTON, index, reinterpret_cast<LPARAM>(&button));
        return button;
    };
    auto setHidden = [&](int index, bool hidden) {
        BYTE now = stateOf(index).fsState;
        BYTE wanted = hidden ? (now | TBSTATE_HIDDEN) : (now & ~TBSTATE_HIDDEN);
        if (wanted != now) {
            TBBUTTONINFOW info = {sizeof(info), TBIF_BYINDEX | TBIF_STATE};
            info.fsState = wanted;
            SendMessageW(g_toolbar, TB_SETBUTTONINFOW, index, reinterpret_cast<LPARAM>(&info));
        }
    };
    int buttons = static_cast<int>(SendMessageW(g_toolbar, TB_BUTTONCOUNT, 0, 0));
    // where each button ends with all of them shown, measured again only when the buttons change
    if (static_cast<int>(g_toolbarEdges.size()) != buttons) {
        g_toolbarEdges.clear();
        for (int i = 0; i < buttons; i++) {
            setHidden(i, false);
        }
        for (int i = 0; i < buttons; i++) {
            RECT item = {};
            SendMessageW(g_toolbar, TB_GETITEMRECT, i, reinterpret_cast<LPARAM>(&item));
            g_toolbarEdges.push_back({static_cast<int>(item.right), (stateOf(i).fsStyle & BTNS_SEP) != 0});
            if (i == 0) {
                g_buttonsTop = item.top;
                g_buttonsBottom = item.bottom;
            }
        }
    }
    int findLeft = g_mailbox.PlaceFind(bar, buttons > 0 ? g_toolbarEdges.back().right : 0) - Scale(4);
    int shown = ButtonsBefore(findLeft);
    // some hidden: the chevron needs its room too
    if (shown < buttons) {
        shown = ButtonsBefore(findLeft - ChevronWidth() - Scale(2));
    }
    for (int i = 0; i < buttons; i++) {
        setHidden(i, i >= shown);
    }
    g_toolbarShown = shown;
    PlaceChevron(buttons);
}

// the layout for the window's width now (pe_layout_for), the list drawn as it has it; Automatic turning to Columns
// says how to change it, once
void DecideLayout() {
    RECT client = {};
    if (!g_main || !GetClientRect(g_main, &client)) {
        return;
    }
    int width = MulDiv(client.right, 96, static_cast<int>(GetDpiForWindow(g_main)));
    PeLayout layout = pe_layout_for(g_layoutMode, static_cast<uint32_t>(std::max(0, width)), g_layout);
    if (layout == g_layout && g_mailbox.Columns() == (layout == PE_LAYOUT_COLUMNS)) {
        return;
    }
    g_layout = layout;
    g_mailbox.SetColumns(layout == PE_LAYOUT_COLUMNS);
    if (layout == PE_LAYOUT_COLUMNS && g_layoutMode == PE_LAYOUT_MODE_AUTOMATIC) {
        ColumnsNote();
    }
}

void Layout() {
    SendMessageW(g_toolbar, TB_AUTOSIZE, 0, 0);
    RECT bar;
    GetClientRect(g_toolbar, &bar);
    FitToolbar(bar);
    // measured again with the buttons that are shown now: a bar autosized while all were hidden has no label row
    SendMessageW(g_toolbar, TB_AUTOSIZE, 0, 0);
    GetClientRect(g_toolbar, &bar);
    SendMessageW(g_status, WM_SIZE, 0, 0);
    DecideLayout();
    Panes panes = Measure();
    const RECT& area = panes.area;
    int gap = Scale(kGap);
    int right = panes.right;
    RECT tree = g_folderList ? RECT{area.left, area.top, area.left + panes.treeWidth, area.bottom} : RECT{};
    // Classic: the list above the reading pane; Columns: beside it
    bool columns = g_layout == PE_LAYOUT_COLUMNS;
    RECT list = columns ? RECT{right, area.top, right + panes.listWidth, area.bottom}
                        : RECT{right, area.top, area.right, area.top + panes.listHeight};
    RECT reader = columns ? RECT{list.right + gap, area.top, area.right, area.bottom} : RECT{right, list.bottom + gap, area.right, area.bottom};
    g_mailbox.Layout(tree, list, reader);
    LayoutStatus();
}

// the status, the outgoing mail (wide enough for a subject), the counts as wide as they are (longer translated)
void LayoutStatus() {
    RECT bar;
    GetClientRect(g_status, &bar);
    int width = static_cast<int>(bar.right - bar.left);
    // measured in the status bar's own font, with room for the pane's borders and the size grip
    std::wstring counts = StatusText(2);
    HDC dc = GetDC(g_status);
    HGDIOBJ font = reinterpret_cast<HGDIOBJ>(SendMessageW(g_status, WM_GETFONT, 0, 0));
    HGDIOBJ old = SelectObject(dc, font ? font : UiFont());
    SIZE text = {};
    GetTextExtentPoint32W(dc, counts.c_str(), static_cast<int>(counts.size()), &text);
    SelectObject(dc, old);
    ReleaseDC(g_status, dc);
    int countsWidth = std::max(Scale(220), static_cast<int>(text.cx) + Scale(12) + GetSystemMetrics(SM_CXVSCROLL));
    int parts[] = {std::max(0, width - countsWidth - Scale(340)), std::max(0, width - countsWidth), -1};
    SendMessageW(g_status, SB_SETPARTS, 3, reinterpret_cast<LPARAM>(parts));
    // the Undo of a message waiting to be sent, at the right end of the outgoing pane
    RECT pane = {};
    if (g_undoSend && SendMessageW(g_status, SB_GETRECT, 1, reinterpret_cast<LPARAM>(&pane))) {
        int buttonWidth = ButtonWidth({core::T(PE_TEXT_UI_UNDO_BUTTON)});
        MoveWindow(g_undoSend, pane.right - buttonWidth - 2, pane.top + 1, buttonWidth, pane.bottom - pane.top - 2, TRUE);
    }
}

// the status bar hands the clicks of its Undo button to the main window
LRESULT CALLBACK StatusProc(HWND hwnd, UINT message, WPARAM wParam, LPARAM lParam, UINT_PTR, DWORD_PTR) {
    if (message == WM_COMMAND && LOWORD(wParam) == IDC_UNDO_SEND) {
        return SendMessageW(g_main, message, wParam, lParam);
    }
    return DefSubclassProc(hwnd, message, wParam, lParam);
}

// takes back the message that waits to be sent: it opens again as it was, or the status bar says it went
void UndoSend() {
    EndSendWaiting();
    int64_t account = 0;
    char* said = nullptr;
    core::Draft draft(pe_undo_send(g_core.get(), &account, &said));
    core::String status(said);
    if (draft) {
        OpenCompose(g_main, g_core.get(), account, pe_draft_info(draft.get()));
    }
    SetStatus(status ? Text(status.get()) : L"");
    ShowOutbox();
}

// which splitter is under a point of the client area: 0 none, 1 beside the tree, 2 below the list
int SplitterAt(POINT point) {
    Panes panes = Measure();
    int gap = Scale(kGap);
    // Columns: the second one is between the list and the reading pane, from top to bottom
    if (g_layout == PE_LAYOUT_COLUMNS && point.y >= panes.area.top && point.y < panes.area.bottom) {
        int listRight = panes.right + panes.listWidth;
        if (point.x >= listRight && point.x < listRight + gap) {
            return 2;
        }
    }
    int treeRight = panes.area.left + panes.treeWidth;
    if (g_folderList && point.y >= panes.area.top && point.y < panes.area.bottom && point.x >= treeRight &&
        point.x < treeRight + gap) {
        return 1;
    }
    int listBottom = panes.area.top + panes.listHeight;
    if (g_layout == PE_LAYOUT_CLASSIC && point.x >= panes.right && point.y >= listBottom && point.y < listBottom + gap) {
        return 2;
    }
    return 0;
}

void DragSplitter(POINT point) {
    RECT area = ContentArea();
    int dpi = static_cast<int>(GetDpiForWindow(g_main));
    if (g_dragging == 1) {
        g_treeWidth = std::max(80, MulDiv(point.x - area.left, 96, dpi));
    } else if (g_layout == PE_LAYOUT_COLUMNS) {
        g_listWidth = std::max(280, MulDiv(point.x - Measure().right, 96, dpi));
    } else {
        g_listHeight = std::max(60, MulDiv(point.y - area.top, 96, dpi));
    }
    Layout();
}

std::wstring StorePath() {
    PWSTR base = nullptr;
    std::wstring dir;
    if (SUCCEEDED(SHGetKnownFolderPath(FOLDERID_LocalAppData, 0, nullptr, &base))) {
        dir = std::wstring(base) + L"\\InboxClassic";
    }
    CoTaskMemFree(base);
    CreateDirectoryW(dir.c_str(), nullptr);
    return dir + L"\\store.db";
}

// the command line, options for test runs: --store <file> uses another mail store, --memory-passwords keeps
// passwords for this run only, --pin-certificate <file> trusts only that server certificate (see res/help.html),
// --key-server <url> looks keys up on a server of the UI test on this computer,
// --sign-in-page-file <file> writes the page of a browser sign-in there for the test to open instead of the browser
struct Arguments {
    std::wstring store;
    std::wstring certificate;
    bool memoryPasswords = false;
    // --version: print it and exit
    bool version = false;
    // a mailto: link Windows hands the default mail program, a new message to write
    std::wstring mailto;
    // a message file (.eml) File Explorer opens with the app: its full path, shown in a message window
    std::wstring file;
    // --mcp: relay an AI agent's MCP connection to the app that is running (started when it is not), no window
    bool mcp = false;
    // --background: started for an agent (by --mcp), in the tray without its window
    bool background = false;
    // --test-hooks: the UI test drops and drags in place of Explorer (WM_COPYDATA kTestDragOut, kTestDropFiles) and
    // asks which notification was shown (kTestNotification); messages are downloaded only when opened, which the test's
    // steps expect (its step of Options checks the choices)
    bool testHooks = false;
    // --adds-accounts: with --test-hooks only, the test adds its accounts itself (the deep test's driver, through
    // kTestDeep): the first start asks for none
    bool addsAccounts = false;
    // --opened-files-log <path>: with --test-hooks only, the files and links the app would open are written there
    // in place of opening them
    std::wstring openedFilesLog;
    // --key-server <url>: keys are looked up on this server on this computer (the UI test's harness), never on the
    // internet
    std::wstring keyServer;
    // --picture-server <url>: with --test-hooks only, the UI test's picture server on this computer, the one address
    // there that a message's pictures may come from
    std::wstring pictureServer;
    // --update-server <url>: with --test-hooks only, checks for a new version ask the UI test's server on this
    // computer in place of GitHub; a test run without it never checks by itself
    std::wstring updateServer;
    // --language <code>: the windows in that language (`de`; `qps` the pseudo-language of the UI test), whatever
    // Options says
    std::wstring language;
    // the options again, for a restart in another language: without a mailto: link (it was handled) and without
    // --background (the window is in use)
    std::wstring restart;
};
Arguments g_arguments;

// a check for a new version by itself, which the core runs once a day; never in a test run that did not ask for it
void CheckForUpdatesWhenDue() {
    if (!g_arguments.testHooks || !g_arguments.updateServer.empty()) {
        CheckForUpdates(g_core.get(), false);
    }
}

// where a mailto: link starts in the command line, npos for none
size_t MailtoStart(const std::wstring& line) {
    for (size_t at = line.find(L':'); at != std::wstring::npos; at = line.find(L':', at + 1)) {
        if (at >= 6 && _wcsnicmp(line.c_str() + at - 6, L"mailto", 6) == 0) {
            return at - 6;
        }
    }
    return std::wstring::npos;
}

// `arg` as CommandLineToArgvW reads it back: in quotes, a quote and the backslashes before one escaped
std::wstring QuoteArgument(const std::wstring& arg) {
    std::wstring quoted = L"\"";
    size_t backslashes = 0;
    for (wchar_t c : arg) {
        if (c == L'\\') {
            backslashes++;
            continue;
        }
        quoted.append(c == L'"' ? 2 * backslashes + 1 : backslashes, L'\\');
        backslashes = 0;
        quoted += c;
    }
    quoted.append(2 * backslashes, L'\\');
    return quoted + L"\"";
}

void ReadArguments() {
    // a mailto: link is the rest of the command line, whatever it has in it: a link made up to look like more
    // arguments ("... --store ...") stays part of the link, and only what comes before it is read as options
    std::wstring line = GetCommandLineW();
    if (size_t start = MailtoStart(line); start != std::wstring::npos) {
        g_arguments.mailto = line.substr(start);
        while (!g_arguments.mailto.empty() && (g_arguments.mailto.back() == L'"' || g_arguments.mailto.back() == L' ')) {
            g_arguments.mailto.pop_back();
        }
        line.resize(start);
    }
    int count = 0;
    LPWSTR* argv = CommandLineToArgvW(line.c_str(), &count);
    // what a restart passes on: the options this start had, but for --background and --language (a restart is how
    // a language picked in Options takes effect)
    auto keep = [](const std::wstring& arg) { g_arguments.restart += L" " + QuoteArgument(arg); };
    for (int i = 1; argv && i < count; i++) {
        std::wstring arg = argv[i];
        // what is no option is a file to open (the installer registers "exe" "%1"), not passed on to a restart
        if (!arg.starts_with(L"--")) {
            if (g_arguments.file.empty()) {
                wchar_t full[MAX_PATH * 4] = L"";
                DWORD length = GetFullPathNameW(arg.c_str(), static_cast<DWORD>(std::size(full)), full, nullptr);
                g_arguments.file = length > 0 && length < std::size(full) ? full : arg;
            }
            continue;
        }
        if (arg == L"--language" && i + 1 < count) {
            g_arguments.language = argv[++i];
            continue;
        }
        // --mcp --name <name>: the name an agent's settings give it for an access of its own, which the relay reads
        // (pe-mcp); not a file to open
        if (arg == L"--name" && i + 1 < count) {
            i++;
            continue;
        }
        if (arg != L"--background") {
            keep(arg);
        }
        if (arg == L"--store" && i + 1 < count) {
            g_arguments.store = argv[++i];
            keep(g_arguments.store);
        } else if (arg == L"--key-server" && i + 1 < count) {
            g_arguments.keyServer = argv[++i];
            keep(g_arguments.keyServer);
        } else if (arg == L"--picture-server" && i + 1 < count) {
            g_arguments.pictureServer = argv[++i];
            keep(g_arguments.pictureServer);
        } else if (arg == L"--update-server" && i + 1 < count) {
            g_arguments.updateServer = argv[++i];
            keep(g_arguments.updateServer);
        } else if (arg == L"--pin-certificate" && i + 1 < count) {
            g_arguments.certificate = argv[++i];
            keep(g_arguments.certificate);
        } else if (arg == L"--sign-in-page-file" && i + 1 < count) {
            keep(argv[++i]);
            SetSignInPageFile(argv[i]);
        } else if (arg == L"--opened-files-log" && i + 1 < count) {
            g_arguments.openedFilesLog = argv[++i];
            keep(g_arguments.openedFilesLog);
        } else if (arg == L"--memory-passwords") {
            g_arguments.memoryPasswords = true;
        } else if (arg == L"--version") {
            g_arguments.version = true;
        } else if (arg == L"--mcp") {
            g_arguments.mcp = true;
        } else if (arg == L"--background") {
            g_arguments.background = true;
        } else if (arg == L"--test-hooks") {
            g_arguments.testHooks = true;
        } else if (arg == L"--adds-accounts") {
            g_arguments.addsAccounts = true;
        }
    }
    LocalFree(argv);
    // a release start never logs the links of its messages: only the UI test's, which passes both
    if (g_arguments.testHooks && !g_arguments.openedFilesLog.empty()) {
        SetOpenedFilesLog(g_arguments.openedFilesLog);
    }
}

bool OpenCore(HWND hwnd) {
    std::string path = core::Narrow(g_arguments.store.empty() ? StorePath() : g_arguments.store);
    uint32_t flags = g_arguments.memoryPasswords ? PE_OPEN_MEMORY_PASSWORDS : 0;
    std::string certificate = core::Narrow(g_arguments.certificate);
    SetInstantFormat();
    pe_set_codes_in_notifications(GetPreference(kCodesPreference, 0) != 0);
    g_core.reset(pe_core_open_with(path.c_str(), flags, certificate.empty() ? nullptr : certificate.c_str(), OnCoreEvent, hwnd));
    if (g_core) {
        // View > Text Size of the last run
        webview::SetTextZoom(pe_text_zoom(g_core.get()));
        // the documents carry a dark look for a dark Windows unless Options turned it off
        pe_follow_dark_windows(g_core.get());
    }
    if (g_core && !g_arguments.keyServer.empty()) {
        pe_core_use_test_key_server(g_core.get(), core::Narrow(g_arguments.keyServer).c_str());
    }
    // the test's picture server only for a test run, as --opened-files-log
    if (g_core && g_arguments.testHooks && !g_arguments.pictureServer.empty()) {
        pe_core_use_test_picture_server(g_core.get(), core::Narrow(g_arguments.pictureServer).c_str());
    }
    if (g_core && g_arguments.testHooks && !g_arguments.updateServer.empty()) {
        pe_core_use_test_update_server(g_core.get(), core::Narrow(g_arguments.updateServer).c_str());
    }
    if (g_core && g_arguments.testHooks) {
        pe_set_download_ahead(g_core.get(), PE_DOWNLOAD_AHEAD_NEVER);
        // a message sent goes at once, but in the step of Undo Send, which turns the wait on in Options
        pe_set_send_delay_index(g_core.get(), 0);
        // the brand logo of the list's step comes from a server of the test on the loopback address
        pe_allow_loopback_logos_for_tests(true);
    }
    if (g_core) {
        // where the user's AI agents reach this app (--mcp); another app with this store open keeps them
        pe_mcp_start(g_core.get());
    }
    return g_core != nullptr;
}

}  // namespace

const char* StoreArgument() {
    static std::string store;
    store = core::Narrow(g_arguments.store);
    return store.empty() ? nullptr : store.c_str();
}

namespace {

// --mcp: the relay of an agent's MCP server, to the app that has this store open; the app is started in the
// background when it is not running
int RelayMcp() {
    std::string store = core::Narrow(g_arguments.store.empty() ? StorePath() : g_arguments.store);
    return pe_mcp_relay(store.c_str(), StoreArgument());
}

// the pane sizes and the window's place and size, kept for the next start; not by the UI test, which keeps the
// user's own
void SavePanes() {
    if (g_arguments.testHooks || !g_main) {
        return;
    }
    SetPreference(L"TreeWidth", static_cast<DWORD>(g_treeWidth));
    SetPreference(L"ListHeight", static_cast<DWORD>(g_listHeight));
    SetPreference(L"ListWidth", static_cast<DWORD>(g_listWidth));
    WINDOWPLACEMENT place = {sizeof(place)};
    if (GetWindowPlacement(g_main, &place)) {
        const RECT& r = place.rcNormalPosition;
        SetTextPreference(L"WindowPlace", std::to_wstring(r.left) + L"," + std::to_wstring(r.top) + L"," +
                                              std::to_wstring(r.right) + L"," + std::to_wstring(r.bottom) + L"," +
                                              (place.showCmd == SW_SHOWMAXIMIZED ? L"1" : L"0"));
    }
}

// the folder tree shown or hidden as View > Folder List says
void ShowFolderPane() {
    ShowWindow(g_mailbox.Tree(), g_folderList ? SW_SHOW : SW_HIDE);
}

void LoadPanes() {
    g_folderList = GetPreference(L"FolderList", 1) != 0;
    ShowFolderPane();
    UpdateFolderListButton();
    g_layoutMode = static_cast<PeLayoutMode>(std::min<DWORD>(GetPreference(L"Layout", PE_LAYOUT_MODE_AUTOMATIC), PE_LAYOUT_MODE_COLUMNS));
    if (g_arguments.testHooks) {
        return;
    }
    g_treeWidth = static_cast<int>(std::clamp<DWORD>(GetPreference(L"TreeWidth", 200), 80, 2000));
    g_listHeight = static_cast<int>(std::clamp<DWORD>(GetPreference(L"ListHeight", 260), 60, 2000));
    g_listWidth = static_cast<int>(std::clamp<DWORD>(GetPreference(L"ListWidth", 360), 280, 2000));
}

// the window where it was last time, on a screen that is still there; maximized again when it was (`show`)
void RestorePlace(HWND hwnd, int& show) {
    if (g_arguments.testHooks) {
        return;
    }
    std::wstring text = GetTextPreference(L"WindowPlace");
    int left = 0, top = 0, right = 0, bottom = 0, maximized = 0;
    if (swscanf_s(text.c_str(), L"%d,%d,%d,%d,%d", &left, &top, &right, &bottom, &maximized) != 5 || right - left < 200 ||
        bottom - top < 150) {
        return;
    }
    RECT place = {left, top, right, bottom};
    if (!MonitorFromRect(&place, MONITOR_DEFAULTTONULL)) {
        return;
    }
    WINDOWPLACEMENT saved = {sizeof(saved)};
    GetWindowPlacement(hwnd, &saved);
    saved.rcNormalPosition = place;
    saved.showCmd = SW_HIDE;
    SetWindowPlacement(hwnd, &saved);
    if (maximized && (show == SW_SHOWNORMAL || show == SW_SHOWDEFAULT)) {
        show = SW_SHOWMAXIMIZED;
    }
}

// Automatic turned to Columns: the status bar says how to change it, the first time (not in the UI test)
void ColumnsNote() {
    if (g_arguments.testHooks || GetPreference(L"ColumnsNoteShown", 0) != 0) {
        return;
    }
    SetPreference(L"ColumnsNoteShown", 1);
    SetStatus(core::T(PE_TEXT_UI_COLUMNS_NOTE));
}

// View > Layout or Options: what the user chose, kept, and the window laid out for it
void SetLayoutMode(PeLayoutMode mode) {
    g_layoutMode = mode;
    SetPreference(L"Layout", static_cast<DWORD>(mode));
    Layout();
}

// View > Folder List on or off: the tree beside the messages, or hidden with the keyboard moved to the list; kept for
// the next start
void SetFolderList(bool on) {
    g_folderList = on;
    SetPreference(L"FolderList", on ? 1 : 0);
    if (!on && GetFocus() == g_mailbox.Tree()) {
        SetFocus(g_mailbox.List());
    }
    ShowFolderPane();
    UpdateFolderListButton();
    Layout();
}

void CreateChildren(HWND hwnd) {
    CreateToolbar(hwnd);
    // tips: the whole text of a pane that is cut short (a long subject in the outgoing pane)
    g_status = CreateWindowExW(0, STATUSCLASSNAMEW, nullptr, WS_CHILD | WS_VISIBLE | SBARS_TOOLTIPS, 0, 0, 0, 0, hwnd, nullptr,
                               GetModuleHandleW(nullptr), nullptr);
    g_undoSend = CreateWindowExW(0, L"BUTTON", core::T(PE_TEXT_UI_UNDO_BUTTON).c_str(), WS_CHILD | BS_PUSHBUTTON, 0, 0, 0, 0, g_status,
                                 reinterpret_cast<HMENU>(static_cast<INT_PTR>(IDC_UNDO_SEND)), GetModuleHandleW(nullptr), nullptr);
    SendMessageW(g_undoSend, WM_SETFONT, SendMessageW(g_status, WM_GETFONT, 0, 0), FALSE);
    SetWindowSubclass(g_status, StatusProc, 0, 0);
    g_mailbox.Create(hwnd, g_core.get());
    // a click on an account's mark in the tree, the bar's button over the list
    g_mailbox.onStatusAction = [](int64_t account) { RunStatusAction(account); };
    LoadPanes();
    UpdateUnreadOnlyButton();
}

void AddAccount() {
    if (NewAccountDialog(g_main, g_core.get())) {
        g_mailbox.Reload();
        SyncAsked();
        SyncAll();
    }
}

void ShowAbout() {
    std::wstring text = std::wstring(L"Inbox Classic ") + APP_VERSION_W + L"\n" +
                        core::T(PE_TEXT_UI_ABOUT_CORE, {{"version", core::Version()}}) + L"\n\nPostal Systems OÜ";
    MessageBoxApp(g_main, text.c_str(), core::Plain(PE_TEXT_CMD_ABOUT).c_str(), MB_OK | MB_ICONINFORMATION);
}

void NewMessage(int64_t account) {
    account = account ? account : g_mailbox.CurrentAccount();
    if (!account) {
        MessageBoxApp(g_main, core::T(PE_TEXT_UI_ADD_ACCOUNT_FIRST).c_str(), kTitle, MB_OK | MB_ICONINFORMATION);
        return;
    }
    OpenCompose(g_main, g_core.get(), account, nullptr);
}

}  // namespace

void OpenMailto(const std::wstring& link, int64_t account) {
    OpenDraft(core::Draft(pe_mailto_draft(core::Narrow(link).c_str())), account);
}

void OpenDraft(core::Draft draft, int64_t account) {
    if (!draft) {
        return;
    }
    account = account ? account : g_mailbox.CurrentAccount();
    if (!account) {
        MessageBoxApp(g_main, core::T(PE_TEXT_UI_ADD_ACCOUNT_FIRST_LINK).c_str(), kTitle, MB_OK | MB_ICONINFORMATION);
        return;
    }
    OpenCompose(g_main, g_core.get(), account, pe_draft_info(draft.get()));
}

void SearchFor(const std::wstring& words) {
    ShowMain();
    g_mailbox.Search(words);
    ShowCounts();
}

namespace {

// the app preferences an import brought, by their shared names and as the core checked them, set as the menus and
// Options set them; one that counts after a restart (the language) asks to restart as Options does
void ApplySetupPrefs(HWND owner, const std::vector<SetupPref>& prefs) {
    bool restart = false;
    for (const SetupPref& pref : prefs) {
        const std::string& name = pref.name;
        bool on = pref.value == "1";
        if (pref.restart) {
            restart = ChooseLanguage(owner, core::Widen(pref.value)) || restart;
        } else if (name == "notify_new_mail") {
            SetNotify(on);
        } else if (name == "codes_in_notifications") {
            SetPreference(kCodesPreference, on ? 1 : 0);
            pe_set_codes_in_notifications(on);
        } else if (name == "group_by_conversation") {
            g_mailbox.SetGrouped(on);
        } else if (name == "conversation_order") {
            g_mailbox.SetNewestFirst(on);
        } else if (name == "hide_ignored") {
            g_mailbox.SetHideIgnored(on);
        } else if (name == "hide_read") {
            g_mailbox.SetUnreadOnly(on);
            UpdateUnreadOnlyButton();
        } else if (name == "folder_list") {
            SetFolderList(on);
        } else if (name == "list_pictures") {
            g_mailbox.SetListPictures(on);
        } else if (name == "layout") {
            SetLayoutMode(static_cast<PeLayoutMode>(std::atoi(pref.value.c_str())));
        } else if (name == "appearance") {
            SetAppearance(pe_appearance_from(static_cast<uint32_t>(std::atoi(pref.value.c_str()))));
        }
    }
    if (restart) {
        // as File > Exit, the messages being written asked first; started again once the window is gone
        g_restart = true;
        g_exiting = true;
        PostMessageW(g_main, WM_CLOSE, 0, 0);
    }
}

}  // namespace

void ImportRestorePoint(HWND owner, core::SetupFile file) {
    SetupImported imported = ImportSetupFile(owner, g_core.get(), std::move(file));
    if (imported.imported) {
        ApplySetupPrefs(owner, imported.prefs);
    }
}

void SayInStatusBar(const std::wstring& text) {
    SetStatus(text);
}

int64_t ImportSetup(HWND owner) {
    SetupImported imported = ImportSetupDialog(owner, g_core.get());
    if (!imported.imported) {
        return 0;
    }
    ApplySetupPrefs(owner, imported.prefs);
    return imported.accounts.empty() ? 0 : imported.accounts.front();
}

void WriteTo(const std::wstring& to) {
    int64_t account = g_mailbox.CurrentAccount();
    if (!account) {
        MessageBoxApp(g_main, core::T(PE_TEXT_UI_ADD_ACCOUNT_FIRST).c_str(), kTitle, MB_OK | MB_ICONINFORMATION);
        return;
    }
    std::string recipients = core::Narrow(to);
    PeDraftInfo draft = {};
    draft.to = recipients.c_str();
    OpenCompose(g_main, g_core.get(), account, &draft);
}

namespace {

// ---- one app for each mail store ----

// the window property that names the mail store a main window has open, so another start for it hands over to it
const wchar_t* kStoreProperty = L"InboxClassic.Store";
// WM_COPYDATA from another start: a mailto: link to write, or empty to show the window; a message file to open
constexpr ULONG_PTR kCopyMailto = 1;
constexpr ULONG_PTR kCopyFile = 2;
// with --test-hooks only: the selected messages dragged into a folder (its path), files dropped onto a tree item
// ("<item>|<path>|<path>..."); the result is what the message returns. kTestNotification: 1 when the heading of the
// last new mail notification since the last ask is the text (empty: none was shown), or its heading and text on two
// lines; it is then forgotten
constexpr ULONG_PTR kTestDragOut = 0x44524F55;
constexpr ULONG_PTR kTestDropFiles = 0x44524F50;
constexpr ULONG_PTR kTestNotification = 0x4E4F5445;
// with --test-hooks only: a link of the message shown followed as a click on it would be; 1 when it was the
// document's own (a card's)
constexpr ULONG_PTR kTestLink = 0x4C494E4B;
// with --test-hooks only: what the taskbar button's overlay shows (TrayBadge), plus 10 so a refused one is no 0
constexpr ULONG_PTR kTestBadge = 0x42414447;
// with --test-hooks only: the badge's partly covered pixels (TrayBadgeEdges), plus 10
constexpr ULONG_PTR kTestBadgeEdges = 0x42454447;
// with --test-hooks only: the badge at every scale written to the path given (TrayBadgeSheet), 11 when it was
constexpr ULONG_PTR kTestBadgeSheet = 0x42534854;
// with --test-hooks only: the mark of a row of the folder tree (Mailbox::TestTreeMark), and whether the tray icon
// carries the warning sign of an account that needs a sign-in (11) or not (10)
constexpr ULONG_PTR kTestTreeMark = 0x4D41524B;
// with --test-hooks only: what the middle of an empty message list says (Mailbox::TestEmptyList)
constexpr ULONG_PTR kTestEmptyList = 0x454D5054;
// with --test-hooks only: the bar of a first download over the list (Mailbox::TestDownloadBar)
constexpr ULONG_PTR kTestDownloadBar = 0x444C4241;
constexpr ULONG_PTR kTestTrayAttention = 0x41545454;
// with --test-hooks only: 11 when the last message opened came from the store (downloaded ahead), 10 when not
constexpr ULONG_PTR kTestFromStore = 0x53544F52;
// with --test-hooks only: the inspector in front, as InspectorTest answers the text
constexpr ULONG_PTR kTestInspector = 0x494E5350;
// with --test-hooks only: the picture of the list's row of the message whose subject is the text (TestRowPicture)
constexpr ULONG_PTR kTestRowPicture = 0x50494354;
// with --test-hooks only: a field of a row, the count beside a conversation's row or the reactions' badge after its
// subject (TestRowField)
constexpr ULONG_PTR kTestRowField = 0x544C424C;
// with --test-hooks only: where the list's top row starts, and whether its header is shown (TestListTop)
constexpr ULONG_PTR kTestListTop = 0x4C544F50;
// with --test-hooks only: whether a control's words fit it, measured here in the font it has (the UI test's own process
// can not draw with a font this one made): "<window> <flags>", the flags 1 a button, 2 with a box, 4 its
// words wrap, 8 a static that breaks a long word (SS_EDITCONTROL), 16 measured as the static wraps or cuts its words
// itself; 11 when they fit, 10 when not
constexpr ULONG_PTR kTestFits = 0x46495453;
bool TestFits(const std::wstring& ask);
// with --test-hooks only: the compose windows gone as a crash takes them, and opened again (TestAbandonCompose); how
// many are open after, plus 10
constexpr ULONG_PTR kTestCrashCompose = 0x43524153;
// with --test-hooks only: the reading pane's zoom in percent (View > Text Size), plus 10
constexpr ULONG_PTR kTestTextZoom = 0x5A4F4F4D;
// with --test-hooks only: the reading pane's look at the parts' frames of the message shown (Preview::TestFrames)
constexpr ULONG_PTR kTestFrames = 0x46524D53;
// with --test-hooks only: the reading pane's stack, what it shows and a click on it (ConversationStack::Test)
constexpr ULONG_PTR kTestStack = 0x5354434B;
// with --test-hooks only: the places the last Find in This Message of the reading pane found, plus 10 (9 before it
// answered, 8 when it can not find)
constexpr ULONG_PTR kTestFound = 0x464F554E;
// with --test-hooks only: 1 when the reading pane shows a message whose subject is the text (when empty: the message of
// the selected row), its document loaded, else 0
constexpr ULONG_PTR kTestShown = 0x53484F57;
// with --test-hooks only: the requests to the internet of the message shown, plus 10
constexpr ULONG_PTR kTestRemoteRequests = 0x4E455452;
// with --test-hooks only: whether the last folder clicked was highlighted before its list was read
// (Mailbox::TestListOrder)
constexpr ULONG_PTR kTestListOrder = 0x4C4F5244;
// with --test-hooks only: the list of a folder clicked held unread ("1"), to see it waiting, or let go ("0")
constexpr ULONG_PTR kTestHoldList = 0x484F4C44;
// with --test-hooks only: the reading pane's look at the previews of the message shown (Preview::TestPreviews, the
// text its query; "window:" before it for the first message window's)
constexpr ULONG_PTR kTestPreviews = 0x50565753;
// with --test-hooks only: PDF previews off as after a PDF file ended the app (pe_pdf_previews_crashed_for_tests)
constexpr ULONG_PTR kTestPdfCrashed = 0x50444643;
// with --test-hooks only: a request of the deep test's driver (Mailbox::TestDeep, scripts/deep-driver.ps1)
constexpr ULONG_PTR kTestDeep = 0x44454550;
// with --test-hooks only: the newest Print window's look at its page (TestPrint, the text to find in it)
constexpr ULONG_PTR kTestPrint = 0x50524E54;
// with --test-hooks only: the second computer of settings sync (TestSyncSecond, its request the text)
constexpr ULONG_PTR kTestSyncSecond = 0x53594E43;
// with --test-hooks only: the look, 11 when the app is drawn dark, 10 when light; with the text "refresh" the colors
// read again first, as Windows' WM_SETTINGCHANGE has them read (reg.exe changing the app mode sends none)
constexpr ULONG_PTR kTestLook = 0x4C4F4F4B;
// the link it handed over, opened once WM_COPYDATA returned
constexpr UINT WM_OPEN_MAILTO = WM_APP + 61;
std::wstring g_pendingMailto;
// the message file it handed over, likewise
constexpr UINT WM_OPEN_FILE = WM_APP + 62;
std::wstring g_pendingFile;

// a message file in a message window, or why it can not be shown
void OpenFileWindow(const std::wstring& path) {
    OpenMessageFileOrSay(g_main, g_main, g_core.get(), &g_mailbox, path);
}

HANDLE StoreTag() {
    std::wstring store = g_arguments.store.empty() ? StorePath() : g_arguments.store;
    CharLowerBuffW(store.data(), static_cast<DWORD>(store.size()));
    return reinterpret_cast<HANDLE>(static_cast<uintptr_t>(std::hash<std::wstring>{}(store) | 1));
}

// the main window of another start of the app with the same mail store, nullptr when there is none
HWND RunningWindow() {
    struct Search {
        HANDLE tag;
        HWND found = nullptr;
    } search{StoreTag()};
    EnumWindows(
        [](HWND hwnd, LPARAM param) -> BOOL {
            auto* search = reinterpret_cast<Search*>(param);
            wchar_t name[64] = L"";
            GetClassNameW(hwnd, name, 64);
            if (wcscmp(name, kMainClass) == 0 && GetPropW(hwnd, kStoreProperty) == search->tag) {
                search->found = hwnd;
                return FALSE;
            }
            return TRUE;
        },
        reinterpret_cast<LPARAM>(&search));
    return search.found;
}

// hands what this start was for to the one already running: true when there is one
bool HandOver() {
    HWND running = RunningWindow();
    if (!running) {
        return false;
    }
    DWORD process = 0;
    GetWindowThreadProcessId(running, &process);
    AllowSetForegroundWindow(process);
    const std::wstring& handed = g_arguments.file.empty() ? g_arguments.mailto : g_arguments.file;
    COPYDATASTRUCT data = {g_arguments.file.empty() ? kCopyMailto : kCopyFile, static_cast<DWORD>(handed.size() * sizeof(wchar_t)),
                           const_cast<wchar_t*>(handed.c_str())};
    SendMessageTimeoutW(running, WM_COPYDATA, 0, reinterpret_cast<LPARAM>(&data), SMTO_ABORTIFHUNG, 5000, nullptr);
    return true;
}

void Reply(PeDraftKind kind) {
    // made off the window thread: the compose window opens once it is
    bool started = g_mailbox.DraftOfShown(kind, [](core::Draft draft, int64_t account) {
        if (!draft) {
            MessageBoxApp(g_main, core::T(PE_TEXT_UI_NOT_DOWNLOADED).c_str(), kTitle, MB_OK | MB_ICONINFORMATION);
            return;
        }
        OpenCompose(g_main, g_core.get(), account, pe_draft_info(draft.get()));
    });
    if (!started) {
        MessageBoxApp(g_main, core::T(PE_TEXT_UI_SELECT_MESSAGE_FIRST).c_str(), kTitle, MB_OK | MB_ICONINFORMATION);
    }
}

void OnCommand(WORD id, WORD code) {
    // a command of the menus, toolbar or keys that acts on the list of the folder chosen or its selection: run once
    // that list is drawn, if it waits for it. The Flag submenu's colours and Clear Flag too
    bool flagColor = id > IDM_FLAG_COLOR && id <= IDM_FLAG_CLEAR;
    if ((CommandActsOnList(id) || flagColor) && g_mailbox.DeferCommand(id, code)) {
        return;
    }
    // a colour of the Flag submenu, or Clear Flag
    if (flagColor) {
        g_mailbox.FlagColor(id == IDM_FLAG_CLEAR ? 0 : id - IDM_FLAG_COLOR);
        return;
    }
    switch (id) {
    case IDC_TOOLBAR_MORE:
        if (code == STN_CLICKED) {
            ShowHiddenButtons();
        }
        return;
    case IDM_FIND:
        g_mailbox.FocusFind();
        return;
    case IDM_SAVE_AS:
        // several: into a folder, each named after its subject
        if (g_mailbox.SelectedCount() > 1) {
            g_mailbox.SaveSelectedInto(g_main);
        } else {
            g_mailbox.SaveShownAs(g_main);
        }
        return;
    case IDM_PRINT:
        g_mailbox.PrintShown();
        return;
    case IDM_PRINT_CONVERSATION:
        g_mailbox.PrintConversation();
        return;
    case IDM_PROPERTIES:
        g_mailbox.ShowProperties(g_main);
        return;
    case IDM_VIEW_SOURCE:
        g_mailbox.ShowSource(g_main);
        return;
    case IDM_INSPECT_MESSAGE:
        g_mailbox.InspectShown(g_main);
        return;
    case IDM_COPY_BODYSTRUCTURE:
        g_mailbox.CopyShownBodyStructure(g_main);
        return;
    case IDM_COPY_MESSAGE_LOCATION:
        g_mailbox.CopyShownLocation(g_main);
        return;
    case IDM_DOWNLOAD_AGAIN:
        g_mailbox.DownloadShownAgain(g_main);
        return;
    case IDM_AI_AGENTS:
        AgentsDialog(g_main, g_core.get());
        return;
    case IDM_IMPORT:
        g_mailbox.Import(g_main);
        return;
    case IDM_OUTBOX:
        OutboxDialog(g_main, g_core.get());
        ShowOutbox();
        return;
    case IDM_ADDRESS_BOOK:
        OpenAddressBook(g_core.get());
        return;
    case IDM_ADD_SENDER_TO_BOOK:
        g_mailbox.AddSenderToBook(g_main);
        return;
    case IDM_MESSAGE_RULES:
        MessageRulesDialog(g_main, g_core.get());
        return;
    case IDM_ENCRYPTION_KEYS:
        EncryptionKeysDialog(g_main, g_core.get());
        // a key verified, imported or removed there: the message shown says so at once, not only when opened again
        g_mailbox.ReopenShown();
        return;
    case IDM_CREATE_RULE_FROM_MESSAGE:
        g_mailbox.CreateRuleFromShown(g_main);
        return;
    case IDM_IMPORT_ADDRESS_BOOK:
    case IDM_EXPORT_ADDRESS_BOOK:
        if (std::wstring said = id == IDM_IMPORT_ADDRESS_BOOK ? ImportAddressBook(g_main, g_core.get()) : ExportAddressBook(g_main, g_core.get());
            !said.empty()) {
            SetStatus(said);
        }
        return;
    case IDM_EXPORT_SETUP:
        ExportSetupDialog(g_main, g_core.get());
        return;
    case IDM_IMPORT_SETUP:
        ImportSetup(g_main);
        return;
    case IDCANCEL:
        // Esc: the search goes first
        if (g_mailbox.ClearFind()) {
            ShowCounts();
        }
        return;
    case IDM_NEW_MAIL:
        NewMessage();
        return;
    case IDM_REPLY:
        Reply(PE_DRAFT_KIND_REPLY);
        return;
    case IDM_REPLY_ALL:
        Reply(PE_DRAFT_KIND_REPLY_ALL);
        return;
    case IDM_FORWARD:
        // several: one new message with them attached
        if (g_mailbox.SelectedCount() > 1) {
            g_mailbox.ForwardSelected();
        } else {
            Reply(PE_DRAFT_KIND_FORWARD);
        }
        return;
    case IDM_NEW_ACCOUNT:
        AddAccount();
        return;
    case IDM_EXIT:
        // the messages being written may ask first (WM_CLOSE)
        g_exiting = true;
        PostMessageW(g_main, WM_CLOSE, 0, 0);
        return;
    case IDM_OPEN:
        ShowMain();
        return;
    case IDM_DEFAULT_APP:
        MakeDefaultMailApp(g_main);
        return;
    case IDC_UNSUBSCRIBE:
    case IDM_UNSUBSCRIBE: {
        if (id == IDC_UNSUBSCRIBE && code != BN_CLICKED) {
            return;
        }
        core::Draft draft;
        if (std::wstring said = g_mailbox.Unsubscribe(draft); !said.empty()) {
            SetStatus(said);
        }
        // from the account of the message, whatever the folder shown is (a search of every folder, All Inboxes)
        OpenDraft(std::move(draft), g_mailbox.ShownAccount());
        return;
    }
    case IDM_NOTIFY:
        SetNotify(!g_notify);
        return;
    case IDM_OPTIONS: {
        WindowOptions shown;
        shown.notify = g_notify;
        shown.codes = pe_codes_in_notifications();
        shown.threads = g_mailbox.Grouped();
        shown.newestFirst = ConversationNewestFirst();
        shown.layout = static_cast<int>(g_layoutMode);
        shown.listPictures = g_mailbox.ListPicturesShown();
        shown.previews = pe_show_previews(g_core.get());
        shown.pdfPreviews = pe_pdf_previews(g_core.get());
        shown.darkMessages = pe_dark_messages(g_core.get());
        shown.appearance = static_cast<int>(pe_appearance_from(GetPreference(kAppearancePreference, PE_APPEARANCE_SYSTEM)));
        // OK and Apply: the main window follows at once, with Options still open after Apply
        bool restart = OptionsDialog(g_main, g_core.get(), shown, [](const WindowOptions& set) {
            g_mailbox.SetListPictures(set.listPictures);
            if (set.layout != static_cast<int>(g_layoutMode)) {
                SetLayoutMode(static_cast<PeLayoutMode>(set.layout));
            }
            SetNotify(set.notify);
            SetPreference(kCodesPreference, set.codes ? 1 : 0);
            pe_set_codes_in_notifications(set.codes);
            g_mailbox.SetGrouped(set.threads);
            g_mailbox.SetNewestFirst(set.newestFirst);
            SetAppearance(pe_appearance_from(static_cast<uint32_t>(set.appearance)));
            // the messages shown with or without the previews of their files, on a dark background or not
            if (set.previews != pe_show_previews(g_core.get()) || set.pdfPreviews != pe_pdf_previews(g_core.get()) ||
                set.darkMessages != pe_dark_messages(g_core.get())) {
                pe_set_show_previews(g_core.get(), set.previews);
                pe_set_pdf_previews(g_core.get(), set.pdfPreviews);
                pe_set_dark_messages(g_core.get(), set.darkMessages);
                // one after the other, the main window's first
                std::vector<Reader*> readers = MessageWindowReaders();
                readers.insert(readers.begin(), g_mailbox.MessageReader());
                Reader::Rebuild(std::move(readers));
            }
        });
        if (restart) {
            // as File > Exit, the messages being written asked first; started again once the window is gone
            g_restart = true;
            g_exiting = true;
            PostMessageW(g_main, WM_CLOSE, 0, 0);
        }
        return;
    }
    case IDM_SYNC:
        SyncAsked();
        SyncAll();
        return;
    case IDM_SIGN_IN_AGAIN:
        // the account of the row chosen, or the bar's on a list of every account, while it needs a sign-in
        if (int64_t account = g_mailbox.SignInAccount(); CanSignInAgain(g_core.get(), account)) {
            SignInAgain(account);
        }
        return;
    case IDM_SELECT_ALL:
        if (HWND edit = FocusedEdit()) {
            SendMessageW(edit, EM_SETSEL, 0, -1);
        } else {
            g_mailbox.SelectAll();
        }
        return;
    case IDM_UNDO:
        if (HWND edit = FocusedEdit()) {
            SendMessageW(edit, WM_UNDO, 0, 0);
        } else if (pe_undo_is_send(g_core.get())) {
            // the last thing done was sending a message that still waits
            UndoSend();
        } else {
            g_mailbox.Undo();
        }
        return;
    case IDC_UNDO_SEND:
        UndoSend();
        return;
    case IDM_MARK_READ:
        g_mailbox.MarkSelected(true);
        return;
    case IDM_MARK_UNREAD:
        g_mailbox.MarkSelected(false);
        return;
    case IDM_MARK_ALL_READ:
        g_mailbox.MarkAllRead();
        return;
    case IDM_JUNK:
    case IDM_NOT_JUNK:
        g_mailbox.MarkJunk(id == IDM_JUNK);
        return;
    case IDM_DELETE:
        g_mailbox.DeleteSelected();
        return;
    case IDM_ARCHIVE:
        g_mailbox.ArchiveSelected();
        return;
    case IDM_MOVE:
    case IDM_COPY:
        g_mailbox.MoveSelected(g_main, id == IDM_COPY);
        return;
    case IDM_FLAG:
        g_mailbox.FlagSelected();
        return;
    case IDM_ACCOUNTS:
        if (AccountsDialog(g_main, g_core.get())) {
            g_mailbox.Reload();
            SyncAll();
        }
        return;
    case IDM_ACCOUNT_SYNC:
        // the account row's menu: that account alone
        if (int64_t account = g_mailbox.SelectedAccount()) {
            pe_sync(g_core.get(), account);
        }
        return;
    case IDM_ACCOUNT_MARK_ALL_READ:
        if (int64_t account = g_mailbox.SelectedAccount()) {
            g_mailbox.MarkAccountRead(account);
        }
        return;
    case IDM_ACCOUNT_PROPERTIES:
        if (int64_t account = g_mailbox.PropertiesAccount(); account && AccountPropertiesDialog(g_main, g_core.get(), account)) {
            // its new name in the tree, and in the folder bar while its row is selected
            g_mailbox.Reload();
            ShowFolderName();
            pe_sync(g_core.get(), account);
        }
        return;
    case IDM_ACCOUNT_MOVE_UP:
    case IDM_ACCOUNT_MOVE_DOWN:
        // the account of the selected row a place up or down, its row still selected
        g_mailbox.MoveAccount(id == IDM_ACCOUNT_MOVE_UP ? -1 : 1);
        return;
    case IDM_NEW_FOLDER:
        g_mailbox.NewFolder(g_main);
        return;
    case IDM_RENAME_FOLDER:
        g_mailbox.RenameFolder(g_main);
        return;
    case IDM_DELETE_FOLDER:
        g_mailbox.DeleteFolder(g_main);
        return;
    case IDM_EMPTY_FOLDER:
        g_mailbox.EmptyFolder(g_main);
        return;
    case IDM_PICTURES:
        g_mailbox.LoadPictures();
        return;
    case IDM_NEXT_MESSAGE:
    case IDM_PREVIOUS_MESSAGE:
        g_mailbox.SelectNeighbour(id == IDM_NEXT_MESSAGE);
        return;
    case IDM_NEXT_UNREAD:
        g_mailbox.NextUnread(g_main);
        return;
    case IDM_GO_TO_FOLDER:
        g_mailbox.GoToFolder(g_main);
        return;
    case IDM_NEXT_IN_CONVERSATION:
    case IDM_PREVIOUS_IN_CONVERSATION:
    case IDM_OPEN_ALL_MESSAGES:
    case IDM_FOLD_ALL_MESSAGES:
        g_mailbox.ConversationCommand(id);
        return;
    case IDM_WATCH_CONVERSATION:
        g_mailbox.MarkConversations(PE_ACTION_WATCH);
        return;
    case IDM_IGNORE_CONVERSATION:
        g_mailbox.MarkConversations(PE_ACTION_IGNORE);
        return;
    case IDM_HIDE_IGNORED:
        g_mailbox.SetHideIgnored(!g_mailbox.HideIgnored());
        return;
    case IDM_HIDE_READ:
        g_mailbox.SetUnreadOnly(!g_mailbox.UnreadOnly());
        UpdateUnreadOnlyButton();
        return;
    case IDM_FOLDER_LIST:
        SetFolderList(!g_folderList);
        return;
    case IDM_LAYOUT_AUTOMATIC:
    case IDM_LAYOUT_CLASSIC:
    case IDM_LAYOUT_COLUMNS:
        SetLayoutMode(static_cast<PeLayoutMode>(id - IDM_LAYOUT_AUTOMATIC));
        return;
    case IDM_TEXT_SIZE_LARGEST:
    case IDM_TEXT_SIZE_LARGER:
    case IDM_TEXT_SIZE_MEDIUM:
    case IDM_TEXT_SIZE_SMALLER:
    case IDM_TEXT_SIZE_SMALLEST:
        if (pe_set_text_size(g_core.get(), id - IDM_TEXT_SIZE_LARGEST)) {
            webview::SetTextZoom(pe_text_zoom(g_core.get()));
        }
        return;
    case IDM_SORT_DATE:
    case IDM_SORT_FROM:
    case IDM_SORT_SUBJECT:
    case IDM_SORT_SIZE:
        g_mailbox.SortBy(SortFieldOfItem(id));
        return;
    case IDM_SORT_ASCENDING:
    case IDM_SORT_DESCENDING:
        g_mailbox.SetAscending(id == IDM_SORT_ASCENDING);
        return;
    case IDM_FIND_IN_MESSAGE:
        // F3 again finds the next place; the menu asks for the words
        g_mailbox.FindInMessage(g_main, code == 1);
        return;
    case IDM_ABOUT:
        ShowAbout();
        return;
    case IDM_CHECK_FOR_UPDATES:
        CheckForUpdates(g_core.get(), true);
        return;
    case IDM_HELP:
        OpenHelp();
        return;
    case IDC_TREE:
        ShowCounts();
        ShowFolderName();
        return;
    case IDC_LIST:
        // the list's selection taken, or what an action on messages did
        if (code == kSaid) {
            SetStatus(g_mailbox.Said());
        }
        OnSelectionTaken();
        return;
    }
    g_mailbox.OnCommand(id, code);
}

// the events still queued when the core is closed are dropped
void DropQueuedEvents() {
    MSG msg;
    while (PeekMessageW(&msg, g_main, WM_CORE_EVENT, WM_CORE_EVENT, PM_REMOVE)) {
        delete reinterpret_cast<UiEvent*>(msg.lParam);
    }
}

LRESULT CALLBACK MainProc(HWND hwnd, UINT message, WPARAM wParam, LPARAM lParam) {
    int64_t noteFolder = 0;
    uint64_t noteUid = 0;
    int64_t noteAccount = 0;
    switch (TrayMessage(hwnd, message, wParam, lParam, noteFolder, noteUid, noteAccount)) {
    case TrayAction::None:
        break;
    case TrayAction::Handled:
        return 0;
    case TrayAction::Open:
        ShowMain();
        g_mailbox.ShowMessage(noteFolder, noteUid);
        return 0;
    case TrayAction::Menu:
        TrayMenu();
        return 0;
    case TrayAction::Account:
        // a notification about an account's sign-in: the window, then the account's dialog
        ShowMain();
        Prompt(noteAccount);
        return 0;
    case TrayAction::Update:
        // a notification about a new version: the window, then the version's dialog
        ShowMain();
        ShowUpdate(g_main);
        return 0;
    }
    switch (message) {
    case WM_CREATE:
        g_main = hwnd;
        SetScaleWindow(hwnd);
        if (!OpenCore(hwnd)) {
            std::wstring why = core::T(g_arguments.certificate.empty() ? PE_TEXT_UI_STORE_NOT_OPENED : PE_TEXT_UI_STORE_OR_CERT_NOT_OPENED);
            MessageBoxApp(hwnd, why.c_str(), kTitle, MB_OK | MB_ICONERROR);
            return -1;
        }
        CreateChildren(hwnd);
        // what waits from the last run
        ShowOutbox();
        SetTimer(hwnd, TIMER_SYNC, kSyncInterval, nullptr);
        CheckForUpdatesWhenDue();
        TrayCreate(hwnd);
        TrayCount(hwnd, pe_inbox_unread(g_core.get()));
        // another start of the app for this mail store hands over to this one
        SetPropW(hwnd, kStoreProperty, StoreTag());
        return 0;
    case WM_COPYDATA: {
        auto* data = reinterpret_cast<const COPYDATASTRUCT*>(lParam);
        if (g_arguments.testHooks && data->dwData == kTestListOrder) {
            return g_mailbox.TestListOrder();
        }
        if (g_arguments.testHooks && data->dwData == kTestHoldList && data->cbData >= sizeof(wchar_t)) {
            g_mailbox.TestHoldList(*static_cast<const wchar_t*>(data->lpData) == L'1');
            return 1;
        }
        if (g_arguments.testHooks && data->dwData == kTestPreviews && data->cbData % sizeof(wchar_t) == 0) {
            std::wstring query(static_cast<const wchar_t*>(data->lpData), data->cbData / sizeof(wchar_t));
            if (query.starts_with(L"window:")) {
                return static_cast<LRESULT>(MessageWindowTestPreviews(query.substr(7)));
            }
            return static_cast<LRESULT>(g_mailbox.TestPreviews(query));
        }
        if (g_arguments.testHooks && data->dwData == kTestPrint && data->cbData % sizeof(wchar_t) == 0) {
            return static_cast<LRESULT>(TestPrint(std::wstring(static_cast<const wchar_t*>(data->lpData), data->cbData / sizeof(wchar_t))));
        }
        if (g_arguments.testHooks && data->dwData == kTestSyncSecond && data->cbData % sizeof(wchar_t) == 0) {
            return TestSyncSecond(g_core.get(), std::wstring(static_cast<const wchar_t*>(data->lpData), data->cbData / sizeof(wchar_t)));
        }
        if (g_arguments.testHooks && data->dwData == kTestPdfCrashed) {
            return pe_pdf_previews_crashed_for_tests(g_core.get()) ? 1 : 0;
        }
        if (g_arguments.testHooks && data->dwData == kTestInspector && data->cbData % sizeof(wchar_t) == 0) {
            return InspectorTest(std::wstring(static_cast<const wchar_t*>(data->lpData), data->cbData / sizeof(wchar_t)));
        }
        if (g_arguments.testHooks && data->dwData == kTestFromStore) {
            return pe_last_open_from_store(g_core.get()) ? 11 : 10;
        }
        if (g_arguments.testHooks && data->dwData == kTestBadge) {
            return static_cast<LRESULT>(TrayBadge() + 10);
        }
        if (g_arguments.testHooks && data->dwData == kTestBadgeEdges) {
            return static_cast<LRESULT>(TrayBadgeEdges() + 10);
        }
        if (g_arguments.testHooks && data->dwData == kTestBadgeSheet && data->cbData % sizeof(wchar_t) == 0) {
            return TrayBadgeSheet(std::wstring(static_cast<const wchar_t*>(data->lpData), data->cbData / sizeof(wchar_t))) ? 11 : 10;
        }
        if (g_arguments.testHooks && data->dwData == kTestDownloadBar) {
            return g_mailbox.TestDownloadBar();
        }
        if (g_arguments.testHooks && data->dwData == kTestEmptyList && data->cbData % sizeof(wchar_t) == 0) {
            return g_mailbox.TestEmptyList(std::wstring(static_cast<const wchar_t*>(data->lpData), data->cbData / sizeof(wchar_t)));
        }
        if (g_arguments.testHooks && data->dwData == kTestTreeMark && data->cbData % sizeof(wchar_t) == 0) {
            return g_mailbox.TestTreeMark(std::wstring(static_cast<const wchar_t*>(data->lpData), data->cbData / sizeof(wchar_t)));
        }
        if (g_arguments.testHooks && data->dwData == kTestTrayAttention) {
            return TrayAttentionShown() ? 11 : 10;
        }
        if (g_arguments.testHooks && data->dwData == kTestLink && data->cbData % sizeof(wchar_t) == 0) {
            std::wstring uri(static_cast<const wchar_t*>(data->lpData), data->cbData / sizeof(wchar_t));
            return g_mailbox.TestLink(uri) ? 1 : 0;
        }
        if (g_arguments.testHooks && data->dwData == kTestFits && data->cbData % sizeof(wchar_t) == 0) {
            return TestFits(std::wstring(static_cast<const wchar_t*>(data->lpData), data->cbData / sizeof(wchar_t))) ? 11 : 10;
        }
        if (g_arguments.testHooks && data->dwData == kTestLook && data->cbData % sizeof(wchar_t) == 0) {
            if (std::wstring(static_cast<const wchar_t*>(data->lpData), data->cbData / sizeof(wchar_t)) == L"refresh") {
                look::Refresh();
            }
            return look::Dark() ? 11 : 10;
        }
        if (g_arguments.testHooks && data->dwData == kTestListTop) {
            return g_mailbox.TestListTop();
        }
        if (g_arguments.testHooks && data->dwData == kTestFrames) {
            return static_cast<LRESULT>(g_mailbox.TestFrames());
        }
        if (g_arguments.testHooks && data->dwData == kTestStack && data->cbData % sizeof(wchar_t) == 0) {
            std::wstring ask(static_cast<const wchar_t*>(data->lpData), data->cbData / sizeof(wchar_t));
            return static_cast<LRESULT>(g_mailbox.TestStack(ask));
        }
        if (g_arguments.testHooks && data->dwData == kTestFound) {
            return static_cast<LRESULT>(g_mailbox.TestFound() + 10);
        }
        if (g_arguments.testHooks && data->dwData == kTestDeep && data->cbData % sizeof(wchar_t) == 0) {
            return g_mailbox.TestDeep(std::wstring(static_cast<const wchar_t*>(data->lpData), data->cbData / sizeof(wchar_t)));
        }
        if (g_arguments.testHooks && data->dwData == kTestShown && data->cbData % sizeof(wchar_t) == 0) {
            return g_mailbox.TestShown(std::wstring(static_cast<const wchar_t*>(data->lpData), data->cbData / sizeof(wchar_t)));
        }
        if (g_arguments.testHooks && data->dwData == kTestRemoteRequests) {
            return static_cast<LRESULT>(g_mailbox.TestRemoteRequests() + 10);
        }
        if (g_arguments.testHooks && data->dwData == kTestTextZoom) {
            return static_cast<LRESULT>(webview::TestTextZoom() + 10);
        }
        if (g_arguments.testHooks && data->dwData == kTestCrashCompose) {
            return static_cast<LRESULT>(TestAbandonCompose(hwnd, g_core.get()) + 10);
        }
        if (g_arguments.testHooks && data->dwData == kTestRowField && data->cbData % sizeof(wchar_t) == 0) {
            std::wstring text(static_cast<const wchar_t*>(data->lpData), data->cbData / sizeof(wchar_t));
            return g_mailbox.TestRowField(text);
        }
        if (g_arguments.testHooks && data->dwData == kTestRowPicture && data->cbData % sizeof(wchar_t) == 0) {
            std::wstring subject(static_cast<const wchar_t*>(data->lpData), data->cbData / sizeof(wchar_t));
            return g_mailbox.TestRowPicture(subject);
        }
        if (g_arguments.testHooks && data->dwData == kTestNotification && data->cbData % sizeof(wchar_t) == 0) {
            std::wstring text(static_cast<const wchar_t*>(data->lpData), data->cbData / sizeof(wchar_t));
            std::wstring heading = std::exchange(g_lastNotification, std::wstring());
            std::wstring words = std::exchange(g_lastNotificationText, std::wstring());
            return heading == text || (!heading.empty() && heading + L"\n" + words == text) ? 1 : 0;
        }
        if (g_arguments.testHooks && (data->dwData == kTestDragOut || data->dwData == kTestDropFiles) &&
            data->cbData % sizeof(wchar_t) == 0) {
            std::wstring text(static_cast<const wchar_t*>(data->lpData), data->cbData / sizeof(wchar_t));
            if (data->dwData == kTestDragOut) {
                return g_mailbox.TestDragOut(text);
            }
            std::vector<std::wstring> parts;
            for (size_t start = 0, bar; start <= text.size(); start = bar + 1) {
                bar = text.find(L'|', start);
                if (bar == std::wstring::npos) {
                    bar = text.size();
                }
                parts.push_back(text.substr(start, bar - start));
            }
            auto item = reinterpret_cast<HTREEITEM>(static_cast<INT_PTR>(_wtoi64(parts[0].c_str())));
            return g_mailbox.TestDropFiles(item, std::vector<std::wstring>(parts.begin() + 1, parts.end()));
        }
        if (data->dwData == kCopyFile && data->cbData > 0 && data->cbData % sizeof(wchar_t) == 0 &&
            data->cbData <= 32 * 1024 * sizeof(wchar_t)) {
            // opened after this message returns, as a link is; the main window stays where it is
            g_pendingFile.assign(static_cast<const wchar_t*>(data->lpData), data->cbData / sizeof(wchar_t));
            PostMessageW(hwnd, WM_OPEN_FILE, 0, 0);
            return TRUE;
        }
        if (data->dwData != kCopyMailto || data->cbData % sizeof(wchar_t) != 0 || data->cbData > 64 * 1024 * sizeof(wchar_t)) {
            return FALSE;
        }
        std::wstring link(static_cast<const wchar_t*>(data->lpData), data->cbData / sizeof(wchar_t));
        ShowMain();
        // after this message returns, so the other start is not kept waiting by the compose window
        if (!link.empty()) {
            g_pendingMailto = link;
            PostMessageW(hwnd, WM_OPEN_MAILTO, 0, 0);
        }
        return TRUE;
    }
    case WM_OPEN_MAILTO:
        OpenMailto(std::exchange(g_pendingMailto, {}));
        return 0;
    case WM_ACCOUNT_PROMPT:
        std::erase(g_promptsPosted, static_cast<int64_t>(wParam));
        Prompt(static_cast<int64_t>(wParam));
        return 0;
    case WM_OPEN_FILE:
        OpenFileWindow(std::exchange(g_pendingFile, {}));
        return 0;
    case WM_QUERYENDSESSION:
        // Windows is shutting down or signing out: the app ends with it
        g_exiting = true;
        return TRUE;
    case WM_SIZE:
        // minimized, the window has no width: fitting the toolbar to it would hide every button
        if (wParam != SIZE_MINIMIZED) {
            Layout();
        }
        return 0;
    case WM_SETCURSOR: {
        if (g_mailbox.OnSetCursor(reinterpret_cast<HWND>(wParam))) {
            return TRUE;
        }
        POINT point;
        GetCursorPos(&point);
        ScreenToClient(hwnd, &point);
        int splitter = reinterpret_cast<HWND>(wParam) == hwnd ? SplitterAt(point) : 0;
        if (splitter) {
            bool across = splitter == 1 || g_layout == PE_LAYOUT_COLUMNS;
            SetCursor(LoadCursorW(nullptr, across ? IDC_SIZEWE : IDC_SIZENS));
            return TRUE;
        }
        break;
    }
    case WM_LBUTTONDOWN: {
        POINT point = {static_cast<short>(LOWORD(lParam)), static_cast<short>(HIWORD(lParam))};
        g_dragging = SplitterAt(point);
        if (g_dragging) {
            SetCapture(hwnd);
        }
        return 0;
    }
    case WM_MOUSEMOVE:
        if (g_dragging) {
            DragSplitter({static_cast<short>(LOWORD(lParam)), static_cast<short>(HIWORD(lParam))});
        }
        return 0;
    case WM_LBUTTONUP:
    case WM_CAPTURECHANGED:
        if (g_dragging) {
            g_dragging = 0;
            if (message == WM_LBUTTONUP) {
                ReleaseCapture();
            }
            SavePanes();
        }
        return 0;
    case WM_DPICHANGED: {
        const RECT* suggested = reinterpret_cast<const RECT*>(lParam);
        SetWindowPos(hwnd, nullptr, suggested->left, suggested->top, suggested->right - suggested->left,
                     suggested->bottom - suggested->top, SWP_NOZORDER | SWP_NOACTIVATE);
        return 0;
    }
    case WM_INITMENUPOPUP:
        // a list waiting to be read stays waiting: its menus are for nothing selected
        UpdateMenu(reinterpret_cast<HMENU>(wParam));
        break;
    case WM_CONTEXTMENU:
        // the menu key or Shift+F10 in the message list (a right click comes as NM_RCLICK)
        if (reinterpret_cast<HWND>(wParam) == g_mailbox.List()) {
            g_mailbox.MessageMenu({GET_X_LPARAM(lParam), GET_Y_LPARAM(lParam)});
            return 0;
        }
        break;
    case WM_NOTIFY: {
        auto* header = reinterpret_cast<NMHDR*>(lParam);
        if (header->hwndFrom == g_toolbar && header->code == TBN_DROPDOWN) {
            AccountMenu(reinterpret_cast<NMTOOLBARW*>(lParam));
            return TBDDRET_DEFAULT;
        }
        LRESULT result = 0;
        if (g_mailbox.OnNotify(header, result)) {
            return result;
        }
        break;
    }
    case WM_COMMAND:
        OnCommand(LOWORD(wParam), HIWORD(wParam));
        return 0;
    case WM_TIMER:
        if (wParam == TIMER_SYNC) {
            SyncAll(true);
            CheckForUpdatesWhenDue();
        } else if (wParam == TIMER_SEND_WAITING) {
            ShowOutbox();
        } else {
            g_mailbox.OnTimer(wParam);
            // a reload or a search changes the counts
            ShowCounts();
        }
        return 0;
    case WM_FILES_DONE:
        g_mailbox.FilesDone(lParam);
        return 0;
    case WM_IMPORT_DROPPED:
        g_mailbox.ImportDropped(wParam, lParam);
        return 0;
    case WM_CORE_EVENT: {
        std::unique_ptr<UiEvent> event(reinterpret_cast<UiEvent*>(lParam));
        OnEvent(*event);
        return 0;
    }
    case WM_DRAWITEM: {
        const auto& item = *reinterpret_cast<const DRAWITEMSTRUCT*>(lParam);
        if (item.hwndItem == g_chevron) {
            DrawChevron(item);
            return TRUE;
        }
        if (g_mailbox.OnDrawItem(item)) {
            return TRUE;
        }
        break;
    }
    case WM_CTLCOLORSTATIC:
        if (LRESULT brush = 0; g_mailbox.OnCtlColor(reinterpret_cast<HWND>(lParam), reinterpret_cast<HDC>(wParam), brush)) {
            return brush;
        }
        return ButtonFaceColor(reinterpret_cast<HDC>(wParam));
    case WM_CLOSE:
        SavePanes();
        // the close button: into the tray, where it goes on checking mail
        if (!g_exiting) {
            HideToTray();
            return 0;
        }
        // the messages being written first: each may ask to be saved, and the app stays while one is kept open or
        // saved
        switch (CloseComposeWindows()) {
        case ComposeClose::Closed:
            // what waits to be taken back goes now, not at the next start
            pe_send_waiting_now(g_core.get());
            break;
        case ComposeClose::Saving:
            g_quitAfterCompose = true;
            return 0;
        case ComposeClose::Kept:
            g_exiting = false;
            g_restart = false;
            return 0;
        }
        break;
    case WM_GETMINMAXINFO: {
        // small enough for half a screen, large enough that the toolbar, the panes and the status bar keep their room
        auto* limits = reinterpret_cast<MINMAXINFO*>(lParam);
        limits->ptMinTrackSize = {Scale(640), Scale(420)};
        return 0;
    }
    case WM_ACTIVATE:
        if (LOWORD(wParam) == WA_INACTIVE) {
            HWND focus = GetFocus();
            g_lastFocus = focus && IsChild(hwnd, focus) ? focus : nullptr;
        } else if (!HIWORD(wParam) && g_lastFocus && IsWindow(g_lastFocus)) {
            // back to the list (or the tree, or Find) it left, not to the window itself
            SetFocus(g_lastFocus);
            return 0;
        }
        break;
    case WM_SYSCOLORCHANGE:
    case WM_SETTINGCHANGE:
        // the self-drawn parts follow the new colors
        look::Refresh();
        break;
    case WM_COMPOSE_CLOSED:
        if (g_quitAfterCompose && !ComposeWindowsOpen()) {
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
        }
        return 0;
    case WM_COMPOSE_KEPT:
        g_quitAfterCompose = false;
        g_restart = false;
        return 0;
    case WM_DESTROY:
        RemovePropW(hwnd, kStoreProperty);
        KillTimer(hwnd, TIMER_SYNC);
        TrayRemove(hwnd);
        DestroyComposeWindows();
        DestroyMessageWindows();
        DestroyInspectors();
        DestroyAddressBook();
        // the WebView2s go before COM does, the core before its events are dropped
        CloseHelp();
        g_mailbox.Destroy();
        g_core.reset();
        DropQueuedEvents();
        PostQuitMessage(0);
        return 0;
    }
    return DefWindowProcW(hwnd, message, wParam, lParam);
}

// whether the words of the control `ask` names fit it, as the UI test's Fits and FitsOwnFont measure them (kTestFits)
bool TestFits(const std::wstring& ask) {
    unsigned long long handle = 0;
    unsigned flags = 0;
    if (swscanf_s(ask.c_str(), L"%llu %u", &handle, &flags) != 2) {
        return false;
    }
    auto* control = reinterpret_cast<HWND>(static_cast<UINT_PTR>(handle));
    if (!IsWindow(control)) {
        return false;
    }
    bool button = flags & 1, box = flags & 2, wraps = flags & 4, edit = flags & 8, own = flags & 16;
    std::wstring text = GetWindowString(control);
    RECT client;
    GetClientRect(control, &client);
    HDC dc = GetDC(control);
    auto font = reinterpret_cast<HFONT>(SendMessageW(control, WM_GETFONT, 0, 0));
    HGDIOBJ old = SelectObject(dc, font ? font : UiFont());
    int width = client.right - client.left - (button ? (box ? 18 : 8) : 0);
    bool single = button && !wraps;
    UINT format = DT_CALCRECT;
    if (own) {
        LONG_PTR style = GetWindowLongPtrW(control, GWL_STYLE);
        single = (style & 0xC000) == 0x4000;
        edit = (style & SS_EDITCONTROL) != 0;
        format |= DT_NOPREFIX;
    }
    RECT need = {0, 0, width, 0};
    DrawTextW(dc, text.c_str(), -1, &need, format | (single ? DT_SINGLELINE : DT_WORDBREAK) | (edit ? DT_EDITCONTROL : 0));
    SelectObject(dc, old);
    ReleaseDC(control, dc);
    return need.right <= width && ((single && !own) || need.bottom <= client.bottom - client.top);
}

// the app again with the options of this run (Options, another language): its window and core are gone, so it is
// the one the new one finds running
void Restart() {
    wchar_t exe[MAX_PATH] = L"";
    if (!GetModuleFileNameW(nullptr, exe, MAX_PATH)) {
        return;
    }
    std::wstring line = QuoteArgument(exe) + g_arguments.restart;
    STARTUPINFOW startup = {sizeof(startup)};
    PROCESS_INFORMATION process = {};
    if (CreateProcessW(exe, line.data(), nullptr, nullptr, FALSE, 0, nullptr, nullptr, &startup, &process)) {
        CloseHandle(process.hThread);
        CloseHandle(process.hProcess);
    }
}

// the first start: an account to read mail from
void FirstRun() {
    core::AccountList accounts(pe_accounts(g_core.get()));
    if (pe_account_list_count(accounts.get()) == 0) {
        if (g_arguments.testHooks && g_arguments.addsAccounts) {
            return;
        }
        AddAccount();
    } else {
        SyncAll();
        // what was being written when the app last ended without closing it
        OpenRecoveredCompose(g_main, g_core.get());
    }
}

}  // namespace

int WINAPI wWinMain(HINSTANCE instance, HINSTANCE, PWSTR, int show) {
    // DLLs only from System32 and the app's own directory, never from the current directory
    SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_DEFAULT_DIRS);
    // OLE for dragging messages out of the app and files into it (COM in a single-threaded apartment with it)
    if (FAILED(OleInitialize(nullptr))) {
        return 1;
    }
    ReadArguments();
    // the version to standard output (redirected when a script runs it: the release's boot test), no window
    if (g_arguments.version) {
        std::string text = "Inbox Classic " + std::string(pe_version()) + "\n";
        DWORD written = 0;
        WriteFile(GetStdHandle(STD_OUTPUT_HANDLE), text.data(), static_cast<DWORD>(text.size()), &written, nullptr);
        OleUninitialize();
        return 0;
    }
    if (g_arguments.mcp) {
        int result = RelayMcp();
        OleUninitialize();
        return result;
    }
    // the app is open already for this mail store: it takes the link, or comes to the front (not for a start in the
    // background: the agent that asked for it finds it running)
    if (g_arguments.background ? RunningWindow() != nullptr : HandOver()) {
        OleUninitialize();
        return 0;
    }
    // the words of every window in the language in use, from here on
    StartLanguage(g_arguments.language);
    // look's hooks of the window thread, before any window, in the appearance chosen
    look::SetAppearance(pe_appearance_from(GetPreference(kAppearancePreference, PE_APPEARANCE_SYSTEM)));
    look::Start();
    INITCOMMONCONTROLSEX controls = {sizeof(controls), ICC_TREEVIEW_CLASSES | ICC_LISTVIEW_CLASSES | ICC_BAR_CLASSES};
    InitCommonControlsEx(&controls);

    WNDCLASSEXW windowClass = {sizeof(windowClass)};
    windowClass.lpfnWndProc = MainProc;
    windowClass.hInstance = instance;
    windowClass.hCursor = LoadCursorW(nullptr, IDC_ARROW);
    SetAppIcons(windowClass);
    windowClass.hbrBackground = look::ClassBackground(look::Role::Face);
    windowClass.lpszClassName = kMainClass;
    RegisterClassExW(&windowClass);

    HWND hwnd = CreateWindowExW(0, kMainClass, kTitle, WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN, CW_USEDEFAULT, CW_USEDEFAULT, 1100,
                                760, nullptr, BuildMenu(), instance, nullptr);
    if (!hwnd) {
        return 1;
    }
    look::DecorateWindow(hwnd, look::WindowKind::Main);
    RestorePlace(hwnd, show);
    g_accelerators = BuildAccelerators();
    // started for an agent: in the tray, where it checks mail as it does with its window closed
    if (!g_arguments.background) {
        ShowWindow(hwnd, show);
        UpdateWindow(hwnd);
        g_mailbox.SelectStart();
        FirstRun();
    }
    if (!g_arguments.mailto.empty()) {
        OpenMailto(g_arguments.mailto);
    }
    if (!g_arguments.file.empty()) {
        OpenFileWindow(g_arguments.file);
    }

    MSG msg;
    while (GetMessageW(&msg, nullptr, 0, 0) > 0) {
        // F1 is the help from every window, at the topic of the window it is pressed in
        if (msg.message == WM_KEYDOWN && msg.wParam == VK_F1) {
            HelpKey(msg.hwnd);
            continue;
        }
        // the main window's shortcuts in the main window only: Ctrl+F in a compose window is not Forward
        if (GetAncestor(msg.hwnd, GA_ROOT) == hwnd && TranslateAcceleratorW(hwnd, g_accelerators, &msg)) {
            continue;
        }
        if (ComposeKey(msg) || MessageWindowKey(msg) || InspectorKey(msg)) {
            continue;
        }
        // Alt with a letter: a button of the main window's panes that has it (the security bar's Details), which the
        // dialog keys below would not find inside the bar
        if (msg.message == WM_SYSCHAR && GetAncestor(msg.hwnd, GA_ROOT) == hwnd && ClickMnemonic(hwnd, static_cast<wchar_t>(msg.wParam))) {
            continue;
        }
        // Tab moves between the panes of the main window and the fields of a compose window
        HWND active = GetActiveWindow();
        if (active && IsDialogMessageW(active, &msg)) {
            continue;
        }
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    DestroyAcceleratorTable(g_accelerators);
    OleUninitialize();
    if (g_restart) {
        Restart();
    }
    return static_cast<int>(msg.wParam);
}
