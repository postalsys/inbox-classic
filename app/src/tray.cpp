// The notification area and the taskbar: the app's icon in the tray while it runs (the main window hides there when
// closed), its tooltip and a count on the taskbar button saying how many messages are unread in the Inboxes, and a
// Windows notification when new mail comes in. Nothing here reads mail: the core gives the count and the words.
#include "app.h"

#include <shellapi.h>
#include <shobjidl.h>
#include <wrl/client.h>

#include <algorithm>
#include <functional>
#include <string>
#include <vector>

namespace {

constexpr UINT kTrayId = 1;

// Explorer started again (the icon has to be added again), and the taskbar button is there (its overlay can be set)
UINT g_taskbarCreated = 0;
UINT g_buttonCreated = 0;
Microsoft::WRL::ComPtr<ITaskbarList3> g_taskbar;
HICON g_badge = nullptr;
// what SetOverlayIcon said the last time
HRESULT g_badgeResult = S_OK;
uint64_t g_unread = 0;
// the message a click on the last notification opens, or the account whose sign-in it was about
int64_t g_noteFolder = 0;
uint64_t g_noteUid = 0;
int64_t g_noteAccount = 0;
// the notification shown last is about a new version
bool g_noteUpdate = false;
// the accounts' state: how many need a sign-in (the warning sign on the icon while above 0) and the core's words for
// all of them, and the icon with the sign
uint32_t g_signIn = 0;
std::wstring g_accountsStatus;
HICON g_attentionIcon = nullptr;

NOTIFYICONDATAW Data(HWND main) {
    NOTIFYICONDATAW data = {sizeof(data)};
    data.hWnd = main;
    data.uID = kTrayId;
    return data;
}

std::wstring UnreadText(uint64_t unread);

// the icon's tooltip: the unread count, and what is wrong with an account
void SetTip(NOTIFYICONDATAW& data) {
    data.uFlags |= NIF_TIP | NIF_SHOWTIP;
    std::wstring tip = L"Inbox Classic\n" + UnreadText(g_unread);
    if (!g_accountsStatus.empty()) {
        tip += L"\n" + g_accountsStatus;
    }
    wcsncpy_s(data.szTip, tip.c_str(), _TRUNCATE);
}

// a small icon of the window's DPI (16 pixels at 100%) drawn by `draw` into a clear 32-bit bitmap (`dc`, its pixels
// `bits`, `size` square); nullptr when it could not be made
HICON SmallIcon(HWND main, const std::function<void(HDC dc, uint32_t* bits, int size)>& draw) {
    int size = GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForWindow(main));
    BITMAPINFO info = {};
    info.bmiHeader = {sizeof(BITMAPINFOHEADER), size, -size, 1, 32, BI_RGB};
    void* bits = nullptr;
    HDC screen = GetDC(nullptr);
    HDC dc = CreateCompatibleDC(screen);
    ReleaseDC(nullptr, screen);
    HBITMAP color = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &bits, nullptr, 0);
    if (!color) {
        DeleteDC(dc);
        return nullptr;
    }
    HGDIOBJ oldBitmap = SelectObject(dc, color);
    draw(dc, static_cast<uint32_t*>(bits), size);
    GdiFlush();
    SelectObject(dc, oldBitmap);
    DeleteDC(dc);
    HBITMAP mask = CreateBitmap(size, size, 1, 1, nullptr);
    ICONINFO icon = {TRUE, 0, 0, mask, color};
    HICON made = CreateIconIndirect(&icon);
    DeleteObject(mask);
    DeleteObject(color);
    return made;
}

// the app's small icon with the system's warning sign over its bottom right corner, as Explorer marks a file: for the
// notification area while an account needs a sign-in
HICON AttentionIcon(HWND main) {
    return SmallIcon(main, [](HDC dc, uint32_t*, int size) {
        // both drawn with their own transparency onto the clear bitmap, which keeps it
        DrawIconEx(dc, 0, 0, AppIcon(true), size, size, 0, nullptr, DI_NORMAL);
        int sign = (size * 5 + 4) / 8;
        DrawIconEx(dc, size - sign, size - sign, WarningIcon(size), sign, sign, 0, nullptr, DI_NORMAL);
    });
}

// the icon of the notification area as the accounts are: with the warning sign while one needs a sign-in
HICON TrayIcon(HWND main) {
    if (g_signIn == 0) {
        return AppIcon(true);
    }
    if (!g_attentionIcon) {
        g_attentionIcon = AttentionIcon(main);
    }
    return g_attentionIcon ? g_attentionIcon : AppIcon(true);
}

