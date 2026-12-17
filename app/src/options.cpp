// Tools > Options: a property sheet of the pages of core/settings.toml (settings.h), each a tab with its groups; and the
// language the app starts in. OK and Apply set what the pages show, Cancel leaves everything as the last Apply did. The
// words come from the core's catalogs; the language is read once, at start, so another one takes a restart.
#include "app.h"
#include "settings.h"

#include <shellapi.h>
#include <shlwapi.h>
#include <shobjidl.h>
#include <windowsx.h>
#include <wrl/client.h>

#include <algorithm>
#include <array>

// a setting of core/settings.toml that AddSetting's switch leaves out fails the build
#pragma warning(error : 4062)

namespace {

const wchar_t* kOptionsClass = L"InboxClassicOptions";
const wchar_t* kRestartClass = L"InboxClassicRestart";
const wchar_t* kTrustedClass = L"InboxClassicTrustedSenders";
// what the installer registers .eml files and mailto links to, and the app as (installer/inbox-classic.nsi: EMLCLASS,
// MAILTOCLASS, PRODUCT)
const wchar_t* kEmlClass = L"InboxClassic.eml";
const wchar_t* kMailtoClass = L"InboxClassic.mailto";
const wchar_t* kRegisteredName = L"Inbox Classic";
// the code chosen in Options (`de`), set by the installer on a first install too; empty or missing: Windows' language
const wchar_t* kLanguagePreference = L"Language";

// the language of Windows' display languages, most preferred first, there is a catalog of (`en` when none)
std::wstring SystemLanguage() {
    ULONG count = 0, size = 0;
    if (!GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &count, nullptr, &size) || size == 0) {
        return L"en";
    }
    std::vector<wchar_t> names(size);
    if (!GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &count, names.data(), &size)) {
        return L"en";
    }
    // a list of strings ended by an empty one
    std::vector<std::string> codes;
    for (const wchar_t* name = names.data(); *name; name += wcslen(name) + 1) {
        codes.push_back(core::Narrow(name));
    }
    std::vector<const char*> pointers;
    for (const std::string& code : codes) {
        pointers.push_back(code.c_str());
    }
    core::String resolved(pe_resolve_language(pointers.data(), pointers.size()));
    return resolved ? Text(resolved.get()) : L"en";
}

struct Language {
    std::wstring code;
    std::wstring name;
};

// the languages there is a catalog of, by their own names
std::vector<Language> Languages() {
    std::vector<Language> languages;
    PeLanguageList* list = pe_languages();
    for (size_t i = 0; i < pe_language_list_count(list); i++) {
        const PeLanguage* language = pe_language_list_get(list, i);
        languages.push_back({Text(language->code), Text(language->name)});
    }
    pe_language_list_free(list);
    return languages;
}

// ---- Trusted Senders ----

struct TrustedState {
    PeCore* core = nullptr;
    bool done = false;
    HWND list = nullptr;
    HWND remove = nullptr;
    HWND empty = nullptr;
    // the senders' ids, a row each
    std::vector<int64_t> ids;
    // the senders removed, untrusted when Options' OK or Apply is clicked
    std::vector<int64_t>* removed = nullptr;
};

// the list from the core again, without the senders removed; with none, the words that say so in its place
void FillTrusted(TrustedState& state) {
    ListView_DeleteAllItems(state.list);
    state.ids.clear();
    PeTrustedSenderList* senders = pe_trusted_senders(state.core);
    for (size_t i = 0; i < pe_trusted_sender_list_count(senders); i++) {
        const PeTrustedSender* sender = pe_trusted_sender_list_get(senders, i);
        if (std::find(state.removed->begin(), state.removed->end(), sender->id) != state.removed->end()) {
            continue;
        }
        std::wstring label = Text(sender->label);
        LVITEMW item = {LVIF_TEXT};
        item.iItem = static_cast<int>(state.ids.size());
        item.pszText = label.data();
        ListView_InsertItem(state.list, &item);
        state.ids.push_back(sender->id);
    }
    pe_trusted_sender_list_free(senders);
    bool none = state.ids.empty();
    ShowWindow(state.list, none ? SW_HIDE : SW_SHOW);
    ShowWindow(state.empty, none ? SW_SHOW : SW_HIDE);
    EnableWindow(state.remove, FALSE);
}

void RemoveTrusted(TrustedState& state) {
    for (int row = -1; (row = ListView_GetNextItem(state.list, row, LVNI_SELECTED)) >= 0;) {
        if (static_cast<size_t>(row) < state.ids.size()) {
            state.removed->push_back(state.ids[row]);
        }
    }
    FillTrusted(state);
    SetFocus(state.ids.empty() ? GetDlgItem(GetParent(state.list), IDOK) : state.list);
}

LRESULT CALLBACK TrustedProc(HWND hwnd, UINT message, WPARAM wParam, LPARAM lParam) {
    auto* state = reinterpret_cast<TrustedState*>(GetWindowLongPtrW(hwnd, GWLP_USERDATA));
    if (!state) {
        return DefWindowProcW(hwnd, message, wParam, lParam);
    }
    switch (message) {
    case WM_CLOSE:
        state->done = true;
        return 0;
    case WM_COMMAND:
        if (LOWORD(wParam) == IDOK || LOWORD(wParam) == IDCANCEL) {
            state->done = true;
        } else if (LOWORD(wParam) == IDC_TRUSTED_REMOVE) {
            RemoveTrusted(*state);
        }
        return 0;
    case WM_NOTIFY: {
        auto* header = reinterpret_cast<NMHDR*>(lParam);
        if (header->hwndFrom == state->list && header->code == LVN_ITEMCHANGED) {
            EnableWindow(state->remove, ListView_GetSelectedCount(state->list) > 0);
        } else if (header->hwndFrom == state->list && header->code == LVN_KEYDOWN &&
                   reinterpret_cast<NMLVKEYDOWN*>(lParam)->wVKey == VK_DELETE) {
            RemoveTrusted(*state);
        }
        return 0;
    }
    case WM_CTLCOLORSTATIC:
        return ButtonFaceColor(reinterpret_cast<HDC>(wParam));
    }
    return DefWindowProcW(hwnd, message, wParam, lParam);
}

// the senders whose pictures load by themselves, each with Remove; the ones removed are added to `removed`, for
// Options to untrust on OK or Apply
void TrustedSendersDialog(HWND owner, PeCore* core, std::vector<int64_t>& removed) {
    RegisterDialogClass(kTrustedClass, TrustedProc);
    std::wstring note = core::T(PE_TEXT_UI_TRUSTED_SENDERS_NOTE), remove = core::T(PE_TEXT_UI_REMOVE);
    std::wstring close = core::T(PE_TEXT_UI_CLOSE);
    int pad = Scale(12), width = Scale(400), inner = width - 2 * pad;
    int noteHeight = static_cast<int>(MeasureText(note, inner).cy), listHeight = Scale(180);
    int height = pad + noteHeight + Scale(8) + listHeight + Scale(12) + Scale(25) + pad;
    HWND dialog = CreateModalWindow(owner, kTrustedClass, core::Title(PE_TEXT_UI_TRUSTED_SENDERS_TITLE).c_str(), width, height);
    TrustedState state;
    state.core = core;
    state.removed = &removed;
    int y = pad;
    CreateChild(dialog, L"STATIC", note.c_str(), SS_LEFT | SS_NOPREFIX, 0, {pad, y, width - pad, y + noteHeight});
    y += noteHeight + Scale(8);
    RECT box = {pad, y, width - pad, y + listHeight};
    state.list = CreateChild(dialog, WC_LISTVIEWW, nullptr, WS_TABSTOP | LVS_REPORT | LVS_NOCOLUMNHEADER | LVS_SHOWSELALWAYS | LVS_NOSORTHEADER,
                             IDC_TRUSTED_LIST, box, WS_EX_CLIENTEDGE);
    ListView_SetExtendedListViewStyle(state.list, LVS_EX_FULLROWSELECT);
    LVCOLUMNW column = {LVCF_WIDTH};
    column.cx = inner - GetSystemMetrics(SM_CXVSCROLL) - Scale(6);
    ListView_InsertColumn(state.list, 0, &column);
    // in the list's place while there is nobody in it
    std::wstring none = core::T(PE_TEXT_UI_TRUSTED_SENDERS_EMPTY);
    state.empty = CreateChild(dialog, L"STATIC", none.c_str(), SS_CENTER | SS_NOPREFIX | SS_SUNKEN, IDC_TRUSTED_EMPTY,
                              {box.left, box.top, box.right, box.top + Scale(40)});
    int buttonWidth = ButtonWidth({remove, close}), buttonTop = height - pad - Scale(25);
    state.remove = CreateChild(dialog, L"BUTTON", remove.c_str(), WS_TABSTOP, IDC_TRUSTED_REMOVE,
                               {pad, buttonTop, pad + buttonWidth, buttonTop + Scale(25)});
    HWND closeButton = CreateChild(dialog, L"BUTTON", close.c_str(), WS_TABSTOP | BS_DEFPUSHBUTTON, IDOK,
                                   {width - pad - buttonWidth, buttonTop, width - pad, buttonTop + Scale(25)});
    FillTrusted(state);
    SetWindowLongPtrW(dialog, GWLP_USERDATA, reinterpret_cast<LONG_PTR>(&state));
    RunModal(dialog, state.ids.empty() ? closeButton : state.list, state.done);
}

