// The check for a new version of the copy the installer installed (pe-core updates.rs): by itself once a day while
// Options' Check for updates automatically is on, its news in a notification, and Help > Check for Updates, its answer
// in a dialog. The Download button opens the release's page in the browser; the user runs the installer from there,
// which updates the copy in place. A copy from the Microsoft Store has neither: the Store updates it.
#include "app.h"
#include "webview.h"

#include <appmodel.h>

#include <string>

namespace {

const wchar_t* kAppName = L"Inbox Classic";

// the check of Help > Check for Updates under way: its answer is shown whatever it is
uint64_t g_asked = 0;

// the newer version a notification told of and its release's page, for a click on the notification
std::wstring g_version;
std::wstring g_page;

std::wstring Owned(char* text) {
    core::String owned(text);
    return owned ? core::Widen(owned.get()) : std::wstring();
}

}  // namespace

bool StoreCopy() {
    UINT32 length = 0;
    return GetCurrentPackageFullName(&length, nullptr) != APPMODEL_ERROR_NO_PACKAGE;
}

std::wstring StoreAppId() {
    UINT32 length = 0;
    if (GetCurrentApplicationUserModelId(&length, nullptr) != ERROR_INSUFFICIENT_BUFFER || length == 0) {
        return {};
    }
    std::wstring id(length, L'\0');
    if (GetCurrentApplicationUserModelId(&length, id.data()) != ERROR_SUCCESS) {
        return {};
    }
    // the length counts the closing NUL
    id.resize(length - 1);
    return id;
}

void CheckForUpdates(PeCore* core, bool asked) {
    if (StoreCopy()) {
        return;
    }
    uint64_t request = pe_update_check_start(core, asked);
    if (asked) {
        g_asked = request;
    }
}

void ShowUpdate(HWND owner) {
    if (g_version.empty()) {
        return;
    }
    std::wstring text = core::T(PE_TEXT_WIN_UPDATE_AVAILABLE_TITLE, {{"version", g_version}}) + L"\n\n" +
                        core::T(PE_TEXT_WIN_UPDATE_AVAILABLE, {{"current", core::Version()}});
    if (Ask(owner, kAppName, text, core::T(PE_TEXT_WIN_UPDATE_DOWNLOAD), core::T(PE_TEXT_UI_CLOSE))) {
        // the browser; a test run logs it instead (--opened-files-log)
        webview::OpenExternally(g_page.c_str());
    }
}

void UpdateChecked(HWND main, PeCore* core, uint64_t request) {
    PeUpdateCheck found = pe_update_check_result(core, request);
    std::wstring version = Owned(found.version);
    std::wstring page = Owned(found.page);
    bool asked = request == g_asked;
    if (asked) {
        g_asked = 0;
    }
    if (!found.tell) {
        return;
    }
    switch (found.state) {
    case PE_UPDATE_STATE_AVAILABLE:
        g_version = version;
        g_page = page;
        if (asked) {
            ShowUpdate(main);
        } else {
            TrayNotifyUpdate(main, core::T(PE_TEXT_WIN_UPDATE_AVAILABLE_TITLE, {{"version", version}}),
                             core::T(PE_TEXT_WIN_UPDATE_NOTIFY));
        }
        return;
    case PE_UPDATE_STATE_CURRENT:
        MessageBoxApp(main, core::T(PE_TEXT_WIN_UPDATE_CURRENT, {{"version", core::Version()}}).c_str(), kAppName,
                      MB_OK | MB_ICONINFORMATION);
        return;
    case PE_UPDATE_STATE_FAILED:
        MessageBoxApp(main, core::T(PE_TEXT_WIN_UPDATE_FAILED).c_str(), kAppName, MB_OK | MB_ICONWARNING);
        return;
    case PE_UPDATE_STATE_UNKNOWN:
        return;
    }
}