std::wstring UnreadText(uint64_t unread) {
    if (unread == 0) {
        return core::T(PE_TEXT_WIN_NO_UNREAD);
    }
    return core::T(PE_TEXT_WIN_UNREAD_MESSAGES, {{"count", std::to_wstring(unread)}});
}

// the number's coverage, 0 to 255, in a `size` square: drawn white on black with grayscale smoothing (no ClearType,
// whose colored edges would show on the red) as large as fits, bold, then moved so its ink is in the middle
std::vector<uint8_t> CountCoverage(const std::wstring& text, int size) {
    std::vector<uint8_t> coverage(static_cast<size_t>(size) * size, 0);
    // drawn in a larger bitmap first, its ink's bounds then found
    int room = size * 2;
    BITMAPINFO info = {};
    info.bmiHeader = {sizeof(BITMAPINFOHEADER), room, -room, 1, 32, BI_RGB};
    void* bits = nullptr;
    HDC dc = CreateCompatibleDC(nullptr);
    HBITMAP bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &bits, nullptr, 0);
    if (!bitmap) {
        DeleteDC(dc);
        return coverage;
    }
    HGDIOBJ oldBitmap = SelectObject(dc, bitmap);
    // the largest bold Segoe UI whose words leave a pixel each side (a tenth at larger sizes)
    int margin = std::max(1, size / 10);
    HFONT font = nullptr;
    for (int height = size * 3 / 4; height >= 6; height--) {
        HFONT tried = CreateFontW(-height, 0, 0, 0, FW_BOLD, FALSE, FALSE, FALSE, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS,
                                  CLIP_DEFAULT_PRECIS, ANTIALIASED_QUALITY, DEFAULT_PITCH, L"Segoe UI");
        HGDIOBJ old = SelectObject(dc, tried);
        SIZE extent = {};
        GetTextExtentPoint32W(dc, text.c_str(), static_cast<int>(text.size()), &extent);
        SelectObject(dc, old);
        if (extent.cx <= size - 2 * margin || height == 6) {
            font = tried;
            break;
        }
        DeleteObject(tried);
    }
    HGDIOBJ oldFont = SelectObject(dc, font);
    SetTextColor(dc, RGB(0xFF, 0xFF, 0xFF));
    SetBkColor(dc, RGB(0, 0, 0));
    SetBkMode(dc, OPAQUE);
    RECT area = {0, 0, room, room};
    DrawTextW(dc, text.c_str(), -1, &area, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
    GdiFlush();
    // the green channel as coverage (white on black: all three alike); the ink's bounds
    auto* pixels = static_cast<const uint32_t*>(bits);
    int left = room, top = room, right = -1, bottom = -1;
    for (int y = 0; y < room; y++) {
        for (int x = 0; x < room; x++) {
            if ((pixels[y * room + x] >> 8) & 0xFF) {
                left = std::min(left, x), right = std::max(right, x);
                top = std::min(top, y), bottom = std::max(bottom, y);
            }
        }
    }
    if (right >= 0) {
        // whole pixels only, so the strokes stay sharp
        int dx = (size - (right - left + 1)) / 2 - left, dy = (size - (bottom - top + 1) + 1) / 2 - top;
        for (int y = top; y <= bottom; y++) {
            for (int x = left; x <= right; x++) {
                int tx = x + dx, ty = y + dy;
                if (tx >= 0 && ty >= 0 && tx < size && ty < size) {
                    coverage[static_cast<size_t>(ty) * size + tx] = static_cast<uint8_t>((pixels[y * room + x] >> 8) & 0xFF);
                }
            }
        }
    }
    SelectObject(dc, oldFont);
    DeleteObject(font);
    SelectObject(dc, oldBitmap);
    DeleteObject(bitmap);
    DeleteDC(dc);
    return coverage;
}

// the count, white on a red rounded square filling the icon, for the taskbar button; every pixel's coverage computed
// (look::badge), so its corners and the number's edges are smooth at any scale
std::vector<uint32_t> BadgePixels(int size, uint64_t count) {
    std::wstring text = count > 99 ? L"99+" : std::to_wstring(count);
    std::vector<uint8_t> ink = CountCoverage(text, size);
    std::vector<uint32_t> pixels(ink.size());
    double radius = look::badge::Radius(size);
    for (int y = 0; y < size; y++) {
        for (int x = 0; x < size; x++) {
            size_t i = static_cast<size_t>(y) * size + x;
            pixels[i] = look::badge::Pixel(look::badge::Coverage(size, radius, x, y), ink[i]);
        }
    }
    return pixels;
}

HICON Badge(HWND main, uint64_t count) {
    return SmallIcon(main, [count](HDC, uint32_t* pixel, int size) {
        std::vector<uint32_t> pixels = BadgePixels(size, count);
        std::copy(pixels.begin(), pixels.end(), pixel);
    });
}