// ---- default apps ----

// whether `name` (a file extension or a link's protocol, of `type`) opens with `ours` now; for a Microsoft Store copy,
// whose package names its own ProgIDs, with its application id
bool OpensWithUs(const wchar_t* name, ASSOCIATIONTYPE type, const wchar_t* ours) {
    if (std::wstring app = StoreAppId(); !app.empty()) {
        wchar_t current[512] = L"";
        DWORD length = ARRAYSIZE(current);
        ASSOCF flags = type == AT_URLPROTOCOL ? ASSOCF_IS_PROTOCOL : ASSOCF_NONE;
        return SUCCEEDED(AssocQueryStringW(flags, ASSOCSTR_APPID, name, nullptr, current, &length)) &&
               _wcsicmp(current, app.c_str()) == 0;
    }
    Microsoft::WRL::ComPtr<IApplicationAssociationRegistration> associations;
    LPWSTR current = nullptr;
    if (FAILED(CoCreateInstance(CLSID_ApplicationAssociationRegistration, nullptr, CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&associations))) ||
        FAILED(associations->QueryCurrentDefault(name, type, AL_EFFECTIVE, &current))) {
        return false;
    }
    bool same = _wcsicmp(current, ours) == 0;
    CoTaskMemFree(current);
    return same;
}

// whether the installer, or a Microsoft Store copy's package, listed this copy among the apps Windows' Default Apps
// settings offer
bool Registered() {
    if (StoreCopy()) {
        return true;
    }
    DWORD size = 0;
    return RegGetValueW(HKEY_CURRENT_USER, L"Software\\RegisteredApplications", kRegisteredName, RRF_RT_REG_SZ, nullptr, nullptr, &size) ==
           ERROR_SUCCESS;
}

// Default Apps at this app's page: the installer's copy by its registered name, a Microsoft Store copy by its id
void OpenDefaultAppsSettings(HWND owner) {
    std::wstring app = StoreAppId();
    std::wstring page = app.empty() ? L"ms-settings:defaultapps?registeredAppUser=Inbox%20Classic"
                                    : L"ms-settings:defaultapps?registeredAUMID=" + app;
    ShellExecuteW(owner, L"open", page.c_str(), nullptr, nullptr, SW_SHOWNORMAL);
}

void Tell(HWND owner, const std::wstring& text) {
    MessageBoxApp(owner, text.c_str(), L"Inbox Classic", MB_OK | MB_ICONINFORMATION);
}

// Open .eml Files with Inbox Classic: Windows lets only the user choose it, in Settings, where the installer listed
// the app; said so when it is chosen already, or when this copy was not installed
void MakeDefaultEmlApp(HWND owner) {
    if (OpensWithUs(L".eml", AT_FILEEXTENSION, kEmlClass)) {
        Tell(owner, core::T(PE_TEXT_UI_EML_DEFAULT_DONE));
    } else if (!Registered()) {
        Tell(owner, core::T(PE_TEXT_UI_EML_DEFAULT_FAILED, {{"reason", core::T(PE_TEXT_WIN_DEFAULT_APP_NOT_INSTALLED)}}));
    } else {
        OpenDefaultAppsSettings(owner);
    }
}

// ---- the restart question ----

struct RestartState {
    bool done = false;
    bool accepted = false;
};

LRESULT CALLBACK RestartProc(HWND hwnd, UINT message, WPARAM wParam, LPARAM lParam) {
    auto* state = reinterpret_cast<RestartState*>(GetWindowLongPtrW(hwnd, GWLP_USERDATA));
    if (state && ((message == WM_COMMAND && (LOWORD(wParam) == IDOK || LOWORD(wParam) == IDCANCEL)) || message == WM_CLOSE)) {
        state->accepted = message == WM_COMMAND && LOWORD(wParam) == IDOK;
        state->done = true;
        return 0;
    }
    if (message == WM_CTLCOLORSTATIC) {
        return ButtonFaceColor(reinterpret_cast<HDC>(wParam));
    }
    return DefWindowProcW(hwnd, message, wParam, lParam);
}

// asks whether to restart now for the language `name`: true for Restart Now, false for Later
bool AskRestart(HWND owner, const std::wstring& name) {
    RegisterDialogClass(kRestartClass, RestartProc);
    std::wstring text = core::T(PE_TEXT_UI_RESTART_ASK, {{"language", name}});
    std::wstring now = core::T(PE_TEXT_UI_RESTART_NOW), later = core::T(PE_TEXT_UI_RESTART_LATER);
    int pad = Scale(12), width = Scale(360);
    int textHeight = std::max(Scale(32), static_cast<int>(MeasureText(text, width - 2 * pad).cy));
    int buttonWidth = ButtonWidth({now, later});
    int height = pad + textHeight + Scale(14) + Scale(25) + pad;
    HWND dialog = CreateModalWindow(owner, kRestartClass, core::Title(PE_TEXT_CMD_OPTIONS).c_str(), width, height);
    RestartState state;
    SetWindowLongPtrW(dialog, GWLP_USERDATA, reinterpret_cast<LONG_PTR>(&state));
    CreateChild(dialog, L"STATIC", text.c_str(), SS_LEFT | SS_NOPREFIX, 0, {pad, pad, width - pad, pad + textHeight});
    int top = height - pad - Scale(25);
    HWND restart = CreateChild(dialog, L"BUTTON", now.c_str(), WS_TABSTOP | BS_DEFPUSHBUTTON, IDOK,
                               {width - pad - 2 * buttonWidth - Scale(6), top, width - pad - buttonWidth - Scale(6), top + Scale(25)});
    CreateChild(dialog, L"BUTTON", later.c_str(), WS_TABSTOP, IDCANCEL, {width - pad - buttonWidth, top, width - pad, top + Scale(25)});
    RunModal(dialog, restart, state.done);
    return state.accepted;
}

// ---- Options: what it shows and sets ----

// what the pages show, a value for each setting: 0 or 1 for a check box, the place chosen in a list (the language's: 0
// System default, else its place in Languages() plus one), 0 for a button
using OptionValues = std::array<int, PE_SETTING_COUNT>;

struct OptionsState {
    PeCore* core = nullptr;
    HWND dialog = nullptr;
    HWND tabs = nullptr;
    bool done = false;
    // OK clicked, and the language it chose (empty: Windows' own), asked about once the window is closed
    bool accepted = false;
    std::wstring language;
    // Restart Now chosen for the language Apply set
    bool restart = false;
    std::vector<Language> languages;
    // what OK or Apply set last; before that, what was set when the window opened
    OptionValues applied = {};
    // the trusted senders removed in their window, untrusted by OK or Apply
    std::vector<int64_t> untrusted;
    std::function<void(const WindowOptions&)> applyWindow;
    // each setting's control, and each page's controls, shown with its tab
    std::array<HWND, PE_SETTING_COUNT> controls = {};
    std::array<std::vector<HWND>, PE_SETTINGS_PAGE_COUNT> pages;
    // the words of each list
    std::array<std::vector<std::wstring>, PE_SETTING_COUNT> items;
    // the height of a drop-down list in the dialog font, which its label is centered on
    int comboHeight = 0;
    // settings sync: on, and the Sync tab's controls shown only while it is on, or only while it is off
    bool syncOn = false;
    std::vector<HWND> syncOnOnly;
    std::vector<HWND> syncOffOnly;
};