void Add(HWND main) {
    NOTIFYICONDATAW data = Data(main);
    data.uFlags = NIF_MESSAGE | NIF_ICON;
    data.uCallbackMessage = WM_TRAY;
    data.hIcon = TrayIcon(main);
    SetTip(data);
    Shell_NotifyIconW(NIM_ADD, &data);
    data.uVersion = NOTIFYICON_VERSION_4;
    Shell_NotifyIconW(NIM_SETVERSION, &data);
}

void ShowBadge(HWND main) {
    if (!g_taskbar) {
        return;
    }
    if (g_badge) {
        DestroyIcon(g_badge);
        g_badge = nullptr;
    }
    if (g_unread > 0) {
        g_badge = Badge(main, g_unread);
    }
    // none clears it; the description is what a screen reader says of the button
    g_badgeResult = g_taskbar->SetOverlayIcon(main, g_badge, g_unread > 0 ? UnreadText(g_unread).c_str() : L"");
}

}  // namespace

void TrayCreate(HWND main) {
    g_taskbarCreated = RegisterWindowMessageW(L"TaskbarCreated");
    g_buttonCreated = RegisterWindowMessageW(L"TaskbarButtonCreated");
    Add(main);
}

void TrayRemove(HWND main) {
    NOTIFYICONDATAW data = Data(main);
    Shell_NotifyIconW(NIM_DELETE, &data);
    if (g_badge) {
        DestroyIcon(g_badge);
        g_badge = nullptr;
    }
    g_taskbar.Reset();
    if (g_attentionIcon) {
        DestroyIcon(g_attentionIcon);
        g_attentionIcon = nullptr;
    }
}

void TrayCount(HWND main, uint64_t unread) {
    if (unread == g_unread) {
        return;
    }
    g_unread = unread;
    NOTIFYICONDATAW data = Data(main);
    SetTip(data);
    Shell_NotifyIconW(NIM_MODIFY, &data);
    ShowBadge(main);
}

int64_t TrayBadge() {
    if (!g_taskbar) {
        return -1;
    }
    if (FAILED(g_badgeResult)) {
        return -2;
    }
    return g_badge ? static_cast<int64_t>(g_unread) : 0;
}

bool TrayBadgeSheet(const std::wstring& path) {
    // the badge of 1, 12 and 99+ at 100, 125, 150 and 200 percent, each on the light and the dark taskbar, every
    // pixel 6 times as large: a row a scale
    constexpr int kSizes[] = {16, 20, 24, 32};
    constexpr uint64_t kCounts[] = {1, 12, 100};
    constexpr uint32_t kBackgrounds[] = {0xF3F3F3, 0x202020};
    constexpr int kZoom = 6, kCell = 32 * kZoom + 8;
    int width = kCell * 6, height = kCell * 4;
    std::vector<uint32_t> sheet(static_cast<size_t>(width) * height, 0x808080);
    for (int row = 0; row < 4; row++) {
        int size = kSizes[row];
        for (int column = 0; column < 6; column++) {
            std::vector<uint32_t> badge = BadgePixels(size, kCounts[column % 3]);
            uint32_t back = kBackgrounds[column / 3];
            for (int y = 0; y < 32 * kZoom; y++) {
                for (int x = 0; x < 32 * kZoom; x++) {
                    int bx = x / kZoom, by = y / kZoom;
                    uint32_t out = back;
                    if (bx < size && by < size) {
                        // premultiplied over the background
                        uint32_t pixel = badge[static_cast<size_t>(by) * size + bx], alpha = pixel >> 24;
                        auto over = [&](int shift) { return (((pixel >> shift) & 0xFF) + ((back >> shift) & 0xFF) * (255 - alpha) / 255) << shift; };
                        out = over(16) | over(8) | over(0);
                    }
                    sheet[static_cast<size_t>(row * kCell + y) * width + column * kCell + x] = out;
                }
            }
        }
    }
    // a plain 32-bit BMP, top down
    BITMAPFILEHEADER file = {0x4D42};
    BITMAPINFOHEADER info = {sizeof(info), width, -height, 1, 32, BI_RGB};
    DWORD bytes = static_cast<DWORD>(sheet.size() * sizeof(uint32_t));
    file.bfOffBits = sizeof(file) + sizeof(info);
    file.bfSize = file.bfOffBits + bytes;
    HANDLE out = CreateFileW(path.c_str(), GENERIC_WRITE, 0, nullptr, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, nullptr);
    if (out == INVALID_HANDLE_VALUE) {
        return false;
    }
    DWORD written = 0;
    bool ok = WriteFile(out, &file, sizeof(file), &written, nullptr) && WriteFile(out, &info, sizeof(info), &written, nullptr) &&
              WriteFile(out, sheet.data(), bytes, &written, nullptr);
    CloseHandle(out);
    return ok;
}