using SyncState = std::unique_ptr<PeSyncStateHandle, core::Deleter<pe_settings_sync_state_free>>;

// whether `setting` is one of the Sync tab's What to sync check boxes
bool IsSyncSwitch(PeSetting setting) {
    return setting >= PE_SETTING_SYNC_ACCOUNTS && setting <= PE_SETTING_SYNC_PREFERENCES;
}

// what the What to sync check box `setting` is now: the core's choice, everything while sync is off
int SyncSwitchValue(PeCore* core, PeSetting setting) {
    SyncState sync(pe_settings_sync_state(core));
    const PeSyncState* now = pe_settings_sync_state_get(sync.get());
    PeSyncChoice choice = now && now->on ? now->choice : pe_sync_choice_default();
    bool* flag = SyncChoiceFlag(choice, setting);
    return flag && *flag ? 1 : 0;
}

// Options while it is open, for what the core changes meanwhile
OptionsState* g_openOptions = nullptr;

// the place of the language chosen in Options in the list (0: System default)
int LanguageIndex(const std::vector<Language>& languages) {
    std::wstring chosen = GetTextPreference(kLanguagePreference);
    for (size_t i = 0; i < languages.size(); i++) {
        if (languages[i].code == chosen) {
            return static_cast<int>(i) + 1;
        }
    }
    return 0;
}

// what `setting` is now: the core's, the main window's (`window`) or the language's
int CurrentValue(const OptionsState& state, PeSetting setting, const WindowOptions& window) {
    switch (setting) {
    case PE_SETTING_LANGUAGE:
        return LanguageIndex(state.languages);
    case PE_SETTING_NOTIFY_NEW_MAIL:
        return window.notify;
    case PE_SETTING_CODES_IN_NOTIFICATIONS:
        return window.codes;
    case PE_SETTING_SEND_DELAY:
        return static_cast<int>(pe_send_delay_index(state.core));
    case PE_SETTING_LAYOUT:
        return std::clamp(window.layout, 0, 2);
    case PE_SETTING_GROUP_BY_CONVERSATION:
        return window.threads;
    case PE_SETTING_CONVERSATION_ORDER:
        return window.newestFirst ? 1 : 0;
    case PE_SETTING_LIST_PICTURES:
        return window.listPictures;
    case PE_SETTING_DARK_MESSAGES:
        return window.darkMessages;
    case PE_SETTING_APPEARANCE:
        return std::clamp(window.appearance, 0, 2);
    case PE_SETTING_SHOW_PREVIEWS:
        return window.previews;
    case PE_SETTING_PDF_PREVIEWS:
        return window.pdfPreviews;
    case PE_SETTING_PICTURES_ALWAYS:
        return pe_always_load_pictures(state.core);
    case PE_SETTING_SEARCH_ENCRYPTED:
        return pe_pgp_index_encrypted(state.core);
    case PE_SETTING_KEYSERVER:
        return pe_pgp_keyserver(state.core);
    case PE_SETTING_DOWNLOAD_AHEAD:
        return static_cast<int>(pe_download_ahead(state.core));
    case PE_SETTING_DOWNLOAD_LIMIT:
        return static_cast<int>(pe_download_limit_index(state.core));
    case PE_SETTING_CHECK_FOR_UPDATES:
        return pe_checks_for_updates(state.core);
    case PE_SETTING_SYNC_ACCOUNTS:
    case PE_SETTING_SYNC_PASSWORDS:
    case PE_SETTING_SYNC_SIGN_INS:
    case PE_SETTING_SYNC_SIGN_IN_APPS:
    case PE_SETTING_SYNC_APP_SECRETS:
    case PE_SETTING_SYNC_CONTACTS:
    case PE_SETTING_SYNC_KEYS:
    case PE_SETTING_SYNC_PRIVATE_KEYS:
    case PE_SETTING_SYNC_RULES:
    case PE_SETTING_SYNC_TRUSTED:
    case PE_SETTING_SYNC_SETTINGS:
    case PE_SETTING_SYNC_PREFERENCES:
        return SyncSwitchValue(state.core, setting);
    case PE_SETTING_DEFAULT_MAIL_APP:
    case PE_SETTING_EML_DEFAULT:
    case PE_SETTING_TRUSTED_SENDERS:
    case PE_SETTING_SYNC_PLACE:
    case PE_SETTING_SYNC_STATUS:
    case PE_SETTING_SYNC_SET_UP:
    case PE_SETTING_SYNC_NOW:
    case PE_SETTING_SYNC_COMPUTERS:
    case PE_SETTING_SYNC_HISTORY:
    case PE_SETTING_SYNC_TURN_OFF:
    case PE_SETTING_COUNT:
        return 0;
    }
    return 0;
}

// `setting` set to `value`: in the core, or in `window` for the main window; the language is set once Options closes
void StoreValue(PeCore* core, PeSetting setting, int value, WindowOptions& window) {
    switch (setting) {
    case PE_SETTING_NOTIFY_NEW_MAIL:
        window.notify = value != 0;
        return;
    case PE_SETTING_CODES_IN_NOTIFICATIONS:
        window.codes = value != 0;
        return;
    case PE_SETTING_SEND_DELAY:
        pe_set_send_delay_index(core, static_cast<size_t>(value));
        return;
    case PE_SETTING_LAYOUT:
        window.layout = value;
        return;
    case PE_SETTING_GROUP_BY_CONVERSATION:
        window.threads = value != 0;
        return;
    case PE_SETTING_CONVERSATION_ORDER:
        window.newestFirst = value == 1;
        return;
    case PE_SETTING_LIST_PICTURES:
        window.listPictures = value != 0;
        return;
    case PE_SETTING_DARK_MESSAGES:
        window.darkMessages = value != 0;
        return;
    case PE_SETTING_APPEARANCE:
        window.appearance = value;
        return;
    case PE_SETTING_SHOW_PREVIEWS:
        window.previews = value != 0;
        return;
    case PE_SETTING_PDF_PREVIEWS:
        window.pdfPreviews = value != 0;
        return;
    case PE_SETTING_PICTURES_ALWAYS:
        pe_set_always_load_pictures(core, value != 0);
        return;
    case PE_SETTING_SEARCH_ENCRYPTED:
        pe_pgp_set_index_encrypted(core, value != 0);
        return;
    case PE_SETTING_KEYSERVER:
        pe_pgp_set_keyserver(core, value != 0);
        return;
    case PE_SETTING_DOWNLOAD_AHEAD:
        pe_set_download_ahead(core, static_cast<PeDownloadAhead>(value));
        return;
    case PE_SETTING_DOWNLOAD_LIMIT:
        pe_set_download_limit_index(core, static_cast<size_t>(value));
        return;
    case PE_SETTING_CHECK_FOR_UPDATES:
        pe_set_checks_for_updates(core, value != 0);
        return;
    // What to sync is set at once for all of them (ApplySyncChoice); the rest of the Sync tab sets nothing
    case PE_SETTING_SYNC_ACCOUNTS:
    case PE_SETTING_SYNC_PASSWORDS:
    case PE_SETTING_SYNC_SIGN_INS:
    case PE_SETTING_SYNC_SIGN_IN_APPS:
    case PE_SETTING_SYNC_APP_SECRETS:
    case PE_SETTING_SYNC_CONTACTS:
    case PE_SETTING_SYNC_KEYS:
    case PE_SETTING_SYNC_PRIVATE_KEYS:
    case PE_SETTING_SYNC_RULES:
    case PE_SETTING_SYNC_TRUSTED:
    case PE_SETTING_SYNC_SETTINGS:
    case PE_SETTING_SYNC_PREFERENCES:
    case PE_SETTING_SYNC_PLACE:
    case PE_SETTING_SYNC_STATUS:
    case PE_SETTING_SYNC_SET_UP:
    case PE_SETTING_SYNC_NOW:
    case PE_SETTING_SYNC_COMPUTERS:
    case PE_SETTING_SYNC_HISTORY:
    case PE_SETTING_SYNC_TURN_OFF:
    case PE_SETTING_LANGUAGE:
    case PE_SETTING_DEFAULT_MAIL_APP:
    case PE_SETTING_EML_DEFAULT:
    case PE_SETTING_TRUSTED_SENDERS:
    case PE_SETTING_COUNT:
        return;
    }
}

// the What to sync check boxes set, when sync is on and they show something else than was applied
void ApplySyncChoice(const OptionsState& state, const OptionValues& values) {
    if (!state.syncOn) {
        return;
    }
    bool changed = false;
    PeSyncChoice choice = pe_sync_choice_default();
    for (const PeSettingInfo& info : kSettings) {
        if (bool* flag = SyncChoiceFlag(choice, info.setting)) {
            *flag = values[info.setting] != 0;
            changed = changed || values[info.setting] != state.applied[info.setting];
        }
    }
    if (changed) {
        pe_settings_sync_set_choice(state.core, choice);
    }
}

bool Checked(HWND control) {
    return Button_GetCheck(control) == BST_CHECKED;
}

// what the pages show now; a list with nothing chosen as what was applied
OptionValues ShownValues(const OptionsState& state) {
    OptionValues values = state.applied;
    for (const PeSettingInfo& info : kSettings) {
        HWND control = state.controls[info.setting];
        if (info.kind == PE_SETTING_KIND_SWITCH) {
            values[info.setting] = Checked(control);
        } else if (info.kind == PE_SETTING_KIND_CHOICE) {
            int index = static_cast<int>(SendMessageW(control, CB_GETCURSEL, 0, 0));
            values[info.setting] = index >= 0 ? index : values[info.setting];
        }
    }
    return values;
}

// a check box that depends on another enabled while that one is checked; Apply enabled while the pages show something
// OK would change
void UpdateOptions(const OptionsState& state) {
    for (const PeSettingInfo& info : kSettings) {
        if (info.hasParent) {
            EnableWindow(state.controls[info.setting], Checked(state.controls[info.dependsOn]));
        }
    }
    // dark messages are moot while the app is always light
    EnableWindow(state.controls[PE_SETTING_DARK_MESSAGES],
                 SendMessageW(state.controls[PE_SETTING_APPEARANCE], CB_GETCURSEL, 0, 0) != PE_APPEARANCE_LIGHT);
    // the Microsoft Store updates its copy, as the Mac's Settings leave the box off in a build without updates
    EnableWindow(state.controls[PE_SETTING_CHECK_FOR_UPDATES], !StoreCopy());
    bool changed = ShownValues(state) != state.applied || !state.untrusted.empty();
    HWND apply = GetDlgItem(state.dialog, IDC_OPTIONS_APPLY);
    if (!changed && GetFocus() == apply) {
        // a disabled button can not keep the focus: OK takes it, as the default button
        SendMessageW(state.dialog, WM_NEXTDLGCTL, reinterpret_cast<WPARAM>(GetDlgItem(state.dialog, IDOK)), TRUE);
    }
    EnableWindow(apply, changed);
}

// what the pages show set (OK, Apply), but the language: the code it is to be, empty for Windows' own
std::wstring ApplyOptions(OptionsState& state) {
    OptionValues values = ShownValues(state);
    WindowOptions window;
    for (const PeSettingInfo& info : kSettings) {
        StoreValue(state.core, info.setting, values[info.setting], window);
    }
    ApplySyncChoice(state, values);
    state.applyWindow(window);
    for (int64_t id : state.untrusted) {
        pe_untrust_sender(state.core, id);
    }
    state.untrusted.clear();
    state.applied = values;
    UpdateOptions(state);
    int picked = values[PE_SETTING_LANGUAGE];
    return picked > 0 && static_cast<size_t>(picked) <= state.languages.size() ? state.languages[picked - 1].code : L"";
}

// ---- Options: the pages ----

// whether a control of the Sync tab is shown as sync is now
bool SyncShows(const OptionsState& state, HWND control) {
    auto in = [&](const std::vector<HWND>& controls) { return std::find(controls.begin(), controls.end(), control) != controls.end(); };
    return state.syncOn ? !in(state.syncOffOnly) : !in(state.syncOnOnly);
}

// the tab `page` and its controls shown, the others' hidden; the focus on the tab strip if it was on a control hidden
void ShowPage(OptionsState& state, int page) {
    TabCtrl_SetCurSel(state.tabs, page);
    for (int p = 0; p < PE_SETTINGS_PAGE_COUNT; p++) {
        for (HWND control : state.pages[p]) {
            ShowWindow(control, p == page && SyncShows(state, control) ? SW_SHOW : SW_HIDE);
        }
    }
    HWND focus = GetFocus();
    if (!focus || !IsWindowVisible(focus)) {
        SetFocus(state.tabs);
    }
}

// the words of a list the core makes: `count` of them, each from `text`
std::vector<std::wstring> CoreItems(size_t (*count)(), char* (*text)(size_t)) {
    std::vector<std::wstring> items;
    for (size_t i = 0; i < count(); i++) {
        core::String item(text(i));
        items.push_back(item ? Text(item.get()) : L"");
    }
    return items;
}

// System default, saying which language that is now, then the languages by their own names
std::vector<std::wstring> LanguageItems(const OptionsState& state) {
    std::wstring system = SystemLanguage();
    std::wstring name = system;
    std::vector<std::wstring> items = {L""};
    for (const Language& language : state.languages) {
        items.push_back(language.name);
        if (language.code == system) {
            name = language.name;
        }
    }
    items[0] = core::T(PE_TEXT_UI_OPTIONS_SYSTEM_DEFAULT, {{"language", name}});
    return items;
}

// the words of a list, in the order of its values
std::vector<std::wstring> ChoiceItems(const OptionsState& state, PeSetting setting) {
    switch (setting) {
    case PE_SETTING_LANGUAGE:
        return LanguageItems(state);
    case PE_SETTING_SEND_DELAY:
        return CoreItems(pe_send_delay_count, pe_send_delay_text);
    case PE_SETTING_LAYOUT:
        // View > Layout's three, in the order of PeLayoutMode
        return {core::Plain(PE_TEXT_CMD_LAYOUT_AUTOMATIC), core::Plain(PE_TEXT_CMD_LAYOUT_CLASSIC), core::Plain(PE_TEXT_CMD_LAYOUT_COLUMNS)};
    case PE_SETTING_DOWNLOAD_AHEAD:
        // in the order of PeDownloadAhead
        return {core::T(PE_TEXT_UI_DOWNLOAD_AHEAD_RECENT), core::T(PE_TEXT_UI_DOWNLOAD_AHEAD_ALL), core::T(PE_TEXT_UI_DOWNLOAD_AHEAD_NEVER)};
    case PE_SETTING_DOWNLOAD_LIMIT:
        return CoreItems(pe_download_limit_count, pe_download_limit_text);
    case PE_SETTING_CONVERSATION_ORDER:
        return {core::T(PE_TEXT_UI_CONVERSATION_OLDEST_FIRST), core::T(PE_TEXT_UI_CONVERSATION_NEWEST_FIRST)};
    case PE_SETTING_APPEARANCE:
        // in the order of PeAppearance
        return {core::T(PE_TEXT_UI_APPEARANCE_SYSTEM), core::T(PE_TEXT_UI_APPEARANCE_LIGHT), core::T(PE_TEXT_UI_APPEARANCE_DARK)};
    case PE_SETTING_NOTIFY_NEW_MAIL:
    case PE_SETTING_CODES_IN_NOTIFICATIONS:
    case PE_SETTING_CHECK_FOR_UPDATES:
    case PE_SETTING_DEFAULT_MAIL_APP:
    case PE_SETTING_EML_DEFAULT:
    case PE_SETTING_GROUP_BY_CONVERSATION:
    case PE_SETTING_LIST_PICTURES:
    case PE_SETTING_DARK_MESSAGES:
    case PE_SETTING_SHOW_PREVIEWS:
    case PE_SETTING_PDF_PREVIEWS:
    case PE_SETTING_PICTURES_ALWAYS:
    case PE_SETTING_TRUSTED_SENDERS:
    case PE_SETTING_SEARCH_ENCRYPTED:
    case PE_SETTING_KEYSERVER:
    case PE_SETTING_SYNC_PLACE:
    case PE_SETTING_SYNC_STATUS:
    case PE_SETTING_SYNC_SET_UP:
    case PE_SETTING_SYNC_NOW:
    case PE_SETTING_SYNC_COMPUTERS:
    case PE_SETTING_SYNC_HISTORY:
    case PE_SETTING_SYNC_TURN_OFF:
    case PE_SETTING_SYNC_ACCOUNTS:
    case PE_SETTING_SYNC_PASSWORDS:
    case PE_SETTING_SYNC_SIGN_INS:
    case PE_SETTING_SYNC_SIGN_IN_APPS:
    case PE_SETTING_SYNC_APP_SECRETS:
    case PE_SETTING_SYNC_CONTACTS:
    case PE_SETTING_SYNC_KEYS:
    case PE_SETTING_SYNC_PRIVATE_KEYS:
    case PE_SETTING_SYNC_RULES:
    case PE_SETTING_SYNC_TRUSTED:
    case PE_SETTING_SYNC_SETTINGS:
    case PE_SETTING_SYNC_PREFERENCES:
    case PE_SETTING_COUNT:
        return {};
    }
    return {};
}