int TrayBadgeEdges() {
    ICONINFO info = {};
    if (!g_badge || !GetIconInfo(g_badge, &info)) {
        return -1;
    }
    BITMAP bitmap = {};
    GetObjectW(info.hbmColor, sizeof(bitmap), &bitmap);
    int size = bitmap.bmWidth;
    std::vector<uint32_t> pixels(static_cast<size_t>(size) * size);
    BITMAPINFO format = {};
    format.bmiHeader = {sizeof(BITMAPINFOHEADER), size, -size, 1, 32, BI_RGB};
    HDC dc = GetDC(nullptr);
    int lines = GetDIBits(dc, info.hbmColor, 0, size, pixels.data(), &format, DIB_RGB_COLORS);
    ReleaseDC(nullptr, dc);
    DeleteObject(info.hbmColor);
    DeleteObject(info.hbmMask);
    if (lines != size || size == 0) {
        return -1;
    }
    int partly = 0;
    for (uint32_t pixel : pixels) {
        uint32_t alpha = pixel >> 24;
        partly += alpha > 0 && alpha < 255 ? 1 : 0;
    }
    // the corners smooth (partly covered), the edges' middles solid: a rounded square filling the icon
    bool shaped = (pixels[0] >> 24) < 255 && (pixels[static_cast<size_t>(size) / 2] >> 24) == 255;
    return shaped ? partly : 0;
}

void TrayAttention(HWND main, uint32_t signIn, const std::wstring& status) {
    if (signIn == g_signIn && status == g_accountsStatus) {
        return;
    }
    g_signIn = signIn;
    g_accountsStatus = status;
    NOTIFYICONDATAW data = Data(main);
    data.uFlags = NIF_ICON;
    data.hIcon = TrayIcon(main);
    SetTip(data);
    Shell_NotifyIconW(NIM_MODIFY, &data);
}

bool TrayAttentionShown() {
    return g_signIn > 0 && g_attentionIcon != nullptr;
}

void TrayNotifyAccount(HWND main, const std::wstring& title, const std::wstring& text, int64_t account) {
    TrayNotify(main, title, text, 0, 0);
    g_noteAccount = account;
}

void TrayNotifyUpdate(HWND main, const std::wstring& title, const std::wstring& text) {
    TrayNotify(main, title, text, 0, 0);
    g_noteUpdate = true;
}

void TrayNotify(HWND main, const std::wstring& title, const std::wstring& text, int64_t folder, uint64_t uid) {
    g_noteFolder = folder;
    g_noteUid = uid;
    g_noteAccount = 0;
    g_noteUpdate = false;
    NOTIFYICONDATAW data = Data(main);
    data.uFlags = NIF_INFO;
    wcsncpy_s(data.szInfoTitle, title.c_str(), _TRUNCATE);
    wcsncpy_s(data.szInfo, text.empty() ? L" " : text.c_str(), _TRUNCATE);
    data.dwInfoFlags = NIIF_USER | NIIF_LARGE_ICON;
    data.hBalloonIcon = AppIcon(false);
    Shell_NotifyIconW(NIM_MODIFY, &data);
}

TrayAction TrayMessage(HWND main, UINT message, WPARAM, LPARAM lParam, int64_t& folder, uint64_t& uid, int64_t& account) {
    if (message == g_taskbarCreated && g_taskbarCreated) {
        Add(main);
        ShowBadge(main);
        return TrayAction::Handled;
    }
    if (message == g_buttonCreated && g_buttonCreated) {
        if (!g_taskbar && SUCCEEDED(CoCreateInstance(CLSID_TaskbarList, nullptr, CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&g_taskbar)))) {
            g_taskbar->HrInit();
        }
        ShowBadge(main);
        return TrayAction::Handled;
    }
    if (message != WM_TRAY) {
        return TrayAction::None;
    }
    switch (LOWORD(lParam)) {
    case WM_LBUTTONUP:
    case NIN_SELECT:
    case NIN_KEYSELECT:
        // the window, no message of its own
        folder = 0;
        return TrayAction::Open;
    case WM_CONTEXTMENU:
        return TrayAction::Menu;
    case NIN_BALLOONUSERCLICK:
        if (g_noteUpdate) {
            return TrayAction::Update;
        }
        if (g_noteAccount) {
            account = g_noteAccount;
            return TrayAction::Account;
        }
        folder = g_noteFolder;
        uid = g_noteUid;
        return TrayAction::Open;
    }
    return TrayAction::Handled;
}