// each setting's control id and its note's (app.h, which the UI test finds them by)
struct SettingIds {
    int control = 0;
    int note = 0;
};

SettingIds Ids(PeSetting setting) {
    switch (setting) {
    case PE_SETTING_LANGUAGE:
        return {IDC_OPTIONS_LANGUAGE, IDC_OPTIONS_NOTE};
    case PE_SETTING_NOTIFY_NEW_MAIL:
        return {IDC_OPTIONS_NOTIFY};
    case PE_SETTING_CODES_IN_NOTIFICATIONS:
        return {IDC_OPTIONS_CODES};
    case PE_SETTING_SEND_DELAY:
        return {IDC_OPTIONS_SEND_DELAY, IDC_OPTIONS_SEND_DELAY_NOTE};
    case PE_SETTING_DEFAULT_MAIL_APP:
        return {IDC_OPTIONS_DEFAULT_APP};
    case PE_SETTING_EML_DEFAULT:
        return {IDC_OPTIONS_EML};
    case PE_SETTING_LAYOUT:
        return {IDC_OPTIONS_LAYOUT};
    case PE_SETTING_GROUP_BY_CONVERSATION:
        return {IDC_OPTIONS_THREADS};
    case PE_SETTING_CONVERSATION_ORDER:
        return {IDC_OPTIONS_CONVERSATION_ORDER};
    case PE_SETTING_LIST_PICTURES:
        return {IDC_OPTIONS_LIST_PICTURES, IDC_OPTIONS_LIST_PICTURES_NOTE};
    case PE_SETTING_DARK_MESSAGES:
        return {IDC_OPTIONS_DARK_MESSAGES};
    case PE_SETTING_APPEARANCE:
        return {IDC_OPTIONS_APPEARANCE};
    case PE_SETTING_CHECK_FOR_UPDATES:
        return {IDC_OPTIONS_CHECK_UPDATES};
    case PE_SETTING_SHOW_PREVIEWS:
        return {IDC_OPTIONS_PREVIEWS, IDC_OPTIONS_PREVIEWS_NOTE};
    case PE_SETTING_PDF_PREVIEWS:
        return {IDC_OPTIONS_PDF_PREVIEWS};
    case PE_SETTING_PICTURES_ALWAYS:
        return {IDC_OPTIONS_PICTURES, IDC_OPTIONS_PICTURES_NOTE};
    case PE_SETTING_TRUSTED_SENDERS:
        return {IDC_OPTIONS_TRUSTED};
    case PE_SETTING_SEARCH_ENCRYPTED:
        return {IDC_OPTIONS_SEARCH_ENCRYPTED, IDC_OPTIONS_SEARCH_ENCRYPTED_NOTE};
    case PE_SETTING_KEYSERVER:
        return {IDC_OPTIONS_KEYSERVER, IDC_OPTIONS_KEYSERVER_NOTE};
    case PE_SETTING_DOWNLOAD_AHEAD:
        return {IDC_OPTIONS_DOWNLOAD_AHEAD};
    case PE_SETTING_DOWNLOAD_LIMIT:
        return {IDC_OPTIONS_DOWNLOAD_LIMIT};
    case PE_SETTING_SYNC_PLACE:
        return {IDC_OPTIONS_SYNC_PLACE};
    case PE_SETTING_SYNC_STATUS:
        return {IDC_OPTIONS_SYNC_STATUS};
    case PE_SETTING_SYNC_SET_UP:
        return {IDC_OPTIONS_SYNC_SET_UP};
    case PE_SETTING_SYNC_NOW:
        return {IDC_OPTIONS_SYNC_NOW};
    case PE_SETTING_SYNC_COMPUTERS:
        return {IDC_OPTIONS_SYNC_COMPUTERS};
    case PE_SETTING_SYNC_HISTORY:
        return {IDC_OPTIONS_SYNC_HISTORY};
    case PE_SETTING_SYNC_TURN_OFF:
        return {IDC_OPTIONS_SYNC_TURN_OFF};
    case PE_SETTING_SYNC_ACCOUNTS:
    case PE_SETTING_SYNC_PASSWORDS:
    case PE_SETTING_SYNC_SIGN_INS:
    case PE_SETTING_SYNC_SIGN_IN_APPS:
    case PE_SETTING_SYNC_APP_SECRETS:
    case PE_SETTING_SYNC_CONTACTS:
    case PE_SETTING_SYNC_KEYS:
    case PE_SETTING_SYNC_PRIVATE_KEYS:
    case PE_SETTING_SYNC_RULES:
    case PE_SETTING_SYNC_TRUSTED:
    case PE_SETTING_SYNC_SETTINGS:
    case PE_SETTING_SYNC_PREFERENCES:
        return {IDC_OPTIONS_SYNC_SWITCH + (setting - PE_SETTING_SYNC_ACCOUNTS)};
    case PE_SETTING_COUNT:
        return {};
    }
    return {};
}

// one page's controls laid out: its groups one under the other, each control under the one before it
struct PageBuilder {
    OptionsState& state;
    PeSettingsPage page;
    // the page's area, and where the next control goes
    int left = 0;
    int right = 0;
    int y = 0;
    // the edges of the group's controls
    int x0 = 0;
    int x1 = 0;
    // the column of the lists' labels, the lists to its right; 0 when the labels go above their lists
    int labelColumn = 0;
    // the right edge of the row of buttons going on, the next button to its right; -1 when none is
    int buttonRight = -1;
    int buttonTop = 0;
    // when the controls made now are shown: always, only while sync is on, or only while it is off
    enum class When { Always, SyncOn, SyncOff } when = When::Always;
};

// the space between controls; the indent of the words beside a check box, and of a check box under the one it
// depends on; a group's heading and the space between groups
constexpr int kGap = 6;
constexpr int kCheckIndent = 18;
constexpr int kGroupTop = 20;
constexpr int kGroupGap = 14;
constexpr int kButtonHeight = 25;

HWND AddControl(PageBuilder& b, const wchar_t* className, const std::wstring& text, DWORD style, int id, const RECT& bounds) {
    HWND control = CreateChild(b.state.dialog, className, text.c_str(), style, id, bounds);
    b.state.pages[b.page].push_back(control);
    if (b.when == PageBuilder::When::SyncOn) {
        b.state.syncOnOnly.push_back(control);
    } else if (b.when == PageBuilder::When::SyncOff) {
        b.state.syncOffOnly.push_back(control);
    }
    return control;
}

void EndButtons(PageBuilder& b) {
    b.buttonRight = -1;
}

// a note from `x` to the group's right edge, its words wrapped as an edit control wraps them: a word longer than the
// line is broken rather than cut off
void AddNote(PageBuilder& b, const std::wstring& note, int x, int id) {
    int height = static_cast<int>(MeasureText(note, b.x1 - x, DT_NOPREFIX | DT_EDITCONTROL).cy);
    AddControl(b, L"STATIC", note, SS_LEFT | SS_NOPREFIX | SS_EDITCONTROL, id, {x, b.y, b.x1, b.y + height});
    b.y += height;
}

// a control's note, if it has one, under it from `x`; then the space before the next control
void EndRow(PageBuilder& b, const PeSettingInfo& info, int x) {
    if (info.hasNote) {
        b.y += Scale(2);
        AddNote(b, core::T(info.note), x, Ids(info.setting).note);
    }
    b.y += Scale(kGap);
}

// a check box, its words wrapped to the group's width; one that depends on another under it, indented
void AddSwitch(PageBuilder& b, const PeSettingInfo& info) {
    EndButtons(b);
    int x = b.x0 + (info.hasParent ? Scale(kCheckIndent) : 0);
    std::wstring text = core::T(info.label);
    int height = std::max(Scale(16), static_cast<int>(MeasureText(text, b.x1 - x - Scale(kCheckIndent + 2)).cy) + Scale(2));
    HWND box = AddControl(b, L"BUTTON", text, WS_TABSTOP | BS_AUTOCHECKBOX | BS_MULTILINE | BS_TOP, Ids(info.setting).control,
                          {x, b.y, b.x1, b.y + height});
    Button_SetCheck(box, b.state.applied[info.setting] ? BST_CHECKED : BST_UNCHECKED);
    b.state.controls[info.setting] = box;
    b.y += height;
    EndRow(b, info, x + Scale(kCheckIndent - 1));
}

// a drop-down list with its label in the page's column before it (or above it), its note under the list
void AddChoice(PageBuilder& b, const PeSettingInfo& info) {
    EndButtons(b);
    std::wstring label = core::T(info.label);
    int listLeft = b.x0 + b.labelColumn;
    // the label first: its access key moves the focus to the control after it
    if (b.labelColumn) {
        int textHeight = static_cast<int>(MeasureText(label).cy);
        int top = b.y + (b.state.comboHeight - textHeight) / 2;
        AddControl(b, L"STATIC", label, SS_LEFT, 0, {b.x0, top, listLeft - Scale(kGap), top + textHeight});
    } else {
        int height = static_cast<int>(MeasureText(label, b.x1 - b.x0).cy);
        AddControl(b, L"STATIC", label, SS_LEFT, 0, {b.x0, b.y, b.x1, b.y + height});
        b.y += height + Scale(3);
    }
    HWND list = AddControl(b, L"COMBOBOX", L"", WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST, Ids(info.setting).control,
                           {listLeft, b.y, b.x1, b.y + Scale(200)});
    for (const std::wstring& item : b.state.items[info.setting]) {
        SendMessageW(list, CB_ADDSTRING, 0, reinterpret_cast<LPARAM>(item.c_str()));
    }
    SendMessageW(list, CB_SETCURSEL, static_cast<WPARAM>(b.state.applied[info.setting]), 0);
    b.state.controls[info.setting] = list;
    b.y += b.state.comboHeight;
    EndRow(b, info, listLeft);
}

// a push button as wide as its words, beside the button before it while they fit on the row, else under it
void AddButton(PageBuilder& b, const PeSettingInfo& info) {
    std::wstring text = core::T(info.label);
    int width = ButtonWidth({text});
    if (b.buttonRight < 0 || b.buttonRight + Scale(kGap) + width > b.x1) {
        b.buttonRight = b.x0 - Scale(kGap);
        b.buttonTop = b.y;
        b.y += Scale(kButtonHeight) + Scale(kGap);
    }
    int x = b.buttonRight + Scale(kGap);
    b.state.controls[info.setting] =
        AddControl(b, L"BUTTON", text, WS_TABSTOP, Ids(info.setting).control, {x, b.buttonTop, x + width, b.buttonTop + Scale(kButtonHeight)});
    b.buttonRight = x + width;
}

// a value the core words (where sync syncs through, how it went) beside its label, the labels a column as wide as the
// longest of the group's: the place on one line, shortened in the middle of its path; the status wrapped on two
void AddStatus(PageBuilder& b, const PeSettingInfo& info) {
    EndButtons(b);
    int column = 0;
    for (const PeSettingInfo& other : kSettings) {
        if (other.group == info.group && other.kind == PE_SETTING_KIND_STATUS) {
            column = std::max(column, static_cast<int>(MeasureText(core::T(other.label)).cx));
        }
    }
    column += Scale(kGap) + Scale(4);
    int line = static_cast<int>(MeasureText(L"Ag").cy);
    bool place = info.setting == PE_SETTING_SYNC_PLACE;
    int height = place ? line : 2 * line;
    AddControl(b, L"STATIC", core::T(info.label), SS_LEFT | SS_NOPREFIX, 0, {b.x0, b.y, b.x0 + column, b.y + line});
    DWORD style = SS_LEFT | SS_NOPREFIX | (place ? SS_PATHELLIPSIS : SS_EDITCONTROL);
    b.state.controls[info.setting] = AddControl(b, L"STATIC", L"", style, Ids(info.setting).control, {b.x0 + column, b.y, b.x1, b.y + height});
    b.y += height + Scale(kGap);
}

void AddSetting(PageBuilder& b, const PeSettingInfo& info) {
    switch (info.kind) {
    case PE_SETTING_KIND_SWITCH:
        AddSwitch(b, info);
        return;
    case PE_SETTING_KIND_CHOICE:
        AddChoice(b, info);
        return;
    case PE_SETTING_KIND_BUTTON:
        AddButton(b, info);
        return;
    case PE_SETTING_KIND_STATUS:
        AddStatus(b, info);
        return;
    }
}

// the What to sync check boxes: shown while sync is on; on the Sync group, Set Up Sync only while it is off, and the
// rest only while it is on
PageBuilder::When SyncWhen(const PeSettingInfo& info) {
    if (info.group == PE_SETTINGS_GROUP_SYNC_WHAT) {
        return PageBuilder::When::SyncOn;
    }
    if (info.group != PE_SETTINGS_GROUP_SYNC) {
        return PageBuilder::When::Always;
    }
    return info.setting == PE_SETTING_SYNC_SET_UP ? PageBuilder::When::SyncOff : PageBuilder::When::SyncOn;
}

// a group of many check boxes in two columns: the setting the second column starts with, at a check box of its own
// (not one under another) past the middle; PE_SETTING_COUNT for one column
PeSetting SecondColumn(const PeSettingsGroupInfo& group) {
    std::vector<const PeSettingInfo*> switches;
    for (const PeSettingInfo& info : kSettings) {
        if (info.group == group.group && info.kind == PE_SETTING_KIND_SWITCH) {
            switches.push_back(&info);
        }
    }
    if (switches.size() <= 8) {
        return PE_SETTING_COUNT;
    }
    for (size_t i = switches.size() / 2; i < switches.size(); i++) {
        if (!switches[i]->hasParent) {
            return switches[i]->setting;
        }
    }
    return PE_SETTING_COUNT;
}

// a group in a group box titled by it, its controls inside; the page's one untitled group without a box, as its tab
// titles it. The group's note at its end
void AddGroup(PageBuilder& b, const PeSettingsGroupInfo& group) {
    HWND box = nullptr;
    int top = b.y;
    // a titled group is a heading over its controls (look.cpp draws its group box so), in line with them
    b.x0 = b.left;
    b.x1 = b.right;
    b.when = group.group == PE_SETTINGS_GROUP_SYNC_WHAT ? PageBuilder::When::SyncOn : PageBuilder::When::Always;
    if (group.titled) {
        box = AddControl(b, L"BUTTON", core::T(group.label), BS_GROUPBOX, 0, {b.left, top, b.right, top + Scale(kGroupTop)});
        b.y = top + Scale(kGroupTop);
    }
    // the Sync group says what sync is for first, over Set Up Sync or the state and buttons
    bool noteFirst = group.group == PE_SETTINGS_GROUP_SYNC;
    if (group.hasNote && noteFirst) {
        AddNote(b, core::T(group.note), b.x0, IDC_OPTIONS_SYNC_NOTE);
        b.y += Scale(kGroupGap);
    }
    int settingsTop = b.y, columnTop = b.y, firstColumnEnd = 0, right = b.x1;
    PeSetting second = SecondColumn(group);
    for (const PeSettingInfo& info : kSettings) {
        if (info.group != group.group) {
            continue;
        }
        b.when = SyncWhen(info);
        if (info.setting == second) {
            // the columns side by side, the gap between them the indent of a check box's words
            firstColumnEnd = b.y;
            b.y = columnTop;
            b.x0 = (b.x0 + right) / 2 + Scale(kGap);
            b.x1 = right;
        } else if (second != PE_SETTING_COUNT && b.y == columnTop) {
            b.x1 = (b.x0 + right) / 2 - Scale(kGap);
        }
        if (info.setting == PE_SETTING_SYNC_SET_UP) {
            // in the place of the rows shown while sync is on, as it is shown only while sync is off
            int below = b.y;
            b.y = settingsTop;
            AddButton(b, info);
            EndButtons(b);
            b.y = below;
            continue;
        }
        AddSetting(b, info);
    }
    b.y = std::max(b.y, firstColumnEnd);
    b.x0 = b.left;
    b.x1 = right;
    EndButtons(b);
    b.when = group.group == PE_SETTINGS_GROUP_SYNC_WHAT ? PageBuilder::When::SyncOn : PageBuilder::When::Always;
    if (group.hasNote && !noteFirst) {
        int id = group.group == PE_SETTINGS_GROUP_DOWNLOADING ? IDC_OPTIONS_DOWNLOAD_NOTE
                 : group.group == PE_SETTINGS_GROUP_SYNC_WHAT ? IDC_OPTIONS_SYNC_WHAT_NOTE
                                                               : 0;
        AddNote(b, core::T(group.note), b.x0, id);
        b.y += Scale(kGap);
    }
    // no space after the last control: the gap to the next group follows
    b.y -= Scale(kGap);
    if (box) {
        MoveWindow(box, b.left, top, b.right - b.left, b.y - top, FALSE);
    }
    b.y += Scale(kGroupGap);
}

// the labels' column of a page's lists, `width` wide: as wide as the longest label, unless that leaves less than a
// minimum for the lists or too little for a list's longest entry, when the labels go above them (0). The lists' words
// are filled in on the way
int LabelColumn(OptionsState& state, PeSettingsPage page, int width) {
    int widest = 0, room = Scale(160);
    for (const PeSettingInfo& info : kSettings) {
        if (info.page != page || info.kind != PE_SETTING_KIND_CHOICE) {
            continue;
        }
        state.items[info.setting] = ChoiceItems(state, info.setting);
        widest = std::max(widest, static_cast<int>(MeasureText(core::T(info.label)).cx));
        room = std::max(room, LabelWidth(state.items[info.setting], 0, 0) + GetSystemMetrics(SM_CXVSCROLL) + Scale(8));
    }
    int column = widest + Scale(kGap) + Scale(4);
    return width - column >= room ? column : 0;
}

// page `page` built from `top` down between left and right; the bottom of its last group
int BuildPage(OptionsState& state, PeSettingsPage page, int left, int right, int top) {
    PageBuilder b{state, page};
    b.left = left;
    b.right = right;
    b.y = top;
    b.labelColumn = LabelColumn(state, page, right - left);
    for (const PeSettingsGroupInfo& group : kSettingsGroups) {
        if (group.page == page) {
            AddGroup(b, group);
        }
    }
    return b.y - Scale(kGroupGap);
}

// Ctrl+Tab and Ctrl+PageDown to the next page, Ctrl+Shift+Tab and Ctrl+PageUp to the one before, as in a property
// sheet; true when the key was one of them
bool PageKey(OptionsState& state, WPARAM key) {
    if (GetKeyState(VK_CONTROL) >= 0) {
        return false;
    }
    int step = 0;
    if (key == VK_TAB) {
        step = GetKeyState(VK_SHIFT) < 0 ? -1 : 1;
    } else if (key == VK_NEXT) {
        step = 1;
    } else if (key == VK_PRIOR) {
        step = -1;
    }
    if (step == 0) {
        return false;
    }
    ShowPage(state, (TabCtrl_GetCurSel(state.tabs) + step + PE_SETTINGS_PAGE_COUNT) % PE_SETTINGS_PAGE_COUNT);
    return true;
}

// the Sync tab as sync is now: on or off, where it syncs through and how it went, Sync Now off while a sync runs, and
// What to sync as the core has it (a check box changed and not applied yet keeps what the user chose)
void RefreshSync(OptionsState& state) {
    SyncState sync(pe_settings_sync_state(state.core));
    const PeSyncState* now = pe_settings_sync_state_get(sync.get());
    if (!now) {
        return;
    }
    state.syncOn = now->on;
    SetWindowTextW(state.controls[PE_SETTING_SYNC_PLACE], Text(now->place).c_str());
    SetWindowTextW(state.controls[PE_SETTING_SYNC_STATUS], Text(now->status).c_str());
    HWND syncNow = state.controls[PE_SETTING_SYNC_NOW];
    if (now->busy && GetFocus() == syncNow) {
        SetFocus(state.controls[PE_SETTING_SYNC_COMPUTERS]);
    }
    EnableWindow(syncNow, !now->busy);
    PeSyncChoice choice = now->on ? now->choice : pe_sync_choice_default();
    for (const PeSettingInfo& info : kSettings) {
        bool* flag = SyncChoiceFlag(choice, info.setting);
        if (!flag) {
            continue;
        }
        HWND box = state.controls[info.setting];
        if (Checked(box) == (state.applied[info.setting] != 0)) {
            Button_SetCheck(box, *flag ? BST_CHECKED : BST_UNCHECKED);
        }
        state.applied[info.setting] = *flag ? 1 : 0;
    }
    ShowPage(state, TabCtrl_GetCurSel(state.tabs));
    UpdateOptions(state);
}

// Turn Off Sync, asked first, the safe answer the default
void TurnOffSync(OptionsState& state) {
    if (Ask(state.dialog, core::Title(PE_TEXT_UI_SYNC_TURN_OFF), core::T(PE_TEXT_UI_SYNC_TURN_OFF_ASK), core::T(PE_TEXT_UI_SYNC_TURN_OFF_BUTTON),
            core::T(PE_TEXT_UI_CANCEL), true)) {
        pe_settings_sync_turn_off(state.core);
        RefreshSync(state);
        SetFocus(state.controls[PE_SETTING_SYNC_SET_UP]);
    }
}

void OptionsCommand(OptionsState& state, WORD id, WORD code) {
    switch (id) {
    case IDOK:
        // the restart is asked once the window is closed
        state.language = ApplyOptions(state);
        state.accepted = true;
        state.done = true;
        return;
    case IDCANCEL:
        // what Apply set stays; the senders removed since are trusted still
        state.done = true;
        return;
    case IDC_OPTIONS_APPLY:
        if (ChooseLanguage(state.dialog, ApplyOptions(state))) {
            state.restart = true;
            state.done = true;
        }
        return;
    case IDC_OPTIONS_TRUSTED:
        TrustedSendersDialog(state.dialog, state.core, state.untrusted);
        UpdateOptions(state);
        return;
    case IDC_OPTIONS_EML:
        MakeDefaultEmlApp(state.dialog);
        return;
    case IDC_OPTIONS_DEFAULT_APP:
        MakeDefaultMailApp(state.dialog);
        return;
    case IDC_OPTIONS_SYNC_SET_UP:
        if (SetUpSyncDialog(state.dialog, state.core)) {
            RefreshSync(state);
            SetFocus(state.controls[PE_SETTING_SYNC_NOW]);
        }
        return;
    case IDC_OPTIONS_SYNC_NOW:
        pe_settings_sync_now(state.core);
        RefreshSync(state);
        return;
    case IDC_OPTIONS_SYNC_COMPUTERS:
        SyncComputersDialog(state.dialog, state.core);
        return;
    case IDC_OPTIONS_SYNC_HISTORY:
        SyncHistoryDialog(state.dialog, state.core);
        return;
    case IDC_OPTIONS_SYNC_TURN_OFF:
        TurnOffSync(state);
        return;
    }
    if (code == BN_CLICKED || code == CBN_SELCHANGE) {
        UpdateOptions(state);
    }
}

LRESULT CALLBACK OptionsProc(HWND hwnd, UINT message, WPARAM wParam, LPARAM lParam) {
    auto* state = reinterpret_cast<OptionsState*>(GetWindowLongPtrW(hwnd, GWLP_USERDATA));
    if (!state) {
        return DefWindowProcW(hwnd, message, wParam, lParam);
    }
    switch (message) {
    case WM_CLOSE:
        OptionsCommand(*state, IDCANCEL, 0);
        return 0;
    case WM_COMMAND:
        OptionsCommand(*state, LOWORD(wParam), HIWORD(wParam));
        return 0;
    case WM_NOTIFY: {
        auto* header = reinterpret_cast<NMHDR*>(lParam);
        if (header->hwndFrom == state->tabs && header->code == TCN_SELCHANGE) {
            ShowPage(*state, TabCtrl_GetCurSel(state->tabs));
        }
        return 0;
    }
    case WM_MODAL_KEY:
        return PageKey(*state, wParam);
    case WM_CTLCOLORSTATIC:
    case WM_CTLCOLORBTN:
        // the pages' controls lie on the tab strip's pane, OK, Cancel and Apply on the dialog's face
        if (int id = GetDlgCtrlID(reinterpret_cast<HWND>(lParam)); id != IDOK && id != IDCANCEL && id != IDC_OPTIONS_APPLY) {
            return TabPaneColor(reinterpret_cast<HDC>(wParam));
        }
        if (message == WM_CTLCOLORSTATIC) {
            return ButtonFaceColor(reinterpret_cast<HDC>(wParam));
        }
        break;
    }
    return DefWindowProcW(hwnd, message, wParam, lParam);
}

// the height of a drop-down list in the dialog font, from one made and thrown away
int ComboHeight(HWND dialog) {
    HWND probe = CreateChild(dialog, L"COMBOBOX", L"", CBS_DROPDOWNLIST, 0, {0, 0, Scale(100), Scale(200)});
    RECT bounds;
    GetWindowRect(probe, &bounds);
    DestroyWindow(probe);
    return bounds.bottom - bounds.top;
}

// the window's client area made `width` by `height`, its center where it was
void ResizeClient(HWND window, int width, int height) {
    RECT frame = {0, 0, width, height};
    AdjustWindowRectEx(&frame, static_cast<DWORD>(GetWindowLongPtrW(window, GWL_STYLE)), FALSE,
                       static_cast<DWORD>(GetWindowLongPtrW(window, GWL_EXSTYLE)));
    RECT now;
    GetWindowRect(window, &now);
    int outerWidth = frame.right - frame.left, outerHeight = frame.bottom - frame.top;
    int x = (now.left + now.right - outerWidth) / 2, y = (now.top + now.bottom - outerHeight) / 2;
    SetWindowPos(window, nullptr, x, y, outerWidth, outerHeight, SWP_NOZORDER | SWP_NOACTIVATE);
}

// the width of the Options window's client area, whatever the language: long words wrap
constexpr int kOptionsWidth = 432;

// the tab strip with a tab for each page, every page's controls on it, and OK, Cancel and Apply at the bottom right;
// the window as tall as the tallest page
void BuildOptions(OptionsState& state) {
    HWND dialog = state.dialog;
    int pad = Scale(8), width = Scale(kOptionsWidth);
    state.comboHeight = ComboHeight(dialog);
    RECT tabBounds = {pad, pad, width - pad, pad + Scale(400)};
    // the pages' controls are its siblings, laid over its pane: it goes under them below
    state.tabs = CreateChild(dialog, WC_TABCONTROLW, nullptr, WS_CLIPSIBLINGS | WS_TABSTOP, IDC_OPTIONS_TABS, tabBounds);
    for (const PeSettingsPageInfo& page : kSettingsPages) {
        std::wstring label = core::Plain(page.label);
        TCITEMW item = {};
        item.mask = TCIF_TEXT;
        item.pszText = label.data();
        TabCtrl_InsertItem(state.tabs, static_cast<int>(page.page), &item);
    }
    RECT display = tabBounds;
    TabCtrl_AdjustRect(state.tabs, FALSE, &display);
    int inset = Scale(8), bottom = 0;
    for (const PeSettingsPageInfo& page : kSettingsPages) {
        bottom = std::max(bottom, BuildPage(state, page.page, display.left + inset, display.right - inset, display.top + inset));
    }
    // the tab strip's frame under the tallest page, and under the pages' controls in the Z order too: made first, it was
    // over them, so its WS_CLIPSIBLINGS left them out of nothing and every time it drew again (a tab under the mouse) it
    // painted its pane over the whole page. It keeps the focus first (RunModal), and Tab still reaches it between Apply
    // and the page
    tabBounds.bottom = bottom + inset + (tabBounds.bottom - display.bottom);
    SetWindowPos(state.tabs, HWND_BOTTOM, tabBounds.left, tabBounds.top, tabBounds.right - tabBounds.left, tabBounds.bottom - tabBounds.top,
                 SWP_NOACTIVATE | SWP_NOREDRAW);
    std::wstring ok = core::T(PE_TEXT_UI_OK), cancel = core::T(PE_TEXT_UI_CANCEL), apply = core::T(PE_TEXT_UI_APPLY);
    int buttonWidth = ButtonWidth({ok, cancel, apply}), top = tabBounds.bottom + Scale(8);
    int x = width - pad - 3 * buttonWidth - 2 * Scale(kGap);
    const std::pair<int, const std::wstring*> buttons[] = {{IDOK, &ok}, {IDCANCEL, &cancel}, {IDC_OPTIONS_APPLY, &apply}};
    for (const auto& [id, text] : buttons) {
        CreateChild(dialog, L"BUTTON", text->c_str(), WS_TABSTOP | (id == IDOK ? BS_DEFPUSHBUTTON : 0), id,
                    {x, top, x + buttonWidth, top + Scale(kButtonHeight)});
        x += buttonWidth + Scale(kGap);
    }
    ResizeClient(dialog, width, top + Scale(kButtonHeight) + pad);
    // nothing to apply yet; the settings that depend on another enabled by it; the Sync tab as sync is
    TabCtrl_SetCurSel(state.tabs, PE_SETTINGS_PAGE_GENERAL);
    RefreshSync(state);
}

}  // namespace

void StartLanguage(const std::wstring& forced) {
    std::wstring code = !forced.empty() ? forced : GetTextPreference(kLanguagePreference);
    if (code.empty()) {
        code = SystemLanguage();
    }
    core::SetLanguage(code);
}

bool OptionsDialog(HWND owner, PeCore* core, const WindowOptions& window, const std::function<void(const WindowOptions&)>& apply) {
    HelpScope help("options");
    RegisterDialogClass(kOptionsClass, OptionsProc);
    OptionsState state;
    state.core = core;
    state.languages = Languages();
    for (const PeSettingInfo& info : kSettings) {
        state.applied[info.setting] = CurrentValue(state, info.setting, window);
    }
    state.applyWindow = apply;
    state.dialog = CreateModalWindow(owner, kOptionsClass, core::Title(PE_TEXT_CMD_OPTIONS).c_str(), Scale(kOptionsWidth), Scale(400));
    BuildOptions(state);
    SetWindowLongPtrW(state.dialog, GWLP_USERDATA, reinterpret_cast<LONG_PTR>(&state));
    g_openOptions = &state;
    RunModal(state.dialog, state.tabs, state.done);
    g_openOptions = nullptr;
    if (state.restart) {
        return true;
    }
    return state.accepted && ChooseLanguage(owner, state.language);
}

bool ChooseLanguage(HWND owner, const std::wstring& code) {
    if (code == GetTextPreference(kLanguagePreference)) {
        return false;
    }
    SetTextPreference(kLanguagePreference, code);
    // the language the windows will have, and whether that is the one they have now
    std::wstring next = code.empty() ? SystemLanguage() : code;
    core::String current(pe_language());
    if (current && next == Text(current.get())) {
        return false;
    }
    std::vector<Language> languages = Languages();
    auto found = std::find_if(languages.begin(), languages.end(), [&](const Language& l) { return l.code == next; });
    return AskRestart(owner, found != languages.end() ? found->name : next);
}

void OptionsPdfPreviewsOff() {
    if (!g_openOptions) {
        return;
    }
    // off as set, so OK and Apply do not turn it on again unasked
    g_openOptions->applied[PE_SETTING_PDF_PREVIEWS] = 0;
    Button_SetCheck(g_openOptions->controls[PE_SETTING_PDF_PREVIEWS], BST_UNCHECKED);
    UpdateOptions(*g_openOptions);
}

void OptionsSyncChanged() {
    if (g_openOptions && g_openOptions->dialog) {
        RefreshSync(*g_openOptions);
    }
}

void MakeDefaultMailApp(HWND owner) {
    if (OpensWithUs(L"mailto", AT_URLPROTOCOL, kMailtoClass)) {
        Tell(owner, core::T(PE_TEXT_UI_DEFAULT_APP_IS));
    } else if (!Registered()) {
        Tell(owner, core::T(PE_TEXT_WIN_DEFAULT_APP_NOT_INSTALLED));
    } else {
        Tell(owner, core::T(PE_TEXT_WIN_DEFAULT_APP_SETTINGS));
        OpenDefaultAppsSettings(owner);
    }
}
