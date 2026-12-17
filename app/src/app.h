// Shared pieces of the windows: DPI scaling, child controls, text formatting and the small dialogs. Everything shown
// comes from the core (core.h) already decoded; nothing here parses mail data.
#pragma once

#include <windows.h>

#include <commctrl.h>
#include <functional>
#include <map>
#include <optional>

#include <cstdint>
#include <string>
#include <unordered_map>
#include <unordered_set>
#include <utility>
#include <vector>

#include "commands.h"
#include "core.h"
#include "look.h"
#include "preview.h"
#include "reader.h"

// ---- ui.cpp ----

// the window whose DPI Scale() uses
void SetScaleWindow(HWND window);
// pixels at 96 DPI to pixels at the DPI of the main window
int Scale(int value);
HWND CreateChild(HWND parent, const wchar_t* className, const wchar_t* text, DWORD style, int id, const RECT& bounds,
                 DWORD exStyle = 0);
std::wstring GetWindowString(HWND window);
// a UTF-8 string from the core, NULL as empty
std::wstring Text(const char* utf8);
// a date in seconds since the Unix epoch in the user's short date and time format, local time
std::wstring FormatDate(int64_t seconds);
// the date of `local` in the user's short date format
std::wstring FormatDay(const SYSTEMTIME& local);
// seconds since the Unix epoch, now
int64_t UnixNow();
// a time of day as the user's settings write it, without seconds: of `local`, or now
std::wstring FormatTime(const SYSTEMTIME& local);
// the event cards of the core word their days and times as the windows show dates
void SetInstantFormat();
// seconds since the Unix epoch as a SYSTEMTIME, the reader's local time when `local`, else UTC; false for a date
// Windows can not hold
bool UnixToSystemTime(int64_t seconds, bool local, SYSTEMTIME& time);
std::wstring TimeNow();
// 1.2 KB, 3 MB
std::wstring FormatSize(uint64_t bytes);
// `text` on the clipboard, `owner` owning it; false when the clipboard could not be had
bool CopyText(HWND owner, const std::wstring& text);
// the brush of dialog backgrounds, for WM_CTLCOLORSTATIC
LRESULT ButtonFaceColor(HDC dc);
// the background of a control on a tab strip's pane (WM_CTLCOLORSTATIC, WM_CTLCOLORBTN): the themed pane's
LRESULT TabPaneColor(HDC dc);
// the reason the core gave for a refusal (freed here), or `fallback` when it gave none
std::wstring ReasonText(char* reason, PeText fallback);
// WM_SETCURSOR of a window of the app: the busy pointer set while it is shown; false when it is not
bool BusyCursor();
// the Junk button of a toolbar (main and message windows) as Not Junk for messages in a Junk folder (`inJunk`), or
// back as Junk; true when it changed, the toolbar sized again then
bool SetJunkButton(HWND toolbar, bool inJunk);

// the Move and Copy window (folderpicker.cpp): its rows and their filtering come from the core (pe_move_targets)
struct FolderPick {
    PeCore* core = nullptr;
    std::wstring title;
    std::wstring prompt;
    // the button: Move or Copy
    std::wstring verb;
    // the folder the messages are all in, 0 for several
    int64_t current = 0;
    // New Folder in `parent` (0: at the top of `account`), from the window `owner`
    std::function<void(HWND owner, int64_t account, int64_t parent)> newFolder;
};
// shows it until a folder is chosen (its id) or it is cancelled (0)
int64_t PickFolder(HWND owner, FolderPick& pick);
// the folder strip's icon for the core's word for a folder list row ("inbox", "account"; a plain folder for any other)
int FolderIcon(const char* word);
// the open one shows its folders again (they changed), with `highlight` highlighted when not 0
void RefreshFolderPick(int64_t highlight);

struct FormField {
    enum class Kind { Text, Password, Number, Choice };
    std::wstring label;
    std::wstring value;
    Kind kind = Kind::Text;
    // for Choice: the options; `value` is the chosen one, `chosen` its position (-1 for none), which tells apart
    // options that read the same
    std::vector<std::wstring> choices;
    int chosen = -1;
};

// a column of a report list view, `width` at 96 DPI
void AddColumn(HWND list, int index, const wchar_t* name, int width, int format = LVCFMT_LEFT);
void SetColumnTitle(HWND list, int index, const std::wstring& title);
// the list of a dialog (Accounts, Outbox): one row selected at a time, full rows, columns that do not sort
HWND CreateReportList(HWND parent, int id, const RECT& bounds);
// a row with the text of its first column; its index
int AddRow(HWND list, int index, const std::wstring& text);
void SetCell(HWND list, int row, int column, const std::wstring& text);
// selects and focuses `row`, or the last one when there are fewer
void SelectRow(HWND list, int row);

// the icon strips of app/res/toolbar (icons.h): their image list at the size closest to the DPI, loaded once
// the security bar's are drawn over the fill of its tone, in the color of its words
// the attachment strip's are a file of each kind the core names
// the quiet marks of the folder tree (Marks) are drawn in the gray of disabled text
enum class IconSet { Toolbar, Format, Folders, List, Files, SecureVerified, SecureGood, SecureWarning, SecureNeutral, Marks };
HIMAGELIST IconList(IconSet set);
// the system's warning sign (the yellow triangle) at `size` pixels, shared (not destroyed), loaded once a size
HICON WarningIcon(int size);
// the mark of an account that is not signed in (the warning sign) or can not connect (a gray cloud with a line through
// it) in a square of `size` at `left`, `top`
void DrawAccountMark(HDC dc, PeAccountMark mark, int left, int top, int size);
// text for a menu item: a & in it stays a & rather than making the next character a shortcut
std::wstring MenuText(std::wstring text);
// a menu item of the catalogs (`&` marking its letter) with its shortcut, the key names in the language in use:
// Shortcut(L"Ctrl+Shift+R") in the language's key names: "Strg+Umschalt+R" in German
std::wstring Shortcut(std::wstring_view keys);
// MenuItem(PE_TEXT_CMD_PRINT, L"Ctrl+P") is "&Drucken...\tStrg+P" in German
std::wstring MenuItem(PeText text, std::wstring_view keys = {});
// a menu item that opens a dialog, with the ellipsis that says so where the catalog's word has none
std::wstring DialogMenuItem(PeText text, std::wstring_view keys = {});
// a flat toolbar, a child of `hwnd`; `style` adds CCS_* and TBSTYLE_* styles. Its icons (icons.h): the command bar's
// with the label beside them (main and compose windows), or the small ones of the format bar, the label as the tooltip
enum class BarIcons { Big, Small };
HWND CreateBar(HWND hwnd, DWORD style, int id, BarIcons icons);
// a button on a bar of CreateBar, with its icon (icons.h) or I_IMAGENONE; id 0 is a separator. On a Big bar its label
// shows beside the icon; IconOnly then leaves it a tooltip
void AddButton(HWND bar, int id, const wchar_t* text, BYTE style = BTNS_BUTTON, int image = I_IMAGENONE);
void IconOnly(HWND bar, int id);

// a tree row with its text, data, boldness and icon of the folder strip, last under `parent`
HTREEITEM InsertItem(HWND tree, HTREEITEM parent, const std::wstring& text, LPARAM data, bool bold, int icon);
// the colour of a flag (1 red to 7 gray, Apple Mail's), and a flag of `size` pixels in it at `left`, `top`
COLORREF FlagRgb(int color);
void DrawFlag(HDC dc, int left, int top, int size, COLORREF rgb);
// a row's flag in its colour (red for none, 0)
void DrawFlagMark(HDC dc, int left, int top, int size, int color);
// a mark of the list strip (the paper clip, the lock) at `left`, `top`
void DrawListMark(HDC dc, HIMAGELIST strip, int icon, int left, int top);
// a row's words on one line of `place` (centred, cut short with an ellipsis) in `font` and `ink`, the reactions'
// `badge` after them in the list's secondary `faint`; the badge keeps its room, the words are cut first
void DrawWordsWithBadge(HDC dc, const RECT& place, const std::wstring& words, HFONT font, COLORREF ink, const std::wstring& badge,
                        COLORREF faint);
// the mark of a row's protection in the list strip, as the security bar shows it: the lock for an encrypted message
// (also when it is signed inside), the seal for a signed one; -1 for neither
int SecurityIcon(const PeMessage& row);
// the field of a View > Sort By item, and the item of a field (columnrow.cpp)
PeSortField SortFieldOfItem(WORD id);
WORD SortItemOf(PeSortField field);
// one glyph of the Marlett font (the symbols of the system's own buttons: "r" a close box, "6" a down arrow) centered
// in `box`, `height` pixels high
void DrawMarlettGlyph(HDC dc, const RECT& box, wchar_t glyph, int height, COLORREF color);
// the core's pixels of a picture (`size` x `size` BGRA with the alpha multiplied in, `length` bytes) as a bitmap;
// nullptr when they are not that
HBITMAP PremultipliedBitmap(const uint8_t* pixels, size_t length, int size);
// PremultipliedBitmap of pixels the core handed over, which are freed here (pe_bytes_free), NULL taken as none
HBITMAP CoreBitmap(uint8_t* pixels, size_t length, int size);
// such a bitmap drawn at `x`, `y` with its own transparency, through `memory` when given (a DC kept for many
// pictures), else one made for it
void DrawPremultiplied(HDC dc, int x, int y, HBITMAP bitmap, int size, HDC memory = nullptr);
// a sender's picture in the square `box`, as the list and the reading pane's stack draw it: `picture` with its own
// transparency and a hairline around it (through `memory`, a DC kept for many pictures, made on first use), else the
// initials in `font` and `ink` on a square of `back`
void DrawSenderPicture(HDC dc, const RECT& box, HBITMAP picture, HDC& memory, const std::wstring& initials, HFONT font, COLORREF back,
                       COLORREF ink);
// a tooltip of `text` over the child `tool` of `owner`, a tool of `tip` (made, owned by `owner`, when NULL): the tooltip,
// which `owner` keeps for its other tools. A tooltip window lives as long as its owner, so a window that makes and
// destroys its tools again and again keeps one for all of them and takes each tool out with RemoveTip
HWND AddTip(HWND tip, HWND owner, HWND tool, const std::wstring& text);
// the tool `tool` of `owner` taken out of `tip`, before `tool` is destroyed
void RemoveTip(HWND tip, HWND owner, HWND tool);
// how big `text` is in `dc` in `font` (the dialog font when NULL), its & left out unless `flags` has DT_NOPREFIX: one
// line, or wrapped at `wrapWidth` when it is not 0; `flags` are DrawText's more
SIZE Measure(HDC dc, HFONT font, const std::wstring& text, int wrapWidth = 0, UINT flags = 0);
// how wide the words of a control are in `font` (the dialog font when NULL), its & left out
int TextWidth(HWND control, HFONT font);

// how big `text` is in the dialog font, its & left out: one line, or wrapped at `wrapWidth` when it is not 0. `flags`
// are DrawText's more (DT_EDITCONTROL); with DT_NOPREFIX the & are measured as they are
SIZE MeasureText(const std::wstring& text, int wrapWidth = 0, UINT flags = 0);
// a push button wide enough for the longest of `labels`, at least `least` pixels at 96 DPI
// the font of the windows' words: Windows 11's message font (Segoe UI, 9 points), for Chinese, Japanese and Korean in
// the face Windows itself uses in that language (core::WindowsFont); made once, kept for the run
HFONT UiFont();
// MessageBoxW with its buttons in the language of the windows (Yes, No, OK, Cancel from the catalogs), where Windows
// would write them in its own: every message box of the app is shown through it
int MessageBoxApp(HWND owner, const wchar_t* text, const wchar_t* title, UINT type);
int ButtonWidth(std::initializer_list<std::wstring> labels, int least = 80);
int ButtonWidth(const std::vector<std::wstring>& labels, int least = 80);
// an information bar laid out across `width` from `left`, `top`: its words `bar`, and its visible `controls` at its
// right inside it, the rightmost first, each as wide as its words (a drop-down arrow without words narrow); all bars
// one height, so stacked bars line up and a long translation shortens the words, never a button. Its height
int PlaceBar(HWND bar, std::initializer_list<HWND> controls, int left, int top, int width);
// a column of labels as wide as its widest label plus `margin`, at least `least` (both unscaled)
int LabelWidth(std::initializer_list<std::wstring> labels, int least, int margin = 8);
int LabelWidth(const std::vector<std::wstring>& labels, int least, int margin = 8);

// a part of a form under its fields with controls of its own (Account Properties > Security): made in the form, told
// of their commands, and what they hold taken when OK is accepted, before the form is gone
struct FormPart {
    virtual ~FormPart() = default;
    // its height in a form `width` wide
    virtual int Height(int width) const = 0;
    virtual void Create(HWND form, const RECT& area) = 0;
    virtual void Command(HWND form, int id, int code) = 0;
    virtual void Accept(HWND form) = 0;
};

// a modal form with a label and an input for each field; true with the values filled in when OK was clicked.
// `validate` gets the values and returns an error to show, or an empty string to accept them.
// `okLabel`: the default button, OK when null. `focus`: the field to start in. `part`: controls under the fields
bool FormDialog(HWND owner, const std::wstring& title, const std::wstring& intro, std::vector<FormField>& fields,
                bool (*validate)(const std::vector<FormField>&, std::wstring& error) = nullptr, const wchar_t* okLabel = nullptr,
                size_t focus = 0, FormPart* part = nullptr);
// an owner-drawn button (CreateLinkButton) drawn as a link: underlined, in the link color, a focus rectangle around
// the words
void DrawLinkButton(const DRAWITEMSTRUCT& item);
// a button that looks like a link (draw it with DrawLinkButton); Tab reaches it and Enter or Space clicks it
// a subtle button: no frame until the mouse is over it, as the buttons of Windows 11's command bars (the compose
// window's To, Cc and Bcc); its window draws it with DrawSubtleButton, which is false for any other button
HWND CreateSubtleButton(HWND parent, const wchar_t* text, int id);
bool DrawSubtleButton(const DRAWITEMSTRUCT& item);
HWND CreateLinkButton(HWND parent, const wchar_t* text, int id, const RECT& bounds);
// Alt with a letter in a window that is no dialog (the main window, a message window): the push button anywhere in
// `root` whose text marks that letter (&Details...), visible and enabled, clicked; false when there is none
bool ClickMnemonic(HWND root, wchar_t letter);
// for WM_SETCURSOR of the window with the links: the hand over a link; true when it set it
bool SetLinkCursor(HWND hwnd, WPARAM wParam);
// what a screen reader says about a control besides its name (the reason a button is turned off); of one of its items
// with `child` (a list view's item from 1)
void SetAccessibleDescription(HWND control, const std::wstring& text, long child = CHILDID_SELF);
// the same of every item of a list view at once, `texts` in the order of its items
void SetItemDescriptions(HWND list, const std::vector<std::wstring>& texts);
// the name a screen reader gives a control that has no label of its own
void SetAccessibleName(HWND control, const std::wstring& text);
// a dialog window centered on the window of `owner`, owned by it, with this client size; RunModal shows it, runs it
// until `done` and destroys it, the owner disabled meanwhile
HWND CreateModalWindow(HWND owner, const wchar_t* className, const wchar_t* title, int clientWidth, int clientHeight);
void RunModal(HWND dialog, HWND focus, const bool& done);
// a question with answers of its own (label, id), left to right, the first the default; the id of the one chosen,
// `safe` for Esc or the window's close box
int AskAnswers(HWND owner, const std::wstring& text, const std::vector<std::pair<std::wstring, int>>& answers, int safe);
// RunModal sends it to the dialog with each key pressed in it (wParam the key, as WM_KEYDOWN has it) before the dialog
// keys: a dialog that answers TRUE took the key (Options' Ctrl+Tab)
constexpr UINT WM_MODAL_KEY = WM_APP + 90;
// the button `id` of a dialog RunModal runs made its default, the one Enter clicks, in place of the one before
void SetDefaultButton(HWND dialog, int id);
// the path to save an attachment to, starting from the safe name the core made; empty when cancelled
// (title and filter those of an attachment when null)
std::wstring SaveFileDialog(HWND owner, const std::wstring& name, const wchar_t* title = nullptr, const wchar_t* filter = nullptr,
                           const wchar_t* extension = nullptr);
// bytes the core gave saved where the user says, under `name` (both freed here): the save dialog (`title`, `filter`,
// `extension` as SaveFileDialog takes them), the file written and marked as from the internet, `notSaved` said when
// it can not be written
void SaveBytesAs(HWND owner, uint8_t* data, size_t length, char* name, PeText notSaved, const wchar_t* title = nullptr,
                 const wchar_t* filter = nullptr, const wchar_t* extension = nullptr);
// the filter of a file dialog (lpstrFilter): each kind a name and its patterns, "*.eml" or "*.png;*.gif"
std::wstring FileFilter(std::initializer_list<std::pair<std::wstring, std::wstring>> kinds);
// `text` with its line breaks as CRLF, as an edit box shows them
std::wstring WithCrlf(const std::wstring& text);
// a modal window with `text` to read and copy in a box that can not be edited, and OK (Connect an AI Agent's setup)
void TextDialog(HWND owner, const std::wstring& title, const std::wstring& intro, const std::wstring& text);
// a PNG picture of the exe's resources (RCDATA, app.rc) as a bitmap `height` pixels high over `background`, as wide
// (`width`) as that keeps its proportions; NULL, and `width` left as it was, when it can not be made
// the PNG resource named `resource` at `height`, on `background`; `width` its width then
HBITMAP LoadPicture(const wchar_t* resource, int height, COLORREF background, int& width);
// registers a window class of a dialog (button face background, arrow cursor) once
void RegisterDialogClass(const wchar_t* name, WNDPROC proc);
// the app's icon (app.rc): the small one of the title bar, or the large one of Alt+Tab
HICON AppIcon(bool titleBar);
// both for a window class
void SetAppIcons(WNDCLASSEXW& windowClass);
// a folder chosen in the Windows folder picker, empty when cancelled
std::wstring FolderDialog(HWND owner, const wchar_t* title);
// the files chosen in an Open dialog that takes several, none when cancelled
std::vector<std::wstring> OpenFilesDialog(HWND owner, const wchar_t* title, const wchar_t* filter = nullptr);
// the one file chosen in an Open dialog, empty when cancelled
std::wstring OpenFileDialog(HWND owner, const wchar_t* title, const wchar_t* filter);
bool WriteFileBytes(const std::wstring& path, const uint8_t* data, size_t size);
// marks a saved file (an attachment, a message) as from the internet, for SmartScreen and Office's Protected View
void MarkFromInternet(const std::wstring& path);

// ---- dragdrop.cpp: messages as files with OLE ----

struct IDataObject;
struct IDropTarget;

// what a drag over a window of the app carries: messages of its own list, .eml files (only), or nothing it takes
enum class DropFrom { Nothing, Messages, Files };
// a window that takes drops: where it would go and what the drag does there, and the drop
struct DropSite {
    virtual ~DropSite() = default;
    // the effect a drag of `from` would have at `screen` (DROPEFFECT_*), the place highlighted
    virtual DWORD Over(DropFrom from, POINT screen, DWORD keys, DWORD allowed) = 0;
    virtual void Leave() = 0;
    virtual DWORD Dropped(IDataObject* data, DropFrom from, POINT screen, DWORD keys, DWORD allowed) = 0;
};
DropFrom DropKind(IDataObject* data);
// the files of a drop (CF_HDROP), none when it has none
std::vector<std::wstring> DroppedFiles(IDataObject* data);
// `window` takes drops through `site` (RegisterDragDrop); its target, to revoke and to hide the drag image with
IDropTarget* RegisterDropSite(HWND window, DropSite* site);
// `window` takes no more drops; `target` released and cleared
void RevokeDropSite(HWND window, IDropTarget*& target);
// the texts of a list of the core, released after
std::vector<std::wstring> Texts(const core::TextList& list);
// a copy of `selection`, for work on another thread or in a drag while the list's own selection changes
core::Selection CopyOf(const PeSelection* selection);
void ShowDragImage(IDropTarget* target, bool show);
// the selected messages as the data of a drag: the app's own format for the folder tree, and for Explorer the files,
// written now with the Mark of the Web when all are downloaded, or else named now and fetched when a drop asks
IDataObject* MessagesData(PeCore* core, const PeSelection* selection);
// what the drag shows: the subject as the selected row, and how many for several
HBITMAP DragImage(HFONT font, const std::wstring& subject, size_t count, SIZE& size);
// DoDragDrop of `data` with `image` (taken over) under the cursor at `offset`; the effect of the drop
DWORD RunDrag(IDataObject* data, HBITMAP image, SIZE size, POINT offset);
// what Explorer does with a drop of `data` into the folder `dir` (for the UI test): the files written there, -1 for data
// without any
int WriteDataInto(IDataObject* data, const std::wstring& dir);
// files as Explorer hands them over in a drag (for the UI test)
IDataObject* FilesData(const std::vector<std::wstring>& paths);

// ---- accounts.cpp ----

// asks for a new account and adds it to the core; its id, or 0 when cancelled
int64_t NewAccountDialog(HWND owner, PeCore* core);
// the main window hands AutoconfigDone, SignInDone and SignInAppChecked events to the window waiting for one
void RequestDone(uint64_t request);
// waits for the event of `request` with a small window titled `title` that says `text` and can cancel it; false when
// it was cancelled
bool WaitForRequest(HWND owner, PeCore* core, uint64_t request, void (*cancel)(const PeCore*, uint64_t),
                    const std::wstring& text, const std::wstring& title);
// what a sign-in uses: a built-in client (GOOGLE, MICROSOFT) or the sign-in app `app` (APP)
struct SignInChoice {
    PeOAuthProvider provider = PE_O_AUTH_PROVIDER_NONE;
    int64_t app = 0;
};
// signs in with `with` for `email` in the browser; the finished sign-in request, 0 when it did not work
uint64_t SignInWithBrowser(HWND owner, PeCore* core, SignInChoice with, const std::wstring& email);
// Sign In Again of an account that signs in through the browser (`email` its address, for the wait's words): its own
// provider and address (the provider's account picker after a sign-in to another address), its new sign-in kept and
// the account synced; false when it did not sign in (said, unless cancelled or signed in to another address, which the
// account's state says)
bool SignInAgainInBrowser(HWND owner, PeCore* core, int64_t account, const std::wstring& email);
// test runs (--sign-in-page-file): the sign-in page is written to this file for the test to open, not to the browser
void SetSignInPageFile(const std::wstring& path);
// test runs (--opened-files-log): an attachment opened is written to this file, a line of its path, not opened; a
// link opened in the browser too, a line of its address
void SetOpenedFilesLog(const std::wstring& path);
// File > Accounts: the accounts listed, to add, change (Properties) or remove; true when one changed
bool AccountsDialog(HWND owner, PeCore* core);
// the Properties of one account, as File > Accounts > Properties opens them (the account row's menu); true when saved
bool AccountPropertiesDialog(HWND owner, PeCore* core, int64_t account);
// asks for the password of an account; false when cancelled
// `hint` under the field (the core's word on app passwords), none when empty
bool PasswordDialog(HWND owner, const std::wstring& account, const std::wstring& hint, std::wstring& password);
// whether Sign In Again applies to `account` (it needs a sign-in the user can give); false for 0
bool CanSignInAgain(const PeCore* core, int64_t account);

// ---- signinapps.cpp ----

// File > Accounts > Sign-in Apps: the built-in clients and the added sign-in apps, to turn on and off, add, change
// or remove
void SignInAppsDialog(HWND owner, PeCore* core);
// the editor of a sign-in app: a new one when `app` is NULL; the id of the app saved, 0 when cancelled
int64_t SignInAppEditor(HWND owner, PeCore* core, const PeSignInApp* app);

// ---- rules.cpp ----

// Tools > Message Rules: the rules that sort new mail, to turn on and off, add, change, order and delete
void MessageRulesDialog(HWND owner, PeCore* core);
// the editor of a new rule that matches `query`, named after it (Create Rule from Message, the search bar's Create
// Rule); the id of the rule saved, 0 when cancelled
int64_t NewRuleDialog(HWND owner, PeCore* core, const std::wstring& query);

// ---- keys.cpp ----

// Tools > Encryption Keys: the user's own OpenPGP keys and their contacts', to make, import, export, back up, verify,
// look at and remove
void EncryptionKeysDialog(HWND owner, PeCore* core);
// Verify Key: the fingerprint of `fingerprint` large, to compare with its owner and mark the key verified, or no
// longer; true when that changed
bool VerifyKeyDialog(HWND owner, PeCore* core, const std::string& fingerprint);
// a key's status as the windows say it: the core's words, with "verified" for a contact's key the user verified
// Account Properties > Security of `account`: the key of its addresses and whether its mail carries the key
// (Autocrypt); what OK took is applied by ApplyAccountSecurity once the account is saved
std::unique_ptr<FormPart> AccountSecurityPart(PeCore* core, int64_t account);
void ApplyAccountSecurity(FormPart& part);
// asks for a passphrase: `intro` over it, `problem` (why the last one was not taken) between them when not empty, and
// with `twice` a second field to type it again; true with it in `passphrase` (the caller wipes it)
bool PassphraseDialog(HWND owner, const std::wstring& title, const std::wstring& intro, const std::wstring& problem, bool twice,
                      std::string& passphrase);
// what is typed in the hidden field `edit` as UTF-8, its copies here wiped; and a secret gone from memory
std::string ReadSecret(HWND edit);
void Wipe(std::string& secret);
// the fields `ids` of `dialog` written over before the window goes, as far as the edit control lets them be
void WipeFields(HWND dialog, std::initializer_list<int> ids);
// what the core says of the passphrase typed in the fields `first` and `again`, shown in the warning note `line`
// (hidden while there is nothing to say); whether the core takes it
bool ShowPassphraseFeedback(HWND dialog, int first, int again, int line);
// a note with the system's warning sign before it, `text` wrapped between `left` and `right`: its height. A warning
// to keep in mind, not an error
int WarningNote(HWND dialog, int id, const std::wstring& text, int left, int top, int right);
// OK and Cancel (or the words given) at the bottom right of a window `width` wide, their top at `top`; the first is
// the default unless `cancelDefault`
void BottomButtons(HWND dialog, int width, int top, const std::wstring& ok, const std::wstring& cancel, bool cancelDefault = false);
// a question as a message box asks it, with the answers `yes` and `no` on its buttons (& marks their letters): `yes`
// the default, or `no` with `safeDefault` (Esc is always `no`); true for `yes`
bool Ask(HWND owner, const std::wstring& title, const std::wstring& text, const std::wstring& yes, const std::wstring& no,
         bool safeDefault = false);
// New Key for `account` (chosen in it), and a backup offered once it is made: its fingerprint, empty when cancelled
std::string NewKeyFor(HWND owner, PeCore* core, int64_t account);
// after keys were imported: own addresses of an imported private key that have no key yet, used for it when the user
// says so
void OfferUnclaimed(HWND owner, PeCore* core);
// an own key was published (the KeyPublished event, `request` its uid): what keys.openpgp.org did, said over the
// Encryption Keys window that asked (or the main window, once it is closed)
void KeyPublished(PeCore* core, uint64_t request);

// ---- setup.cpp ----

// File > Export Settings and Accounts: the parts chosen, a passphrase when wanted, the file written where the user
// chooses, and what it holds said
void ExportSetupDialog(HWND owner, PeCore* core);
// what an import did, for the main window to show: the accounts added (they sync), and the app preferences of the
// file by their shared names when Window preferences were imported
struct SetupPref {
    std::string name;
    // checked by the core, ready to set
    std::string value;
    // it counts once the app starts again (the language)
    bool restart = false;
};
struct SetupImported {
    bool imported = false;
    std::vector<int64_t> accounts;
    std::vector<SetupPref> prefs;
};
// File > Import Settings and Accounts: a setup file chosen, its passphrase asked for when it has one, what it holds
// chosen and imported, and what was added and skipped said
SetupImported ImportSetupDialog(HWND owner, PeCore* core);
// the import window over a setup the core has read already (a restore point of sync): what it holds chosen and
// imported, what was added and skipped said; nothing for a NULL `file`
SetupImported ImportSetupFile(HWND owner, PeCore* core, core::SetupFile file);
// the app preferences as they are now, in an export the core reads by their shared names (settings sync's answer to
// SettingsSyncReady, and what a restore of the history takes)
core::SetupExport AppPrefsExport();
// `work` on a thread of its own while the window `waiting` waits for it: it keeps painting, takes no input meanwhile
// (its OK button off, the wait cursor over it), and goes on once the thread is done
void RunWaiting(HWND waiting, const std::function<void()>& work);

// ---- sync.cpp ----

// Set Up Sync over `owner` (Options' Sync tab, or Add Mail Account on the first run): where to keep the vault, looked
// at, then the passphrase that starts a new one or joins the one there; true once sync is on
bool SetUpSyncDialog(HWND owner, PeCore* core);
// Options > Sync > Computers: the computers of the vault, read by the core, each but this one with Remove
void SyncComputersDialog(HWND owner, PeCore* core);
// Options > Sync > History: the edits another computer's replaced, each with Restore
void SyncHistoryDialog(HWND owner, PeCore* core);
// SettingsSyncChanged: the open Set Up Sync takes the answer of its probe, the open Computers its list
void SyncWindowsChanged();
// the flag of `choice` that the switch `setting` (a PeSetting of the Sync page's What to sync) stands for; NULL for
// another setting
bool* SyncChoiceFlag(PeSyncChoice& choice, int setting);
// the first account a sync brings, waited for over `owner` up to a minute (Join Its Sync on the first run); 0 for none
int64_t WaitForSyncedAccount(HWND owner, PeCore* core);
// the UI test's second computer (--test-hooks only): another core in this process with a store of its own that syncs
// through the same folder. A request in tab-separated words: `join <folder> <passphrase>` (its accounts after its
// first sync plus 10, 9 when it could not join), `card <address>` (a contact added there and synced: 11, else 10),
// `has <address>` (11 when this computer's book has the address, else 10), `close`
LRESULT TestSyncSecond(PeCore* core, const std::wstring& request);

// ---- agents.cpp ----

// a question of an AI agent for the user (the AgentAsk event): a program that connects for the first time, or a
// message an agent wants to send
void AgentQuestion(HWND owner, PeCore* core, uint64_t request);
// Tools > AI Agents: whether agents may connect, the programs let in or turned away, what agents did
void AgentsDialog(HWND owner, PeCore* core);
// what agents did changed (AgentLogChanged): an open AI Agents window shows it
void AgentsChanged();
// main.cpp: the store given with --store, NULL for the usual one (for the setup of an agent)
const char* StoreArgument();

// ---- outbox.cpp ----

// Tools > Outbox: what waits to be sent, to send now or delete
void OutboxDialog(HWND owner, PeCore* core);

// ---- print.cpp ----

// File > Print: a window over `owner` with the message `document` (the core's, PeMessageInfo.document) where the print
// preview opens; it closes once the preview does
// (`environment`: the reading pane's WebView2 environment to start from, or NULL for one of its own)
void OpenPrintWindow(HWND owner, ICoreWebView2Environment* environment, const char* document, const std::wstring& subject);
// the UI test's look at the newest Print window: the pictures its page has as data: addresses that have loaded, times
// 10, plus 1 when its page has `text`; -1 without one or before the first answer (each look answers the one before)
int64_t TestPrint(const std::wstring& text);

// ---- securitybar.cpp ----

// the security bar of a signed or encrypted message's state (`tone`, not NONE) drawn in `area`: the tone's fill and
// frame, the lock when `encrypted` and the tone's own picture (a shield with a check, a ribbon, a warning sign; none
// for neutral), and `words` wrapped in `font`, leaving `reserved` pixels free at its right (the Details button)
void DrawSecurityBar(HDC dc, const RECT& area, PeProtectionTone tone, bool encrypted, const std::wstring& words, HFONT font, int reserved);
// the height of that bar `width` wide: one line keeps the same height from message to message, more lines make it taller
int SecurityBarHeight(PeProtectionTone tone, bool encrypted, const std::wstring& words, HFONT font, int width, int reserved);
// the Security Details window over `owner`: the state as the bar shows it (`summary`), the core's `details` of each
// part to read and copy, Close; F1 opens the help of signed and encrypted mail. `part`: the part whose label was
// clicked (0 the first) at the top of the text, -1 for the top
void SecurityDetailsDialog(HWND owner, PeProtectionTone tone, bool encrypted, const std::wstring& summary, const std::wstring& details,
                           int part);

// ---- help.cpp ----

// opens the help window at the topic of `context` (pe_help_context: `main`, `account-form`, `options`...), or brings
// it to the front and shows that topic there
void OpenHelp(const char* context = "main");
// opens the help window at the topic `topic` (an id of help/topics.toml the core named), as OpenHelp does
void OpenHelpTopic(const std::string& topic);
void CloseHelp();
// F1 in `window`: the help at the topic of its context, or of the window that owns it (the main window's when none has
// one); nothing in the help itself
void HelpKey(HWND window);
// the windows CreateModalWindow makes while it lives have the help context `context` (a string literal), which F1 in
// them and in the windows they own opens
class HelpScope {
public:
    explicit HelpScope(const char* context);
    ~HelpScope();
    HelpScope(const HelpScope&) = delete;
    HelpScope& operator=(const HelpScope&) = delete;

private:
    const char* previous_;
};
// CreateModalWindow and RunModal: the context of the scope given to a new dialog, taken away before it is destroyed
void SetHelpContext(HWND window);
void ClearHelpContext(HWND window);

// ---- compose.cpp ----

// opens a window to write a message from `account`, with the fields of `draft` (NULL for a new message)
// a compose window of its own on the taskbar, not owned by `main` (so the main window can come in front of it); it
// tells `main` when it is gone
HWND OpenCompose(HWND main, PeCore* core, int64_t account, const PeDraftInfo* draft);
// opens again the messages that were being written when the app last ended without closing them
void OpenRecoveredCompose(HWND main, PeCore* core);
// the UI test's crash (--test-hooks): every compose window gone without closing, then those kept for a crash opened
// again; how many are open after
size_t TestAbandonCompose(HWND main, PeCore* core);
// the main window closing: each compose window is asked to close, a message with changes asks whether to save it.
// Closed when they all went; Saving when some close once their draft is saved (WM_COMPOSE_CLOSED follows); Kept when
// the user kept one open
enum class ComposeClose { Closed, Saving, Kept };
ComposeClose CloseComposeWindows();
// whether any compose window is open
bool ComposeWindowsOpen();
// `account` signed out, back in, or can not connect: the note under From of the compose windows writing from it follows
void ComposeAccountStateChanged(int64_t account);
// ---- updates.cpp ----

// whether this copy came from the Microsoft Store (runs in a package): the Store updates it, so it has no checks of
// its own, and its package, not the installer, registers it for mailto links and .eml files
bool StoreCopy();
// a Microsoft Store copy's application user model id (its package's family name and app id), empty otherwise
std::wstring StoreAppId();
// a check for a new version (pe_update_check_start): `asked` for Help > Check for Updates, whose answer is shown
// whatever it is; otherwise the core checks only when it is due, and tells only of a version it did not tell of
void CheckForUpdates(PeCore* core, bool asked);
// UpdateChecked: a newer version in a notification, or after Help > Check for Updates in the dialog; that the copy is
// the newest or that there was no answer only when asked
void UpdateChecked(HWND main, PeCore* core, uint64_t request);
// the dialog of the newer version found last, its Download button opening the release's page
void ShowUpdate(HWND owner);
// ---- tray.cpp ----

// what the tray icon sends the main window, and what a message of it asks for
constexpr UINT WM_TRAY = WM_APP + 60;
// Account: a click on a notification about an account's sign-in (TrayNotifyAccount); Update: on one about a new
// version (TrayNotifyUpdate)
enum class TrayAction { None, Handled, Open, Menu, Account, Update };
// the icon in the notification area, from the window's creation until it is gone
void TrayCreate(HWND main);
void TrayRemove(HWND main);
// how many messages are unread in the Inboxes: the icon's tooltip and a count on the taskbar button
void TrayCount(HWND main, uint64_t unread);
// for the UI test: the count the taskbar button's overlay shows (0 for none), -1 before the button is there, -2 when
// Windows refused the overlay
int64_t TrayBadge();
// with --test-hooks only: how many of the badge's pixels are partly covered (its smooth corners and the number's
// edges), 0 when it is not a rounded square filling the icon, -1 without one
int TrayBadgeEdges();
// with --test-hooks only: the badge of 1, 12 and 99+ at four scales on the light and the dark taskbar, magnified, as
// a BMP at `path`, for the UI test's screenshots
bool TrayBadgeSheet(const std::wstring& path);
// a Windows notification from the icon; a click on it asks for the message `uid` of `folder` (Open)
void TrayNotify(HWND main, const std::wstring& title, const std::wstring& text, int64_t folder, uint64_t uid);
// a Windows notification about `account` (it needs a sign-in); a click on it asks for what its state asks (Account)
void TrayNotifyAccount(HWND main, const std::wstring& title, const std::wstring& text, int64_t account);
// a Windows notification about a new version; a click on it asks for its dialog (Update)
void TrayNotifyUpdate(HWND main, const std::wstring& title, const std::wstring& text);
// the accounts' sign-in and connection: with `signIn` accounts needing a sign-in, a warning sign on the icon; the
// core's words (`status`, empty while every account is connected) on a line of its tooltip
void TrayAttention(HWND main, uint32_t signIn, const std::wstring& status);
// for the UI test: whether the icon carries the warning sign
bool TrayAttentionShown();
// a message of the main window that may be the tray's: what it asks for; for Open, the message of a clicked
// notification in `folder` and `uid` (0 for none); for Account, the account of the notification clicked
TrayAction TrayMessage(HWND main, UINT message, WPARAM wParam, LPARAM lParam, int64_t& folder, uint64_t& uid, int64_t& account);

// a plain preference of the app (HKEY_CURRENT_USER\Software\Postal Systems\InboxClassic), `fallback` when it is
// not set
DWORD GetPreference(const wchar_t* name, DWORD fallback);
// Tools > Options > Conversation order: newest first (oldest first unless chosen)
bool ConversationNewestFirst();
void SetPreference(const wchar_t* name, DWORD value);
// a text preference there, empty when it is not set
std::wstring GetTextPreference(const wchar_t* name);
void SetTextPreference(const wchar_t* name, const std::wstring& value);

// ---- options.cpp ----

// the language of the windows, before the first window reads a word: `forced` (--language), else the one chosen in
// Options, else the first of Windows' display languages there is a catalog of
void StartLanguage(const std::wstring& forced);
// what Tools > Options sets of the main window: the new mail notifications and whether they name sign-in codes, the
// list grouped by conversation, the layout (a PeLayoutMode) and the senders' pictures in the list
struct WindowOptions {
    bool notify = false;
    bool codes = false;
    bool threads = false;
    // Conversation order newest first
    bool newestFirst = false;
    int layout = 0;
    bool listPictures = true;
    // the core's, set by the window as the views of the messages shown are built again with them
    bool previews = true;
    bool pdfPreviews = true;
    // messages on a dark background in dark mode (the core's, as previews)
    bool darkMessages = true;
    // the appearance, a PeAppearance (look::SetAppearance)
    int appearance = PE_APPEARANCE_SYSTEM;
    bool operator==(const WindowOptions&) const = default;
};
// Tools > Options, a tab for each page of core/settings.toml, the main window's settings from `window`; OK and Apply
// hand `apply` what it is to set, Cancel undoes what was changed since the last Apply. True when the user chose to
// restart now for a new language
bool OptionsDialog(HWND owner, PeCore* core, const WindowOptions& window, const std::function<void(const WindowOptions&)>& apply);
// the core turned PDF previews off (PdfPreviewsOff): an open Options shows it so, as set
void OptionsPdfPreviewsOff();
// settings sync's state changed (SettingsSyncChanged): an open Options shows it on its Sync tab
void OptionsSyncChanged();
// Tools > Make Default Mail App, and its button in Options: Windows' Default Apps settings, where only the user can
// choose it, or what says it is chosen already
void MakeDefaultMailApp(HWND owner);
// the language of the windows set to `code` (empty: Windows' own), as Options sets it; true when the user chose to
// restart now for it (asked only when it is not the language of the windows now)
bool ChooseLanguage(HWND owner, const std::wstring& code);

// ---- addressbook.cpp ----

// Tools > Address Book: a window of its own with the groups and the people, brought to the front when it is open
void OpenAddressBook(PeCore* core);
// the book changed outside the window (Add Sender, an import): an open Address Book shows it again
void AddressBookChanged();
// Contact Properties of card `card` (Add Sender's, saved already): OK saves it and an open Address Book shows it
// again, Cancel leaves it as it is
void OpenContact(HWND owner, PeCore* core, int64_t card);
// keys were found, imported or decided: an open Address Book shows its people's key marks again, the selection kept
void AddressBookKeysChanged();
// a lookup of keys ended (the KeysFound event, `request` its uid, the core learned what it found): an open Contact
// Properties that asked says what was found; one that shows keys (`learned`) shows its key rows again
void ContactKeysFound(uint64_t request, bool learned);
// the Address Book window, gone, before the core it uses is
void DestroyAddressBook();
// Select Recipients of a compose window: the book's people and groups put into To, Cc and Bcc (`fields`, their texts,
// changed in place); true when OK was clicked
bool SelectRecipients(HWND owner, PeCore* core, std::wstring (&fields)[3]);
// File > Import Address Book and Export Address Book: what the status bar says, empty when cancelled (a failure is
// told in a message box)
std::wstring ImportAddressBook(HWND owner, PeCore* core);
std::wstring ExportAddressBook(HWND owner, PeCore* core);

// ---- complete.cpp ----

// completes the address the cursor is in, in an address field (To, Cc, Bcc), from the address book and the people
// written to and heard from: a list under the field as you type, arrows to choose, Enter or Tab to take one, Esc to
// close it, Shift+Delete to forget someone
void CompleteAddresses(HWND edit, PeCore* core);

// the signature of an account in an editor of its own (Accounts > Signature); whether it was saved
bool EditSignature(HWND owner, PeCore* core, int64_t account, const std::wstring& name);
// the compose windows, gone without asking, before the core they use is
void DestroyComposeWindows();
// the save of the draft `messageId` finished, `problem` empty when it worked: the window that saved it says so;
// false when that window is no longer open
bool ComposeDraftSaved(const std::string& messageId, const std::wstring& problem);
// the keys of a compose window that its fields do not take (the editor has its own): Ctrl+S saves the message in
// Drafts, Ctrl+Shift+D and Ctrl+Shift+E are Digitally Sign and Encrypt; true when handled
bool ComposeKey(const MSG& msg);
// a lookup of keys ended (the KeysFound event, `request` its uid): the compose window that asked takes what it found
// (and says so in its status bar), and every compose window shows its recipients' keys again
void ComposeKeysFound(uint64_t request);

// ---- recipientkeys.cpp ----

// what Recipients' Keys asks of the compose window it is over
struct RecipientKeysCalls {
    // the window's signing and encrypting now (pe_compose_security of its message), owned by the window: read it
    // anew each time, as the window replaces it whenever the message changes
    std::function<const PeComposeSecurity*()> security;
    // Find Key for one recipient, Remove from Message
    std::function<void(const std::string& address)> findKey;
    std::function<void(const std::string& address)> remove;
    // a key's use decided (Use the New Key, Keep the Current One): the window shows it
    std::function<void()> changed;
    // each of these ends in RefreshRecipientKeys, which reads the recipients again
};
enum class RecipientKeysAnswer { Cancel, Send, SendUnencrypted };
// Recipients' Keys over a compose window: each recipient with their key, Find Key, Remove from Message, the waiting
// key's decision, and Send Without Encryption or Send. `open` holds the window while it is open, for
// RefreshRecipientKeys
RecipientKeysAnswer RecipientKeysDialog(HWND owner, PeCore* core, const RecipientKeysCalls& calls, HWND& open);
// the message or a key changed: the open Recipients' Keys reads its recipients again
void RefreshRecipientKeys(HWND dialog);
// the picture of a recipient's key in the security strips: a warning for none, else the lock, in its tone's strip
IconSet RecipientKeySet(const PeComposeRecipient& recipient);
int RecipientKeyPicture(const PeComposeRecipient& recipient);
// the colors of the security bar's tone (securitybar.cpp): its fill, frame and words
struct ToneColors {
    COLORREF frame;
    COLORREF fill;
    COLORREF words;
};
ToneColors TonePalette(PeProtectionTone tone);

// ---- messagewindow.cpp ----

class Mailbox;
// the list a message window was opened from, for Previous and Next: a copy of the main window's list view, one message
// a row; and the folder it shows (0 with neither it nor All Inboxes: a search), for which messages it can have
struct MessageListOrder {
    core::ListView view;
    int64_t folder = 0;
    bool allInboxes = false;
};
// the message `uid` of `folder` in a window of its own (double-click or Enter in the list), marked read; brought to the
// front when it is open already. A window of its own on the taskbar, as a compose window is; what it does to the
// message the status bar of `main` says (through `mailbox`)
// (`row`: its row of the list, for the header until the message is there; NULL for none). `conversation`: shown in
// its conversation, as the reading pane showed it (Previous and Next then show each message alone)
void OpenMessageWindow(HWND main, PeCore* core, Mailbox* mailbox, MessageListOrder order, int64_t folder, uint64_t uid,
                       const PeMessage* row, bool conversation = false);
// a message file (.eml) opened from File Explorer in a window of its own: Reply, Reply All and Forward (from the
// account the main window has), Print and Save As; it is no folder's, so it can not be moved, flagged or deleted.
// Brought to the front when it is open already; false with what to say over `main` for a file that is no message.
bool OpenMessageFile(HWND main, PeCore* core, Mailbox* mailbox, const std::wstring& path, std::wstring& error);
// the same, saying over `owner` why a file can not be shown (Open Reaction Email of a reading pane)
void OpenMessageFileOrSay(HWND owner, HWND main, PeCore* core, Mailbox* mailbox, const std::wstring& path);
// an event of the core for the open message windows: their message ready or failed, gone from its folder
void MessageWindowsEvent(const UiEvent& event);
// the readers of the open message windows, to build their views again after a setting they follow changed (the
// previews: Reader::Rebuild)
std::vector<Reader*> MessageWindowReaders();
// the UI test's look at the previews of the message in the first message window (Preview::TestPreviews), -1 for none
int64_t MessageWindowTestPreviews(const std::wstring& query);
// a key in a message window that is one of its shortcuts (Esc, Delete, Ctrl+R, Ctrl+Shift+R, Ctrl+F, Ctrl+P): true when
// handled
bool MessageWindowKey(const MSG& msg);
// the message windows, gone, before the core and the mailbox they use are
void DestroyMessageWindows();

// ---- inspector.cpp ----

// the tabs of the Message Inspector, in their order
enum class InspectorTab { Structure, Headers, Source };
// the Message Inspector of `folder`/`uid` (Message > Advanced > Inspect Message, View > Message Source) on `tab`: a
// window of its own, brought to the front when it is open already; the message downloaded first when it is not yet
void OpenInspector(PeCore* core, int64_t folder, uint64_t uid, InspectorTab tab);
// Message > Advanced > Copy BODYSTRUCTURE: the server's BODYSTRUCTURE of the message on the clipboard, fetched first
// when it is not here yet (copied at StructureFetched; a beep when it can not be)
void CopyBodyStructure(HWND owner, PeCore* core, int64_t folder, uint64_t uid);
// the core's events for the open inspectors: the message downloaded, the server's BODYSTRUCTURE here
void InspectorsEvent(PeCore* core, const UiEvent& event);
// a key in an inspector that is one of its shortcuts (Ctrl+1 to Ctrl+3, Ctrl+F, Enter in Find, F3): true when handled
bool InspectorKey(const MSG& msg);
// the UI test's look at the inspector in front (kTestInspector): "ready", "parts", "problems", "wire", "label <n>",
// "select <section or type>", "tab <n>", "mode wire|outline", "decoded 0|1", "line", "tinted <line>"; 0 for none
LRESULT InspectorTest(const std::wstring& query);
// the inspectors closed, before the core they hold inspections of is
void DestroyInspectors();
// File > Save As of one message: where, then its source written there as an .eml
void SaveMessageAs(HWND owner, PeCore* core, int64_t folder, uint64_t uid);
// Message Properties: its General tab (pe_message_properties) and its Details tab (`headers`, with Message Source...)
void MessagePropertiesDialog(HWND owner, PeCore* core, int64_t folder, uint64_t uid, const std::wstring& subject,
                             const std::wstring& headers);

// ---- main.cpp ----

// the main window back from the tray (or the taskbar), in front
void ShowMain();
// a card's picture was set or taken away (Contact Properties): the list's rows of its address show it again
void ContactPictureChanged();
// a new message from a mailto: link (the core reads it), from `account`, or from the account of what the main window
// shows when 0
void OpenMailto(const std::wstring& link, int64_t account = 0);
// a new message from `draft` (none: nothing), from `account`, the account shown when 0
void OpenDraft(core::Draft draft, int64_t account);
// a new message to `to` (as it goes in the To field), from the account of what the main window shows (Write To)
void WriteTo(const std::wstring& to);
// the words put into the Find box of the main window, which searches for them at once (the rule editor's Show)
void SearchFor(const std::wstring& words);
// File > Import Settings and Accounts (and Add Mail Account's link before the first account): the import, then the
// app preferences it brought set (what else it changed comes as the core's events); the first account added, 0 for
// none
int64_t ImportSetup(HWND owner);
// a restore point of sync opened in the import window (History's Open), then the app preferences it brought set
void ImportRestorePoint(HWND owner, core::SetupFile file);
// what the user did, said in the main window's status bar (Sync is on)
void SayInStatusBar(const std::wstring& text);

// ---- mailbox.cpp ----

// an event of the core, copied on the worker thread and posted to the window thread
struct UiEvent {
    PeEventKind kind;
    int64_t account;
    int64_t folder;
    uint64_t uid;
    PeFailureKind failure;
    std::wstring message;
    // the Message-ID of a draft, for DraftSaved; the notification's text, for NewMail (`message` its title)
    std::string detail;
    // how many messages, for NewMail and RulesApplied; how many addresses got a key, for KeysFound
    uint64_t count = 0;
};

// ---- columnrow.cpp ----

// a colour `part` of the way from `from` to `to`, out of 255
COLORREF MixColors(COLORREF from, COLORREF to, int part);
// a date as the Columns list writes it now: today's time, the weekday this week, the day and month this year, the whole
// date before
std::wstring ListDate(int64_t seconds);

// ---- listpictures.cpp ----

// the senders' pictures of the Columns list, drawn by the core once for each key and size and kept for the run
class ListPictures {
public:
    ~ListPictures();
    void Init(PeCore* core) { core_ = core; }
    // the picture `key` drawn `size` pixels square; nullptr while the core draws it (asked once) or when there is none
    HBITMAP Get(uint64_t key, int size);
    // a PictureReady of `request`: the key whose picture is now there, 0 for none
    uint64_t Ready(uint64_t request);
    void Clear();

private:
    struct Picture {
        HBITMAP bitmap = nullptr;
        // the core is drawing it: not let go of
        bool pending = false;
        // when it was last drawn, for letting go of the oldest
        uint64_t used = 0;
    };
    void Trim();

    PeCore* core_ = nullptr;
    // by key and size
    std::map<std::pair<uint64_t, int>, Picture> pictures_;
    // the requests the core is drawing, and what for
    std::unordered_map<uint64_t, std::pair<uint64_t, int>> requests_;
    uint64_t clock_ = 0;
};

// the folder tree, the message list and the reading pane
class Mailbox {
public:
    void Create(HWND parent, PeCore* core);
    // releases the WebView2 and the fonts, before COM is shut down
    void Destroy();
    // places the panes: the tree in `tree`, the list and the reading pane in `list` and `reader`
    void Layout(const RECT& tree, const RECT& list, const RECT& reader);
    // WM_NOTIFY and WM_COMMAND of the panes; true when handled
    bool OnNotify(NMHDR* header, LRESULT& result);
    bool OnCommand(WORD id, WORD code);
    // the Find box: placed at the right of the toolbar row, focused (Ctrl+Shift+F), cleared (Esc)
    // places the Find box at the right of the toolbar row, as wide as the buttons leave room for; returns its left
    int PlaceFind(const RECT& row, int buttonsRight);
    // the UI test's stand-ins for what the system does: a drag of the selected messages dropped into the folder `dir`
    // as Explorer drops it (the files written, -1 for none), and files dropped onto the tree item `item`; the effect
    int TestDragOut(const std::wstring& dir);
    // the UI test's click on a link of the message shown: whether it was one of the document's own
    bool TestLink(const std::wstring& uri) { return reader_.FollowLink(uri.c_str()); }
    // the UI test's look at the parts of a signed or encrypted message shown (Reader::TestFrames)
    int64_t TestFrames() { return reader_.TestFrames(); }
    int64_t TestStack(const std::wstring& ask) { return reader_.TestStack(ask); }
    // the UI test's look at the last Find in This Message (Reader::TestFound), and at the message shown: 1 when it has
    // loaded with this subject, or with none given when it is the message of the selected row (Reader::TestShown)
    int TestFound() const { return reader_.TestFound(); }
    int TestShown(const std::wstring& subject);
    // the UI test's count of requests of the message shown to the internet (Preview::RemoteRequests)
    int TestRemoteRequests() const { return reader_.RemoteRequests(); }
    // the UI test's look at the previews of the message shown (Preview::TestPreviews)
    int64_t TestPreviews(const std::wstring& query) { return reader_.TestPreviews(query); }
    // the reader of the message shown, to build its view again after a setting it follows changed (Reader::Rebuild)
    Reader* MessageReader() { return &reader_; }
    DWORD TestDropFiles(HTREEITEM item, const std::vector<std::wstring>& paths);
    // what a background save or forward of several messages finished with (WM_FILES_DONE)
    void FilesDone(LPARAM done);
    // files dropped onto a folder, imported after the drop (WM_IMPORT_DROPPED)
    void ImportDropped(WPARAM folder, LPARAM files);
    // several messages saved into a folder each as its own file, or forwarded attached to one message, off the window
    // thread
    void SaveSelectedInto(HWND owner);
    void ForwardSelected();
    // WM_DRAWITEM of the search field's magnifier and clear button; false for other controls
    bool OnDrawItem(const DRAWITEMSTRUCT& item);
    void FocusFind();
    // File > Save As (the message shown, as an .eml), Print (the message shown), Import Messages (into the folder)
    void SaveShownAs(HWND owner);
    void PrintShown();
    // File > Print Conversation: every message of the shown message's conversation
    void PrintConversation();
    // File > Properties (Alt+Enter): the General and Details tabs of the message shown
    void ShowProperties(HWND owner);
    // View Source: the whole message as the server has it, in the Message Inspector's Source tab
    void ShowSource(HWND owner);
    // Message > Advanced: the inspector of the message shown, its BODYSTRUCTURE or its place on the server copied, the
    // copy in the store downloaded again
    void InspectShown(HWND owner);
    void CopyShownBodyStructure(HWND owner);
    void CopyShownLocation(HWND owner);
    void DownloadShownAgain(HWND owner);
    // the Advanced submenu, for the Message menu and the message's right-click menu
    static HMENU AdvancedMenu();
    // Add Sender to Address Book: the sender of the message shown, what was done said in the status bar
    void AddSenderToBook(HWND owner);
    // the message list's right-click menu at `screen`, or at the selected row for (-1, -1) (the menu key)
    void MessageMenu(POINT screen);
    HWND List() const { return list_; }
    HWND Tree() const { return tree_; }
    // the right-click menu while it is open, for the UI test
    HMENU OpenMenu() const { return lastMenu_; }
    void Import(HWND owner);
    bool ClearFind();
    void ResetFind();
    // the words of the Find box as a search takes them (trimmed)
    std::wstring FindBoxWords() const;
    void OnTimer(UINT_PTR id);
    void OnEvent(const UiEvent& event);
    // a folder was clicked, or the list's order or grouping changed, and its list is read off the window thread
    // (pe_list_view_load, after the click is painted): meanwhile the list before stays, dimmed, and the status bar
    // keeps its counts
    bool ListPending() const { return listPending_; }
    // a command of the menus, toolbar or keys that acts on the list (`id`, `code` of its WM_COMMAND) while that list
    // waits: run once it is drawn (or could not be read); false when it does not wait
    bool DeferCommand(WORD id, WORD code);
    // the UI test's look at the list: 9 a load of it not here yet, else of the last folder clicked: 10 none clicked, 11
    // its list read before the highlight was painted, 12 the highlight painted first
    int TestListOrder() const { return listPending_ || loadRequest_ ? 9 : testListOrder_ + 10; }
    // the UI test holds the list of a folder clicked unread (`hold`), to see it waiting, and lets it go
    void TestHoldList(bool hold);
    // the deep test's driver (scripts/deep-driver.ps1, with --test-hooks only): a request in tab-separated words
    // (`account`, `open`, `move`, `group`, `select`, `scroll`, `quiet`, `observe`); 11 done, 10 not, an account's id
    // plus 10 for `account`. `observe <file>` writes what the window shows to the file as JSON, in the words of
    // core/crates/pe-deep/src/model.rs
    LRESULT TestDeep(const std::wstring& request);
    // whether the rows drawn are the list as the core reads it now (the deep test's quiet)
    bool DrawnCurrent();
    // the list's loads and pages, for the deep test's report
    std::string DeepNotes() const;
    // the accounts changed: builds the tree again
    void Reload();
    // a contact's picture changed: the rows (and their picture keys) read again, the selection kept
    void ReloadRows() { ReloadList(); }
    // what the last action on messages did, for the status bar (IDC_LIST, kSaid)
    const std::wstring& Said() const { return said_; }
    // the selected messages read or unread
    void MarkSelected(bool seen);
    // how many messages are selected, and what they are in numbers (count 0 with none); none while a list waits
    size_t SelectedCount() const;
    const PeSelectionSummary& Summary() const { return summary_; }
    // Edit > Select All: every message of the list
    void SelectAll();
    // Edit > Undo: the last move, delete or junk taken back; what the menu calls it, empty when there is nothing
    void Undo();
    std::wstring UndoLabel() const;
    // every message of the selected folder read, or of every Inbox from All Inboxes (Edit > Mark All Read, the folder's
    // menu); nothing while searching. Off the window thread, the status bar told once done (Acted)
    void MarkAllRead();
    // every message of `account` read (the account row's menu), as MarkAllRead
    void MarkAccountRead(int64_t account);
    // the message `uid` of `folder` shown: its folder chosen in the tree, the message selected in the list
    void ShowMessage(int64_t folder, uint64_t uid);
    // the window shown the first time: All Inboxes (two or more accounts) or the first account's Inbox chosen, and its
    // newest message selected
    void SelectStart();
    // the selected messages junk ($Junk, into the Junk folder) or not junk ($NotJunk, into the Inbox)
    void MarkJunk(bool junk);
    // out of the Inbox into the account's Archive (on Gmail every label taken off)
    void ArchiveSelected();
    // Create Rule from Message: the editor of a new rule for the sender or the mailing list of the message shown
    void CreateRuleFromShown(HWND owner);
    // the words put into the Find box, searched for at once
    void Search(const std::wstring& words);
    // every selected message can be archived
    bool CanArchive() const;
    // whether the selected messages, or else the folder, are in a Junk folder: the toolbar offers Not Junk there
    bool InJunk() const;
    // the mailing-list bar's button or Message > Unsubscribe from List for the message shown, after asking: what the
    // status bar says; in `draft` the message to write when the list wants one
    std::wstring Unsubscribe(core::Draft& draft);
    // the message shown offers leaving its mailing list
    bool CanUnsubscribe() const;
    // the account of the message shown, 0 for none
    int64_t ShownAccount() const;
    // the one-click unsubscribe `request` done, or not for `problem`: what the status bar says, empty for another
    std::wstring Unsubscribed(uint64_t request, const std::wstring& problem);
    // what was done to messages, in the main window's status bar (the message windows say it there too)
    void Say(const std::wstring& text);
    // the selected messages into Deleted Items (for good from there, asked first), the next one selected
    void DeleteSelected();
    // asks for a folder of their account and moves the selected messages there
    // Move to Folder, or Copy to Folder with `copy`
    void MoveSelected(HWND owner, bool copy = false);
    // flags the selected messages, or takes their flags away when all of them have one
    void FlagSelected();
    // flags the selected messages in colour `color` (1 red to 7 gray, Apple Mail's), or takes flag and colour away
    // (0)
    void FlagColor(int color);
    // the Flag submenu: the seven colours with their flags, then Clear Flag (IDM_FLAG_COLOR + n, IDM_FLAG_CLEAR);
    // owned by the menu it is put in
    HMENU FlagMenu();
    // its items as the selection is now: the colour every selected message has checked, Clear Flag when one is flagged
    void UpdateFlagMenu(HMENU menu);
    // a folder in the selected one (at the top of the selected account), renaming and deleting the selected one
    void NewFolder(HWND owner);
    void RenameFolder(HWND owner);
    void DeleteFolder(HWND owner);
    // Deleted Items or Junk E-mail emptied for good, after asking
    void EmptyFolder(HWND owner);
    // the message below the one shown in the list (`forward`), or above it, selected and shown as a click would
    void SelectNeighbour(bool forward);
    // the next unread message of the list after the one shown; with none, after asking, the next folder with unread
    // mail and its first unread message
    void NextUnread(HWND owner);
    // a folder chosen in the Move and Copy window's tree of every account, selected in the tree
    void GoToFolder(HWND owner);
    // Find in This Message in the reading pane (`again`: F3, the next place of the words)
    void FindInMessage(HWND owner, bool again);
    // the folder shown is Deleted Items or Junk E-mail with messages in it
    bool CanEmptyFolder() const;
    // Edit > Mark All Read applies to the list shown: a folder's or All Inboxes'
    bool CanMarkAllRead() const;
    void LoadPictures();
    // WM_SETCURSOR and WM_CTLCOLORSTATIC of the main window for the information bar of blocked pictures (a hand, the
    // information colors); false for other windows
    bool OnSetCursor(HWND window);
    bool OnCtlColor(HWND window, HDC dc, LRESULT& brush);
    // "12 messages, 3 unread" for the status bar, with ", 2 selected" when more than one is
    std::wstring Counts() const;
    // the name of the selected folder (or account), for the folder bar and the title; empty with nothing selected.
    // While searching, where it looks: "All folders", or the one folder named (in:sent)
    std::wstring SelectedName() const;
    // the bar over the list while searching: what was found for which words (and how many messages the search does
    // not know the text of yet); shown or hidden, the list laid out again when that changes
    void UpdateSearchBar();
    std::wstring AccountName(int64_t account) const;
    std::wstring AccountEmail(int64_t account) const;
    // the provider the account signs in to through the browser, NONE for a password
    // what the account signs in with through the browser; NONE for a password
    SignInChoice SignIn(int64_t account) const;
    // the account of the selected folder, the first account without one; 0 when there is none
    int64_t CurrentAccount() const;
    // the account whose own row is selected in the tree (the account row's menu is for it), 0 when another row is
    int64_t SelectedAccount() const;
    // the account whose properties the selected row's menu opens: a heading's, or a row named after its account
    int64_t PropertiesAccount() const;
    // the account Sign In Again acts on: the chosen row's, else the one the bar over the list speaks for; 0 for none
    int64_t SignInAccount() const;
    // what an account's state asks of the user (the bar's button, a click on a row's mark), run by the main window
    std::function<void(int64_t account)> onStatusAction;
    // AccountStateChanged: the tree's marks and the bar over the list read again
    void AccountStateChanged();
    // the bar over the list, shown for the account the core says the chosen row's list speaks for
    // (pe_status_account_for), or hidden
    void UpdateAccountBar();
    // DownloadProgress, or another list shown: the first download of the list's folders read again, for the bar over
    // the list and the words of an empty one
    void UpdateDownload();
    void DrawDownloadBar(const DRAWITEMSTRUCT& item) const;
    // how far the first download shown is, in thousandths; -1 when its bar draws no progress (waiting, not counted)
    int DownloadPermille() const;
    // the UI test's look at the bar of a first download: 0 hidden, 1 shown without progress, 10 plus its thousandths
    int TestDownloadBar() const;
    // the UI test's look at the mark of the first tree row labelled as the text (its unread count left out): 10 plus
    // its PeAccountMark, 0 when there is no such row; with a line break and a tooltip after the label, 1 when the row's
    // tooltip is another. "Account<Tab>Folder" is a folder of that account, "Account<Tab>" its heading. With
    // "download:" first, its first download's: 10 none, 20 its mark (running now), 21 waiting (no mark, a tooltip)
    int TestTreeMark(const std::wstring& asked) const;
    // the UI test's look at the middle of an empty list: 11 when it says the text (its title, or its title and the
    // words under it on a line of their own), 12 when it says other words, 10 when the list has rows or says nothing
    int TestEmptyList(const std::wstring& text) const;
    // File > Folder > New Folder applies to the row selected in the tree
    bool CanNewFolder() const;
    // the selected account row, or the selected Inbox under All Inboxes, moved `step` places in the accounts' order (-1
    // up, 1 down): the account menu's Move Up and Move Down
    void MoveAccount(int step);
    // the account `folder` is in, 0 when it is not known
    int64_t AccountOf(int64_t folder) const;
    // whether `folder` is the Inbox of its account
    bool IsInbox(int64_t folder) const { return inboxFolders_.contains(folder); }
    // a reply, reply to all or forward of the message shown, made off the window thread: `done` gets it (empty when the
    // message is not here) with the account to write from; false when no message is shown
    bool DraftOfShown(PeDraftKind kind, std::function<void(core::Draft, int64_t)> done);
    // the selected message in a window of its own (double-click or Enter); a draft in a compose window instead, to go
    // on writing it, once it is fetched when it is not yet
    void OpenSelected();
    // the saved draft read for OpenSelected is here (ReadDone `request`): in a compose window
    void OpenDraftRead(uint64_t request);
    // the list as it is now: what it shows and in which order, for Previous and Next in a message window
    MessageListOrder ListOrder() const;
    // whether the list has a row a conversation (Tools > Options, kept for the next start), and turning that on or off
    bool Grouped() const { return pe_list_view_grouped(view_.get()); }
    void SetGrouped(bool on);
    // Options' Conversation order changed: kept, the selected row's message opened again in it
    void SetNewestFirst(bool on);
    // a frame of a reading pane's stack (stack.h) on its one message, never the conversation's row in the list: Mark as
    // Unread or Delete done off the window thread, the message in a window of its own, a draft opened to finish it
    void FrameAction(int64_t folder, uint64_t uid, PeAction action);
    void OpenMessage(int64_t folder, uint64_t uid);
    void EditDraft(int64_t folder, uint64_t uid);
    // Next and Previous Message in Conversation, Open All and Fold All Messages: the conversation in the reading pane
    void ConversationCommand(WORD id);
    // whether the reading pane shows a conversation (View's conversation commands act on it)
    bool ShowsConversation() const;
    // Message > Watch Conversation (PE_ACTION_WATCH) and Ignore Conversation (PE_ACTION_IGNORE) on the selected
    // messages' conversations, or the mark taken away when all of them have it; the status bar says what was done
    void MarkConversations(PeAction action);
    // the check marks of those two in `menu`: checked when every selected message has the mark
    void UpdateConversationMarks(HMENU menu);
    // View > Hide Ignored Conversations, kept for the next start, and turning it on or off
    bool HideIgnored() const { return hideIgnored_; }
    void SetHideIgnored(bool on);
    // View > Hide Read Messages and the toolbar's Unread: every folder's unread messages only, kept for the next
    // start; a message read stays listed until the list shows another folder (the core keeps it)
    bool UnreadOnly() const { return unreadOnly_; }
    void SetUnreadOnly(bool on);
    // the list subclassed: no clicks, keys or scrolling while the list of a folder chosen waits; true when taken
    bool OnListInput(UINT message, WPARAM wParam, LPARAM lParam);
    // where the list hit-tests a mouse message: in Columns, whose rows are drawn across the list's width over columns
    // only its own, the row's start, so a click anywhere on a row selects it
    LPARAM ListMousePoint(UINT message, LPARAM lParam) const;
    // the Columns layout (`on`): the list a row of three lines a message, without column headings, "Sorted by" over
    // it; or the classic columns. The selection and the row in view stay
    void SetColumns(bool on);
    bool Columns() const { return columns_; }
    // Tools > Options > Show senders' pictures in the message list: a brand's logo or the initials beside each row of
    // the Columns list, kept for the next start
    bool ListPicturesShown() const { return listPictures_; }
    void SetListPictures(bool on);
    // the UI test's look at the row of the message `subject`: 12 its picture drawn, 11 its initials, 10 neither, 0 no
    // such row shown
    int TestRowPicture(const std::wstring& subject);
    // the UI test's look at a field of a row ("subject\nfield\nvalue"; the field thread_label, the count beside a
    // conversation's row, or reactions, the badge after its subject): 1 the row of that subject has that value, 2
    // another, 0 no such row shown or no such field
    int TestRowField(const std::wstring& text);
    // the UI test's look at where the list's top row starts: 1000 plus its top in the list's client area (the header's
    // room above it, if any); 0 for an empty list
    int TestListTop() const;
    // View > Sort By: by `field` (starting its own way when it is another field), and which way
    void SortBy(PeSortField field);
    void SetAscending(bool ascending);
    // the Sort By menu, for the View menu and the "Sorted by" button (owned by the menu it is put in), and its check
    // marks as the list is sorted now
    static HMENU SortMenu();
    void UpdateSortMenu(HMENU menu) const;
    // the selected row's message opened again (the conversation order changed, keys changed what it says)
    void ReopenShown();

private:
    struct Page {
        uint64_t offset = 0;
        core::MessageList rows;
    };

    // what each row of the tree is, as the core gives it (pe_folder_tree): a tree item's data is its index in treeRows_
    struct TreeRow {
        PeTreeRowKind kind = PE_TREE_ROW_KIND_FOLDER;
        // the same from one reading to the next ("folder:12"): the shape of the tree and the row to select again
        std::string key;
        int64_t account = 0;
        int64_t folder = 0;
        // how far in: 0 at the top
        uint32_t depth = 0;
        std::wstring label;
        // what the folder bar and the title say while it is selected ("Inbox - Work")
        std::wstring title;
        // the count shown while open, and while collapsed
        uint64_t count = 0;
        uint64_t countCollapsed = 0;
        bool bold = false;
        bool boldCollapsed = false;
        bool dropTarget = false;
        bool reordersAccounts = false;
        bool accountProperties = false;  // its menu ends with Account Properties
        PeTreeMenu menu = PE_TREE_MENU_NONE;
        // what it lists when selected (pe_list_view_set_list with `folder`)
        PeTreeList list = PE_TREE_LIST_NONE;
        // it has rows under it, which show when it starts open; the user's opening and closing of it kept by `key`
        bool parent = false;
        bool startsOpen = false;
        bool remembersOpen = false;
        // where New Folder makes a folder with this row selected: the account (0: not here) and the parent (0: the top)
        int64_t newFolderAccount = 0;
        int64_t newFolderParent = 0;
        int icon = 0;
        // the sign-in state of its account on the rows that stand for it (PeTreeRow mark), drawn in place of the
        // count, and its tooltip
        PeAccountMark mark = PE_ACCOUNT_MARK_NONE;
        std::wstring markTip;
        // its messages are still being downloaded the first time (PeTreeRow downloading): a quiet sync mark after its
        // count, where no account's mark is, and the core's words as its tooltip
        bool downloading = false;
        std::wstring downloadTip;
        // of `downloading`: it downloads now (PeTreeRow download_running), so its mark is drawn; one waiting its turn
        // has the tooltip alone
        bool downloadRunning = false;
    };
    // whether a row has a mark drawn after its name: its account's, or the quiet one of a first download running now
    static bool HasMark(const TreeRow& row) {
        return row.mark != PE_ACCOUNT_MARK_NONE || (row.downloading && row.downloadRunning);
    }
    static TreeRow RowFrom(const PeTreeRow& row);
    // the rows of a reading of the folder list, in their order
    static std::vector<TreeRow> RowsOf(const PeTree* tree);
    // the tree built again from `rows`, read from `tree`, the row selected before selected again
    void Rebuild(const PeTree* tree, std::vector<TreeRow> rows);
    // the rows inserted into the tree, each under the last row one level up
    void FillTree(std::vector<TreeRow> rows);
    // what the account's folders are for (drafts, Inbox, junk, emptiable), their names and their account
    void LoadFolderFacts(int64_t account);
    // the row of a tree item, nullptr for none
    const TreeRow* RowAt(HTREEITEM item) const;
    // the row selected in the tree, nullptr for none
    const TreeRow* SelectedTreeRow() const;
    // the row of `key` selected again after the tree was built from `tree` (or what the core says stands for it now)
    void Reselect(const PeTree* tree, const std::string& key);
    // the item of the row with `key`, nullptr when the tree has none
    HTREEITEM FindRow(const std::string& key) const;
    // the row a folder chosen from outside the tree is selected on (an account's Inbox is under All Inboxes with
    // several accounts); nullptr when the tree has none
    HTREEITEM RowOf(int64_t folder) const { return FindRow("folder:" + std::to_string(folder)); }
    // the right-click menu of an account's own row
    void AccountMenu(POINT screen);
    // Move Up and Move Down in `menu` for the selected account row or Inbox under All Inboxes, greyed at the ends
    void AppendMoveItems(HMENU menu) const;
    // the accounts' order: an account's own row, or its Inbox under All Inboxes, dragged above or below another of
    // the same level (TVN_BEGINDRAG); an insert mark shows where it goes, Esc or a right click cancels
    void DragAccount(const NMTREEVIEWW& drag);
    // the rows a drag of `item` moves it among: the accounts' own rows, or the Inboxes under All Inboxes
    std::vector<HTREEITEM> SiblingRows(HTREEITEM item) const;
    // the account a row orders: an account's own row or its Inbox under All Inboxes; 0 for another row
    int64_t AccountOfRow(HTREEITEM item) const;
    // the account ids in their order, as the tree shows them
    std::vector<int64_t> AccountOrder() const;
    // where among `rows` a drop at `client` (the tree's pixels) puts the row: before the row at that index, or after
    // the last one at rows.size()
    size_t DropGap(const std::vector<HTREEITEM>& rows, POINT client) const;
    // the insert mark at the gap `gap` among `rows`, none for kNoGap
    void ShowGap(const std::vector<HTREEITEM>& rows, size_t gap);
    // `account` put at `index` of the accounts' order, the tree built again with the row of `key` selected
    void PlaceAccount(int64_t account, size_t index, std::string key);
    // the rows opened or closed the other way than they start, kept for the next start by their keys; read in Reload,
    // written when a row is opened or closed
    void LoadFlippedRows(const std::vector<int64_t>& accounts);
    void SaveFlippedRows() const;
    void OnRowExpanded(const NMTREEVIEWW& change);
    // the counts and bold of the rows from the core's rows again; the tree built again when its rows changed
    void UpdateCounts();
    // a folder changed: the counts updated a moment later, once for many changes (TIMER_COUNTS)
    void ScheduleCounts();
    void ShowRow(HTREEITEM item);
    // a row chosen by the app (not clicked): every closed row above it opened so it is seen, which is not kept as the
    // user's opening, then selected
    void ChooseRow(HTREEITEM item);
    // what a list load selects in place of the selection, which the core finds again where it is now otherwise (the
    // message shown, several, Select All): the message `selectUid` of `selectFolder` (opening the folder's row when the
    // list does not have it, with `chooseFolder`), or the row `after` (where the rows an action took out of the list
    // were). What Undo brought back is selected in their place while undoPending_
    struct LoadPlan {
        int64_t selectFolder = 0;
        uint64_t selectUid = 0;
        bool chooseFolder = false;
        int after = -1;
        // selectionChanges_ when it started: the user chose other messages while it was read when it is not that
        uint64_t selectionAt = 0;
    };
    // the list read again off the window thread, the selection kept; with `dim` the list before dimmed meanwhile, as it
    // is going to show something else (another order, a search, the conversations grouped)
    void ReloadList(bool dim = false);
    // the list read off the window thread (pe_list_view_load) for `plan`; with `dim` the list before dimmed and not
    // taking input until it is drawn (the order, the grouping, what it shows changed)
    void LoadList(const LoadPlan& plan, bool dim);
    // the load for `plan` asked of the core with what is selected, the one before dropped
    void StartLoad(const LoadPlan& plan);
    // ListReady and ListPageReady of `request`
    void OnListLoaded(uint64_t request);
    void OnPageLoaded(uint64_t request);
    // the load `load` (NULL: an empty list) drawn with the rows it selected
    void ShowList(const PeListLoad* load, const PeListLoadInfo& info);
    // the counts and the rows of a load, `first` its first page
    void ShowRows(const PeListLoadInfo& info, Page first);
    // a load that could not be read: the list shown stays, the status bar says `why` (empty: nothing)
    void ListNotRead(const std::wstring& why);
    // the commands that waited for the list (DeferCommand) run
    void RunDeferred();
    // the load and the pages asked for not waited for any more
    void DropLoads();
    // a page read kept, the least recently used dropped when there are too many
    void KeepPage(Page page);
    // the list dimmed while it waits for a load (step 1's wait), the selection cleared too with `clearSelection`
    void BeginWait(bool clearSelection);
    // the page of rows at `offset` asked for, unless it is here or asked for already
    void RequestPage(uint64_t offset);
    // the loads and reads not waited for any more: the window closes
    void CancelLoads();
    // whether the list has what words typed found, in every folder (with a Folder column), rather than a folder
    bool Searching() const;
    void ShowFolderColumn();
    // From or To as the core says (`recipients`: Sent Items and Drafts list To)
    void ShowPersonColumn(bool recipients);
    std::wstring RowFolder(int64_t folder) const;
    // the row `index` for drawing: nullptr while its page is not here, which is then asked for (with the page after it)
    // off the window thread, its rows drawn once it is here
    const PeMessage* Row(int index);
    // the row `index` if its page is read already, nullptr otherwise; reads nothing
    const PeMessage* CachedRow(int index) const;
    // the pages of the rows in sight not here asked for, whenever those rows were painted
    void AskOnScreen();
    // whether the row `index` is on screen (the one partly shown at the bottom too)
    bool InSight(int index) const;
    // the row `index` for a command: its page read now when it is not here (nullptr while the list itself loads)
    const PeMessage* RowNow(int index);
    const PeMessage* SelectedRow();
    // the reading pane emptied; with "There is no message selected." in it unless a message is `loading`
    void ClearReader(bool loading = false);
    // the row (its own message) the reading pane was opened from, which a conversation shown keeps while a click in
    // it moves the focus to another of its messages
    std::pair<int64_t, uint64_t> readerRow_{};
    // the message the app chose (Next Unread, Show Message, a notification), selected in the reading pane's stack once
    // its conversation's row is selected
    std::pair<int64_t, uint64_t> frameWanted_{};
    // the message of the reading pane marked read a moment after it is shown (TIMER_MARK_READ)
    void OnMessageShown();
    // TIMER_MARK_READ is running: the read mark is still to come (the deep test's "quiet" waits for it)
    bool markReadPending_ = false;
    // in the middle of the list while it has no rows: why, and what to do about it
    void DrawEmptyList(HDC dc) const;
    // the words of DrawEmptyList: false when it says nothing
    bool EmptyWords(std::wstring& title, std::wstring& more) const;
    // the selection taken from the list again (a message, or the positions of several), its summary, and with several
    // the reading pane saying how many
    void TakeSelection(bool rebuild);
    std::vector<int> SelectedRows() const;
    // the rows at `positions` selected
    void SelectPositions(const PePositions* positions);
    // `action` done to the selected messages off the window thread (pe_selection_act_start); once done (Acted) the status
    // bar told what was done, and the row after them selected when they left the list; true when it was started
    bool Act(PeAction action, int64_t to = 0);
    // Delete, Archive or Move of the selection, its conversations' messages in other folders too when there are some
    // and the user says so (This Folder Only, Whole Conversation)
    void ActOnConversations(PeAction action, int64_t to = 0);
    // an Acted of an action started here
    void OnActed(const UiEvent& event);
    // a command that needs the numbers of a whole list's selection (Select All), counted off the window thread: `then`
    // kept for when they are here (SummaryDone) and true; false when they are here, the caller going on at once
    bool AfterSummary(std::function<void()> then);
    // the count of a whole list's selection done (ReadDone `request`): what waited for it run, or dropped when it failed
    void SummaryDone(uint64_t request);
    // that count not waited for any more, and what waited for it dropped
    void DropSummary();
    // the reading pane's page saying how many messages are selected, with several
    void ShowSummaryPage();
    // the messages of a whole list's selection listed, for what goes through them one by one (a drag, a save)
    void ListSelection();
    // ActionUndone: the core's words in a bar over the list, until its close button is clicked (`text` empty hides it)
    void ShowUndone(const std::wstring& text);
    // the list changed its selection: taken once it is done changing it (TIMER_SELECTION)
    void ScheduleSelection();
    // the row the selection is replaced by once the selected rows left the list: the one after the last of them
    int RowAfterSelection() const;
    void FolderMenu();
    // the name and whether it is the Inbox or a special folder (not renamed or deleted); false when not found
    bool FolderOf(int64_t folder, std::wstring& name, bool& fixed) const;
    // the selection taken again; with `rebuild` false the messages selected stay as they were (a list load selected
    // them again where they are now) and only their numbers are taken
    void OnSelectionChanged(bool rebuild = true);
    // another folder (or All Inboxes) shown; false when it was already the one shown (and the main window was not told).
    // Its list is read after the paint (DeferList)
    bool OnFolderSelected(int64_t folder, PeTreeList list);
    // the list of the folder chosen read once the tree's highlight, the folder bar and the title are painted; the list
    // before dimmed meanwhile. A newer click replaces it
    void DeferList();
    // TIMER_LOAD_LIST: the load of the list deferred started
    void LoadPendingList();
    // the list ends waiting: its timers stopped, the UI test told whether the highlight was painted first
    void EndPending();
    // over the list while it waits: the window colour at PE_LIST_DIM, and "Loading..." once it waited PE_LIST_LOADING_MS
    void DrawPending(HDC dc) const;
    // the tree's NM_CUSTOMDRAW: the marks of the accounts that are not signed in or can not connect, drawn over the
    // room their rows keep after the label; while a list waits, whether the row chosen was painted highlighted
    void TreeCustomDraw(NMTVCUSTOMDRAW* draw, LRESULT& result);
    // where the mark of a row is drawn, in the tree's pixels; false for a row without one
    bool MarkRect(HTREEITEM item, RECT& rect) const;
    // the row whose mark is at `client` (the tree's pixels), nullptr for none
    HTREEITEM MarkAt(POINT client) const;
    // the tree's mouse over a mark: the hand, and a click runs its account's action rather than choosing the row
    static LRESULT CALLBACK TreeProc(HWND hwnd, UINT message, WPARAM wParam, LPARAM lParam, UINT_PTR, DWORD_PTR data);
    // an information bar over the list (the account's state, an action the server did not do): placed at the top of
    // `list`, which keeps the room under it, with its button at its right; drawn with its picture and words
    void LayoutInfoBar(HWND bar, HWND button, int buttonWidth, const std::wstring& words, RECT& list,
                       const std::wstring& detail = L"") const;
    void DrawInfoBar(const DRAWITEMSTRUCT& item, HWND button, const std::wstring& words, const std::function<void(HDC, int, int)>& icon,
                     const std::wstring& detail = L"") const;
    // some row of the tree has an account's mark: only then is each row's drawing and a click looked at for one
    bool anyMark_ = false;
    // the spaces a marked row's name keeps for its mark, by the font it is drawn in (measured once a tree's filling)
    std::unordered_map<HFONT, std::wstring> markRooms_;
    std::wstring MarkRoomOf(HFONT font);
    // a folder changed: the list read again once for the changes of PE_LIST_GATHER_MS (TIMER_RELOAD), unless it is up
    // to date by then
    void ScheduleReload();
    // whether the list has messages of several folders: a search, or All Inboxes (with a Folder column)
    bool SeveralFolders() const;
    // the row of the message `uid` of `folder` selected in the list once it is read again (its conversation opened);
    // with `chooseFolder`, its folder chosen in the tree when the list does not have it
    void SelectInList(int64_t folder, uint64_t uid, bool chooseFolder = false);
    void CustomDraw(NMLVCUSTOMDRAW* draw, LRESULT& result);
    // a row's font: bold as the core says (unread, or a collapsed conversation with an unread message), or the list's
    HFONT RowFont(const PeMessage& row) const;
    // the selected messages in numbers (summary_), as the core knows them now: a whole list's counted off the window
    // thread
    void RefreshSummary();
    // the text of an ignored conversation's row grey, unless the row is selected
    void RowColors(NMLVCUSTOMDRAW* draw, int index, const PeMessage* row) const;
    // the Subject cell of a list grouped by conversation, drawn whole: a conversation's + box (a mark only, the row
    // never opens) and how many messages it has
    void DrawSubject(HDC dc, int index, const PeMessage& row);
    // the Subject cell of the row `index`, and where the + box is in such a cell
    RECT SubjectCell(int index) const;
    static RECT ThreadBox(const RECT& cell);
    static void DrawThreadBox(HDC dc, const RECT& box);
    // the row `row` alone selected, focused and in view, and followed at once
    void SelectOnly(int row);
    void DrawRowIcons(HDC dc, int index, const PeMessage& row);
    void FillRowStart(HDC dc, int index, bool selected) const;
    void RepaintRows(int from, int to) const;
    look::Role SelectionColor() const;
    void DisplayInfo(NMLVDISPINFOW* info);
    // the Columns layout (columnrow.cpp): a row drawn whole, its + box, what a screen reader says for it, its date
    void DrawColumnsRow(HDC dc, int index, const PeMessage& row);
    // the whole width of row `index`, and where its + box is in such a row
    RECT ColumnsRowRect(int index) const;
    static RECT ColumnsThreadBox(const RECT& row);
    std::wstring ColumnsRowText(const PeMessage& row) const;
    // a paint of the list starts: the time and the time zone its dates are written for, once a paint
    void ColumnsPaintStarts();
    // the sender's picture of a row in `box`: its logo, or its initials on a quiet square
    void DrawRowPicture(HDC dc, const RECT& box, const PeMessage& row, bool selected);
    // a picture the core drew: the rows showing it drawn again
    void PictureReady(uint64_t request);
    // who a row is for: the sender, or "To:" and the recipients in Sent Items and Drafts
    std::wstring RowPerson(const PeMessage& row) const;
    // the colour of a row's text: selected (with the keyboard or not), grey for an ignored conversation
    look::Role RowTextColor(int index, const PeMessage* row) const;
    // the row height of the Columns list: three lines and their padding
    int ColumnsRowHeight() const;
    // the rows of the list as tall as the layout has them (the small image list makes them so), the header's icons kept
    void SetRowImages();
    // the list sorted as sort_ and ascending_ say, its heading's arrow and the "Sorted by" button following
    void ApplySort();
    // the classic header's sort arrow on the sorted column's heading (none for Size, which has no column)
    void UpdateSortArrow();
    // "Sorted by Date"
    std::wstring SortedByText() const;
    void DrawSortButton(const DRAWITEMSTRUCT& item) const;
    void ShowSortMenu();
    // the "Sorted by" button's words and width after the order changed, and that width
    void UpdateSortButton();
    int SortButtonWidth() const;
    bool OnListNotify(NMHDR* header, LRESULT& result);

    PeCore* core_ = nullptr;
    HWND parent_ = nullptr;
    HWND tree_ = nullptr;
    HWND list_ = nullptr;
    // the reading pane under the list, with the message shown and its folder (its row's: in a search of every folder
    // not the selected one)
    Reader reader_;
    HFONT bold_ = nullptr;
    // the list's font, for the rows not in bold
    HFONT normal_ = nullptr;
    // the list's font in italics: a line that says a message's state ("Encrypted message"), not its sender's words
    HFONT italic_ = nullptr;
    // where the list goes, with the search bar over it while searching
    RECT listArea_ = {};
    HWND searchBar_ = nullptr;
    HWND searchClear_ = nullptr;
    // Create Rule on the search bar, left of Clear search
    HWND searchRule_ = nullptr;
    std::wstring searchSummary_;
    // the one folder the words typed name (in:sent), empty for every folder
    std::wstring findPlace_;
    void LayoutList();
    void FitSubjectColumn();
    // the tooltips of the icon columns' headers (what the paper clip, the flag and the lock stand for), over where
    // those headers are now
    void AddHeaderTips();
    void PlaceHeaderTips();
    HWND headerTip_ = nullptr;
    // the icons the list draws on its rows, and their size
    HIMAGELIST listIcons_ = nullptr;
    int iconSize_ = 16;
    // the rows of the tree as the core gave them, and their items, by the same index
    std::vector<TreeRow> treeRows_;
    std::vector<HTREEITEM> treeItems_;
    // the keys of the rows the user opened or closed the other way than they start (All Inboxes, All Sent, All
    // Drafts, the accounts)
    std::unordered_set<std::string> flippedRows_;
    HMENU lastMenu_ = nullptr;
    std::unordered_map<int64_t, std::wstring> accountNames_;
    std::unordered_map<int64_t, std::wstring> accountEmails_;
    std::unordered_map<int64_t, SignInChoice> accountSignIns_;
    // the account of each folder, and the first account
    std::unordered_map<int64_t, int64_t> folderAccounts_;
    // the name of each folder in the tree, and whether it is the Inbox or a special folder
    std::unordered_map<int64_t, std::pair<std::wstring, bool>> folderNames_;
    // the folders that hold no messages (only other folders)
    std::unordered_set<int64_t> unselectable_;
    // the list shown: a folder's, or All Inboxes', All Sent's, All Drafts' or Flagged's (two or more accounts but
    // Flagged); none for a heading
    PeTreeList shownList_ = PE_TREE_LIST_NONE;
    // a folder changed and TIMER_COUNTS will update the tree's counts
    bool countsPending_ = false;
    // a drag over the tree: the item under it and since when (one held over opens), where it would go
    struct DragOver {
        HTREEITEM over = nullptr;
        ULONGLONG overSince = 0;
        bool opened = false;
        int64_t target = 0;
        // since when it is held at the tree's top or bottom edge, and when it scrolled last
        ULONGLONG edgeSince = 0;
        ULONGLONG scrolled = 0;
    };
    DragOver dragOver_;
    // the folder the messages of the list's own drag come from (a drop there does nothing), 0 when none is dragged
    int64_t dragFrom_ = 0;
    // the tree and the list take drops through these
    struct TreeSite : DropSite {
        Mailbox* mailbox = nullptr;
        DWORD Over(DropFrom from, POINT screen, DWORD keys, DWORD allowed) override;
        void Leave() override;
        DWORD Dropped(IDataObject* data, DropFrom from, POINT screen, DWORD keys, DWORD allowed) override;
    };
    struct ListSite : DropSite {
        Mailbox* mailbox = nullptr;
        DWORD Over(DropFrom from, POINT screen, DWORD keys, DWORD allowed) override;
        void Leave() override {}
        DWORD Dropped(IDataObject* data, DropFrom from, POINT screen, DWORD keys, DWORD allowed) override;
    };
    TreeSite treeSite_;
    ListSite listSite_;
    IDropTarget* treeTarget_ = nullptr;
    IDropTarget* listTarget_ = nullptr;
    // .eml files into `folder` as Import does; the reasons of those that were not
    void ImportFiles(int64_t folder, const std::vector<std::wstring>& files, HWND owner);

    // a folder made with New Folder in the Move and Copy window: highlighted there once it exists (FolderCreated)
    bool newInPick_ = false;
    // the selected messages, as the core knows them: kept when the list changes under them, so an action reaches the
    // messages that were selected; and what they are in numbers
    core::Selection selection_{pe_selection_new()};
    PeSelectionSummary summary_ = {};
    // the page the reading pane shows over several messages, empty when it shows another
    std::wstring summaryPage_;
    std::wstring said_;
    // the list changed its selection and TIMER_SELECTION has not taken it yet; taken at once before anything acts on it
    bool selectionPending_ = false;
    void FlushSelection();
    // Undo brought messages back, or the store took back a refused action's: they are selected once the list has them
    // again (a load's PE_RESELECTION_RESTORED)
    bool undoPending_ = false;
    // how many times the user changed the selection: a list load started before is read again
    uint64_t selectionChanges_ = 0;
    // the commands waiting for the list (DeferCommand): their ids and codes
    std::vector<std::pair<WORD, WORD>> deferred_;
    // a drag of the selected messages out of the list (the row `index` picked up): onto a folder, or out of the app
    void BeginDrag(int index);
    // the folder under `screen` a drag of `from` can go to, 0 for none; the item under it in `over`
    int64_t DropFolder(DropFrom from, POINT screen, HTREEITEM& over) const;
    // the tree changed under the drag image (highlighted, scrolled, opened) without the image smearing over it
    void ChangeTreeUnderDrag(const std::function<void()>& change);
    // the Drafts folders, whose messages open in a compose window
    std::unordered_set<int64_t> draftFolders_;
    // the Inboxes and the Junk folders of the accounts
    std::unordered_set<int64_t> inboxFolders_;
    std::unordered_set<int64_t> junkFolders_;
    // the selected draft opens once its source is fetched
    bool openWhenReady_ = false;
    // the saved draft being read to open in a compose window (pe_draft_open_start), its message and account
    PendingRead draftRead_;
    std::pair<int64_t, uint64_t> draftMessage_{};
    int64_t draftAccount_ = 0;
    // the summary of a whole list's selection being counted (pe_selection_summary_start), and what waits for it
    uint64_t summaryRequest_ = 0;
    std::vector<std::function<void()>> whenSummed_;
    // the actions started and not done yet, by request: the row to select once done when the messages left the list
    // (-1: they stay, the list read again with the selection kept)
    std::unordered_map<uint64_t, int> actions_;
    // the bar over the list while the account of the folder shown is not signed in or can not connect: the account,
    // its mark and words, and its button
    HWND accountBar_ = nullptr;
    HWND accountButton_ = nullptr;
    int64_t barAccount_ = 0;
    PeAccountMark barMark_ = PE_ACCOUNT_MARK_NONE;
    std::wstring barText_;
    // the account's last error under the words, in gray: empty for none
    std::wstring barDetail_;
    // the bar over the list while the first download of its folders runs (pe_list_download): its words, its progress
    // bar, and what the core said of it last (also the words in the middle of the list while it is still empty)
    HWND downloadBar_ = nullptr;
    struct Download {
        bool shown = false;
        std::wstring text, title, note;
        uint64_t done = 0, total = 0;
        bool running = false;
        bool operator==(const Download&) const = default;
    } download_;
    // the bar over the list when the server did not do an action: its words and its close button
    HWND undoneBar_ = nullptr;
    HWND undoneClose_ = nullptr;
    std::wstring undoneText_;
    int64_t firstAccount_ = 0;
    // what the Find box searches for, empty when the list is the folder's
    std::wstring find_;
    // the search field: a white sunken window with the magnifier, the box and the clear button in it
    HWND findField_ = nullptr;
    HWND findIcon_ = nullptr;
    HWND findEdit_ = nullptr;
    HWND findClear_ = nullptr;
    bool folderColumn_ = false;
    // Deleted Items and Junk E-mail of every account: Empty Folder applies to them
    std::unordered_set<int64_t> emptiableFolders_;
    // Sent Items and Drafts: the person column is To, with the recipients
    bool recipientsColumn_ = false;
    int64_t folder_ = 0;
    uint64_t total_ = 0;
    uint64_t unread_ = 0;
    // the rows of the list: the messages, or with conversations grouped the conversations and the open ones' replies
    uint64_t rowCount_ = 0;
    // what the list shows, kept by the core: the folder, the words of the Find box, the order, a row a conversation or
    // a message, ignored conversations hidden, and the conversations opened
    core::ListView view_{pe_list_view_new()};
    // View > Hide Ignored Conversations, as the view has it
    bool hideIgnored_ = false;
    // View > Hide Read Messages, as the view has it
    bool unreadOnly_ = false;
    // the order of the list, as the view has it: the column sorted by, and which way
    PeSortField sort_ = PE_SORT_FIELD_DATE;
    bool ascending_ = false;
    // the Columns layout: rows of three lines, a dummy image list making them that tall, the "Sorted by" button
    bool columns_ = false;
    HIMAGELIST rowSpacer_ = nullptr;
    // the rows of the Classic layout (View > Layout), 24 pixels at 96 DPI as File Explorer's compact lists: a dummy
    // image list too
    HIMAGELIST classicRows_ = nullptr;
    HWND sortButton_ = nullptr;
    // the widths of the columns but Subject while Columns has them out of the way, to give back in Classic
    std::vector<int> classicWidths_;
    // the senders' pictures beside the Columns rows, and whether they are shown
    ListPictures pictures_;
    bool listPictures_ = true;
    // a memory DC the rows' pictures are drawn through, kept for the run
    HDC pictureDc_ = nullptr;
    // the time and the time zone (seconds east of UTC) of the paint under way, for the rows' dates
    int64_t paintNow_ = 0;
    int64_t paintOffset_ = 0;
    // the pages of the list, the most recently used last
    std::vector<Page> pages_;
    // true while the list is reloaded: its selection changes are the reload's, not the user's
    bool reloading_ = false;
    // a folder clicked whose list waits for the paint and its load (DeferList), or a list loaded again with its order
    // or what it shows changed; the list before is shown dimmed and takes no input, and its rows are only those already
    // read
    bool listPending_ = false;
    // the list waited for is another list (a folder chosen): nothing selected in the one before stays selected
    bool newList_ = false;
    // it waited long enough to say "Loading..."
    bool listLoadingShown_ = false;
    // the message selected in the list of the folder chosen once read (folder, uid)
    std::pair<int64_t, uint64_t> startMessage_{};
    // the loads of the list off the window thread: the load waited for (0 for none) and its plan, the pages asked for
    // by their offset
    uint64_t loadRequest_ = 0;
    LoadPlan loadPlan_;
    std::unordered_map<uint64_t, uint64_t> pageRequests_;
    // the tree painted the row chosen highlighted while its list waited
    bool highlightPainted_ = false;
    // what TestListOrder tells, less 10; the UI test holds a list waiting (TestHoldList)
    // the message shown was in sight when the list was asked for again (StartLoad): ShowList scrolls to keep it so,
    // and else leaves the list where the user scrolled it
    bool keptInSight_ = false;
    int testListOrder_ = 0;
    bool holdList_ = false;
    // TIMER_RELOAD is running
    bool reloadPending_ = false;
    // ChooseRow is opening the rows above the one chosen: not the user's opening, so it is not kept
    bool revealing_ = false;
    // how many times the tree was built: a drag of an account ends when its rows are built again under it
    uint64_t treeBuilds_ = 0;
    // SelectStart has run: later showings of the window keep what is selected
    bool started_ = false;
    // the text of the list cells, kept until the list asks for the next one
    std::wstring cell_;
};

constexpr UINT WM_CORE_EVENT = WM_APP + 1;
// to the main window from a compose window: it is gone (WM_COMPOSE_CLOSED), or it stays open after all, its save on
// closing having failed (WM_COMPOSE_KEPT)
constexpr UINT WM_COMPOSE_CLOSED = WM_APP + 2;
constexpr UINT WM_COMPOSE_KEPT = WM_APP + 3;
// a save or forward of several messages done on another thread: lParam a FilesDoneInfo the window takes over
constexpr UINT WM_FILES_DONE = WM_APP + 4;
// files dropped onto a folder, imported once the drop is over: wParam the folder, lParam a std::vector<std::wstring>
// of their paths the window takes over
constexpr UINT WM_IMPORT_DROPPED = WM_APP + 5;

// the commands of the menus, toolbar and tray (IDM_*) come from core/commands.toml, shared with the Mac and Linux
// windows; the ids of the controls are this app's own
enum ControlId : WORD {
    IDC_TREE = 200,
    IDC_LIST,
    IDC_ATTACHMENTS,
    IDC_PICTURES,
    IDC_FIND,
    // the search field the Find box is in, with its magnifier and clear button
    IDC_FIND_FIELD,
    IDC_FIND_ICON,
    IDC_FIND_CLEAR,
    // over the list while searching: what was found, and a link that ends the search
    IDC_SEARCH_BAR,
    IDC_SEARCH_CLEAR,
    // the button of the bar over a message of a mailing list: leaving the list
    IDC_UNSUBSCRIBE,
    // no longer used (a calendar event is a card in the message now), kept so the ids after them stay as they were
    IDC_INVITATION,
    IDC_OPEN_CALENDAR,
    // at the left of the message header: the brand's BIMI logo
    IDC_LOGO,
    // under the header of a message that could not be downloaded: a click tries again
    IDC_RETRY,
    // no control: the reading pane's "Show the message that bounced" clicked, sent to its window once the WebView2's
    // event is over
    IDC_BOUNCED_MESSAGE,
    // no control: a preview of an attachment after the message's text clicked, likewise
    IDC_OPEN_PREVIEW,
    // in the status bar: takes back the message that waits to be sent (Undo Send)
    IDC_UNDO_SEND = 225,
    // the toolbar of a message window, and its Previous and Next buttons
    IDC_MESSAGE_TOOLBAR = 230,
    IDC_PREVIOUS,
    IDC_NEXT,
    // the » after the main toolbar's buttons when some do not fit: a menu of those
    IDC_TOOLBAR_MORE,
    // the drop-down arrow at the right end of the blocked pictures' bar: Always from this sender or domain
    IDC_PICTURES_MENU,
    // no longer used (the folder bar, the Folders caption and its button of the Outlook Express look); kept so the ids
    // after them keep the numbers the UI test finds them by
    IDC_FOLDER_BAR,
    IDC_FOLDER_CAPTION,
    IDC_FOLDER_CAPTION_BUTTON,
    // over the list in the Columns layout, in place of the column headings: "Sorted by Date", a menu of the orders
    IDC_SORT_BUTTON,
    // on the search bar, left of Clear search: a new rule that matches the words searched for
    IDC_SEARCH_RULE,
    // under the header of a signed or encrypted message: its security bar, and the bar's Details button (also sent,
    // with no control, when a part's label is clicked)
    IDC_SECURITY_BAR,
    IDC_SECURITY_DETAILS,
    // under the header of a message with files: the attachment strip, a file of the message an item
    IDC_ATTACHMENT_STRIP,
    // the frame around it, the strip its child
    IDC_ATTACHMENT_FRAME,
    // over the list when the server did not do an action on messages: why, and its close button
    IDC_UNDONE_BAR,
    IDC_UNDONE_CLOSE,
    // the Reactions line under the message header: who reacted with which emoji, a menu on each
    IDC_REACTIONS,
    // over the list while the account of the folder shown is not signed in or can not connect: what is wrong, and the
    // button that does what helps (Sign In Again, Enter Password, Try Again...)
    IDC_ACCOUNT_BAR = 247,
    IDC_ACCOUNT_BAR_BUTTON,
    // over the list while the first download of its folders runs: how far it is, with its progress drawn in it
    IDC_DOWNLOAD_BAR,
};

// the items of the Flag submenu: IDM_FLAG_COLOR + 1 (red) to + 7 (gray), and Clear Flag
constexpr WORD IDM_FLAG_COLOR = 900;
constexpr WORD IDM_FLAG_CLEAR = 908;
// the account row's menu in the folder tree: Send and Receive of that account, its Mark All Read, its Properties, its
// place in the accounts' order
constexpr WORD IDM_ACCOUNT_SYNC = 910;
constexpr WORD IDM_ACCOUNT_MARK_ALL_READ = 911;
constexpr WORD IDM_ACCOUNT_PROPERTIES = 912;
// Move Up and Move Down of the account row's menu, and of the menu of its Inbox under All Inboxes
constexpr WORD IDM_ACCOUNT_MOVE_UP = 913;
constexpr WORD IDM_ACCOUNT_MOVE_DOWN = 914;
// Help > Check for Updates, Windows' own (the Mac has Sparkle's, Linux its package managers): not in a copy from the
// Microsoft Store
constexpr WORD IDM_CHECK_FOR_UPDATES = 920;

// what the message list tells the main window with WM_COMMAND of IDC_LIST: its selection was taken (the buttons and
// counts follow it), or an action on messages was done (Mailbox::Said for the status bar)
constexpr WORD kSelectionTaken = 1;
constexpr WORD kSaid = 2;

// the controls of the AI agents' windows (agents.cpp), which the UI test finds by them
enum AgentControlId : WORD {
    // what a program may do: the first of the four levels (the others follow it), the accounts, its file
    IDC_AGENT_LEVEL = 600,
    IDC_AGENT_ACCOUNTS = 610,
    IDC_AGENT_PATH,
    // a message to send: the recipients, the text, the warning, and the three answers
    IDC_AGENT_RECIPIENTS,
    IDC_AGENT_BODY,
    IDC_AGENT_WARNING,
    IDC_AGENT_SEND,
    IDC_AGENT_COMPOSE,
    IDC_AGENT_DONT_SEND,
    // mailing lists to leave: the lists and the two answers
    IDC_AGENT_LISTS,
    IDC_AGENT_UNSUBSCRIBE,
    IDC_AGENT_DONT_UNSUBSCRIBE,
    // a message to send that answers a calendar invitation: the line over the text that says so
    IDC_AGENT_INVITATION,
    // Tools > AI Agents
    IDC_AGENTS_ENABLED = 630,
    IDC_AGENTS_HOSTS,
    IDC_AGENTS_CHANGE,
    IDC_AGENTS_REMOVE,
    IDC_AGENTS_LOG,
    IDC_AGENTS_UNDO,
    IDC_AGENTS_CLEAR,
    IDC_AGENTS_SETUP,
    // under the log: what the selected row of reads covers, and its words
    IDC_AGENTS_READS,
    IDC_AGENTS_READS_LABEL,
    // beside the programs: take back what the selected one did in a span
    IDC_AGENTS_UNDO_SINCE,
    // its window: the span, the question's heading and words, Take Back
    IDC_AGENT_UNDO_SPAN,
    IDC_AGENT_UNDO_TITLE,
    IDC_AGENT_UNDO_DETAIL,
    IDC_AGENT_TAKE_BACK,
};

// the controls of Tools > Options (options.cpp), which the UI test finds by them
enum OptionsControlId : WORD {
    IDC_OPTIONS_LANGUAGE = 660,
    IDC_OPTIONS_NOTIFY,
    IDC_OPTIONS_NOTE,
    IDC_OPTIONS_THREADS,
    // under the notifications: whether they name a message's sign-in code
    IDC_OPTIONS_CODES,
    // pictures in every message, its warning, the Trusted Senders window; Open .eml Files with Inbox Classic
    IDC_OPTIONS_PICTURES,
    IDC_OPTIONS_PICTURES_NOTE,
    IDC_OPTIONS_TRUSTED,
    IDC_OPTIONS_EML,
    // the Trusted Senders window: its list, Remove, and what it says with none
    IDC_TRUSTED_LIST,
    IDC_TRUSTED_REMOVE,
    IDC_TRUSTED_EMPTY,
    // Downloading: what is downloaded ahead, the limit of downloaded messages of each account, and what that means
    IDC_OPTIONS_DOWNLOAD_AHEAD,
    IDC_OPTIONS_DOWNLOAD_LIMIT,
    IDC_OPTIONS_DOWNLOAD_NOTE,
    // the main window's layout (View > Layout)
    IDC_OPTIONS_LAYOUT,
    // the senders' pictures in the message list, and what they are
    IDC_OPTIONS_LIST_PICTURES,
    IDC_OPTIONS_LIST_PICTURES_NOTE,
    // how long a message sent waits to be taken back (Undo Send), and what that is for
    IDC_OPTIONS_SEND_DELAY,
    IDC_OPTIONS_SEND_DELAY_NOTE,
    // the tabs of the pages, Apply, and Make Default Mail App (General > Default Apps)
    IDC_OPTIONS_TABS,
    IDC_OPTIONS_APPLY,
    IDC_OPTIONS_DEFAULT_APP,
    // Reading > Encryption: Search in encrypted messages, Look up keys on keys.openpgp.org, and their notes
    IDC_OPTIONS_SEARCH_ENCRYPTED,
    IDC_OPTIONS_SEARCH_ENCRYPTED_NOTE,
    IDC_OPTIONS_KEYSERVER,
    IDC_OPTIONS_KEYSERVER_NOTE,
    // Reading > Messages: pictures and PDF files after a message's text, its note, and PDF files under it
    IDC_OPTIONS_PREVIEWS,
    IDC_OPTIONS_PREVIEWS_NOTE,
    IDC_OPTIONS_PDF_PREVIEWS,
    // Reading > Message list: the order of a conversation's messages (new ids go last: the UI test finds the others by
    // their numbers)
    IDC_OPTIONS_CONVERSATION_ORDER,
    // General > Appearance: messages on a dark background in dark mode (once on Reading)
    IDC_OPTIONS_DARK_MESSAGES,
    // General > Appearance: the system's, light or dark
    IDC_OPTIONS_APPEARANCE,
    // General > Updates: check for a new version by itself (updates.cpp)
    IDC_OPTIONS_CHECK_UPDATES,
};

// the controls of the Address Book's windows (addressbook.cpp), which the UI test finds by them
enum BookControlId : WORD {
    // the Address Book: the groups, the people, the find box, the toolbar and its buttons
    IDC_BOOK_TREE = 700,
    IDC_BOOK_LIST,
    IDC_BOOK_FIND,
    IDC_BOOK_TOOLBAR,
    IDC_BOOK_NEW_CONTACT = 710,
    IDC_BOOK_NEW_GROUP,
    IDC_BOOK_PROPERTIES,
    IDC_BOOK_DELETE,
    IDC_BOOK_WRITE_TO,
    // Contact Properties
    IDC_CONTACT_FIRST = 720,
    IDC_CONTACT_LAST,
    IDC_CONTACT_DISPLAY,
    IDC_CONTACT_NICKNAME,
    IDC_CONTACT_COMPANY,
    IDC_CONTACT_ADDRESS,
    IDC_CONTACT_ADD,
    IDC_CONTACT_ADDRESSES,
    IDC_CONTACT_DEFAULT,
    IDC_CONTACT_REMOVE,
    IDC_CONTACT_PHONE_KIND,
    IDC_CONTACT_PHONE,
    IDC_CONTACT_PHONE_ADD,
    IDC_CONTACT_PHONES,
    IDC_CONTACT_PHONE_REMOVE,
    IDC_CONTACT_NOTES,
    // the card's picture at the top left, and Choose... and Remove under it
    IDC_CONTACT_PICTURE,
    IDC_CONTACT_PICTURE_CHOOSE,
    IDC_CONTACT_PICTURE_REMOVE,
    // Group Properties
    IDC_GROUP_NAME = 750,
    IDC_GROUP_MEMBERS,
    IDC_GROUP_SELECT,
    IDC_GROUP_REMOVE,
    IDC_GROUP_ADDRESS,
    IDC_GROUP_ADD,
    IDC_GROUP_COUNT,
    // Select Recipients and Select Group Members: the find box, the book, To ->, Cc -> and Bcc -> (or Add ->) and the
    // lists they fill
    IDC_PICK_FIND = 770,
    IDC_PICK_LIST,
    IDC_PICK_TO,
    IDC_PICK_CC,
    IDC_PICK_BCC,
    IDC_PICK_TO_LIST = 780,
    IDC_PICK_CC_LIST,
    IDC_PICK_BCC_LIST,
    // Contact Properties: what the last lookup of a key row's Find Key says under the rows (a free number after the
    // card's picture)
    IDC_CONTACT_KEY_SAID = 746,
    // Contact Properties: the key of each of the card's addresses, a row each (ten at most), its controls at
    // IDC_CONTACT_KEY_ROW + 10 * row + the part (addressbook.cpp KeyPart): 0 the address, 1 its key's words, 2 Verify,
    // 3 Find Key, 4 the words of a newer key waiting for the user's decision, 5 Use the New Key, 6 Keep the Current One
    IDC_CONTACT_KEY_ROW = 4100,
};

// the controls of the help window (help.cpp), which the UI test finds by them
enum HelpControlId : WORD {
    // the toolbar and its buttons: Hide or Show (the left pane), Back, Forward, Home and Print
    IDC_HELP_TOOLBAR = 800,
    IDC_HELP_PANE = 810,
    IDC_HELP_BACK,
    IDC_HELP_FORWARD,
    IDC_HELP_HOME,
    IDC_HELP_PRINT,
    // the Contents and Search tabs, the contents' tree, and the search's box, button, topics found and "none found"
    IDC_HELP_TABS = 820,
    IDC_HELP_TREE,
    IDC_HELP_QUERY,
    IDC_HELP_SEARCH,
    IDC_HELP_RESULTS,
    IDC_HELP_NONE,
};

// the controls of the Message Rules window and of the rule editor (rules.cpp), which the UI test finds by them
enum RulesControlId : WORD {
    IDC_RULES_LIST = 840,
    IDC_RULES_NEW,
    IDC_RULES_EDIT,
    IDC_RULES_DELETE,
    IDC_RULES_UP,
    IDC_RULES_DOWN,
    IDC_RULES_CLOSE,
    IDC_RULE_NAME = 850,
    IDC_RULE_ACCOUNT,
    IDC_RULE_QUERY,
    IDC_RULE_HINT,
    IDC_RULE_COUNT,
    IDC_RULE_SHOW,
    IDC_RULE_MOVE,
    IDC_RULE_MOVE_TO,
    IDC_RULE_MARK_READ,
    IDC_RULE_FLAG,
    IDC_RULE_ARCHIVE,
    IDC_RULE_JUNK,
    IDC_RULE_DELETE,
    IDC_RULE_QUIET,
    IDC_RULE_APPLY_NOW,
};

// the controls of signing and encrypting in the compose window (compose.cpp) and of Recipients' Keys
// (recipientkeys.cpp), which the UI test finds by them
enum ComposeKeysControlId : WORD {
    // the line under the fields, its Details button (its child), the Keys row's label (a button) and its recipients
    IDC_COMPOSE_SECURITY = 350,
    IDC_COMPOSE_SECURITY_DETAILS,
    IDC_COMPOSE_KEYS_LABEL,
    IDC_COMPOSE_KEYS,
    // the line over them that says an AI agent wrote the draft
    IDC_COMPOSE_AGENT_NOTE,
    // the note under From while the account it goes from is not signed in or can not connect (355)
    IDC_COMPOSE_ACCOUNT_NOTE,
    // Recipients' Keys: what it says at its top, the list, the selected recipient's buttons, the key that waits for a
    // decision and its two answers, why Send Without Encryption is off, and the buttons at the bottom (Send is IDOK)
    IDC_RKEYS_INTRO = 360,
    IDC_RKEYS_LIST,
    IDC_RKEYS_FIND,
    IDC_RKEYS_REMOVE,
    IDC_RKEYS_PENDING,
    IDC_RKEYS_USE_NEW,
    IDC_RKEYS_KEEP,
    IDC_RKEYS_UNENCRYPTED_NOTE,
    IDC_RKEYS_SEND_UNENCRYPTED,
};

// the controls of the key windows (keys.cpp), which the UI test finds by them
enum KeysControlId : WORD {
    // Encryption Keys: the list and its buttons
    IDC_KEYS_LIST = 870,
    IDC_KEYS_NEW,
    IDC_KEYS_IMPORT,
    IDC_KEYS_EXPORT,
    IDC_KEYS_BACKUP,
    IDC_KEYS_VERIFY,
    IDC_KEYS_PROPERTIES,
    IDC_KEYS_REMOVE,
    IDC_KEYS_CLOSE,
    // Publish (an own key on keys.openpgp.org)
    IDC_KEYS_PUBLISH,
    // New Key: the account, and the note under it (no account, or passwords in memory only)
    IDC_KEY_ACCOUNT = 880,
    IDC_KEY_NOTE,
    // Back Up Key and Import Key: the passphrase, typed again, and why the one typed was not taken
    IDC_KEY_PASSPHRASE,
    IDC_KEY_PASSPHRASE_AGAIN,
    IDC_KEY_PROBLEM,
    // Key Properties: the values, and Verify
    IDC_KEY_NAMES,
    IDC_KEY_FINGERPRINT,
    IDC_KEY_STATUS,
    IDC_KEY_CREATED,
    IDC_KEY_EXPIRES,
    IDC_KEY_ALGORITHM,
    IDC_KEY_SOURCE,
    IDC_KEY_ADDRESSES,
    IDC_KEY_VERIFY,
    // Verify Key: the answers (or Mark as Not Verified)
    IDC_VERIFY_MATCH,
    IDC_VERIFY_DIFFER,
    IDC_VERIFY_UNMARK,
    // Account Properties > Security: the key, New Key, and Autocrypt
    IDC_ACCOUNT_KEY,
    IDC_ACCOUNT_KEY_NEW,
    IDC_ACCOUNT_AUTOCRYPT,
    // Encryption Keys: Import from Clipboard (a free number, as 900 and on are the menus')
    IDC_KEYS_PASTE = 920,
    // Account Properties of an account that signs in through the browser: Sign In Again, and what its state is
    IDC_ACCOUNT_SIGN_IN_AGAIN,
    IDC_ACCOUNT_SIGN_IN_STATE,
    // Account Properties: the account's last sign-in or connection error, with when
    IDC_ACCOUNT_LAST_ERROR,
};

// the controls of Export and Import Settings and Accounts (setup.cpp), which the UI test finds by them
enum SetupControlId : WORD {
    // a part's check box: IDC_SETUP_PART + its place in the core's order (accounts, sign-in apps, settings, window
    // preferences, contacts, keys, rules, trusted senders)
    IDC_SETUP_PART = 940,
    // Export: the passphrase check box, its note, the fields and why what is typed is not taken
    IDC_SETUP_USE_PASSPHRASE = 950,
    IDC_SETUP_PASSPHRASE_NOTE,
    IDC_SETUP_PASSPHRASE,
    IDC_SETUP_PASSPHRASE_AGAIN,
    IDC_SETUP_PROBLEM,
    // Import: when and by which version the file was saved
    IDC_SETUP_FROM,
    // Add Mail Account: the link to the import
    IDC_SETUP_FIRST_RUN,
    // the bar over a message of a mailing list (its button is IDC_UNSUBSCRIBE); last here, so no id above moves
    IDC_LIST_BAR,
    // the words of the pictures bar and of the download that failed (their buttons are IDC_PICTURES and IDC_RETRY)
    IDC_PICTURES_BAR,
    IDC_RETRY_BAR,
    // Import: an account's check box, IDC_SETUP_ACCOUNT + its place in the file's list
    IDC_SETUP_ACCOUNT = 1000,
};

// the controls of settings sync (options.cpp's Sync tab, sync.cpp's windows), which the UI test finds by them
enum SyncControlId : WORD {
    // the Sync tab: what sync is for, where it syncs through and how it went (the values beside their labels), its
    // buttons, and the What to sync check boxes, IDC_OPTIONS_SYNC_SWITCH + their place in core/settings.toml
    IDC_OPTIONS_SYNC_NOTE = 960,
    IDC_OPTIONS_SYNC_PLACE,
    IDC_OPTIONS_SYNC_STATUS,
    IDC_OPTIONS_SYNC_SET_UP,
    IDC_OPTIONS_SYNC_NOW,
    IDC_OPTIONS_SYNC_COMPUTERS,
    IDC_OPTIONS_SYNC_HISTORY,
    IDC_OPTIONS_SYNC_TURN_OFF,
    IDC_OPTIONS_SYNC_WHAT_NOTE,
    IDC_OPTIONS_SYNC_SWITCH = 970,
    // Set Up Sync, its first step: the kind of place, the folder and Choose, the bucket's fields
    IDC_SYNC_KIND_FOLDER = 1200,
    IDC_SYNC_KIND_BUCKET,
    IDC_SYNC_FOLDER,
    IDC_SYNC_CHOOSE,
    IDC_SYNC_ENDPOINT,
    IDC_SYNC_REGION,
    IDC_SYNC_BUCKET,
    IDC_SYNC_PREFIX,
    IDC_SYNC_ACCESS_KEY,
    IDC_SYNC_SECRET_KEY,
    // its second step: what it says (Start Sync or Join Sync), the passphrase (twice to start), what the core says of
    // it, the name of this computer and the note of joining
    IDC_SYNC_NOTE,
    IDC_SYNC_PASSPHRASE,
    IDC_SYNC_PASSPHRASE_AGAIN,
    IDC_SYNC_FEEDBACK,
    IDC_SYNC_NAME,
    IDC_SYNC_MERGE_NOTE,
    // both: why the place or the passphrase was not taken, in red; Back (the default button, IDOK, is Next and then
    // Turn On Sync)
    IDC_SYNC_PROBLEM,
    IDC_SYNC_BACK,
    // Computers and History: the list, Remove or Restore, what is said with none; History's restore points, Open, and
    // what is said with none
    IDC_SYNC_LIST,
    IDC_SYNC_ACT,
    IDC_SYNC_EMPTY,
    IDC_SYNC_POINTS,
    IDC_SYNC_OPEN_POINT,
    IDC_SYNC_POINTS_EMPTY,
    // Add Mail Account before the first account: Join Its Sync (Import from a File is IDC_SETUP_FIRST_RUN)
    IDC_SYNC_FIRST_RUN,
    // Set Up Sync's What to sync check boxes, IDC_SYNC_WHAT + their place in core/settings.toml
    IDC_SYNC_WHAT = 1240,
};

constexpr UINT_PTR TIMER_MARK_READ = 1;
// a moment after typing in the Find box, the list follows it
constexpr UINT_PTR TIMER_FIND = 3;
// a list of several folders follows their changes once a sync of many of them is done, not after each
constexpr UINT_PTR TIMER_RELOAD = 4;
// while a message is dragged: the keys (Esc, Ctrl), scrolling the tree at its edges, opening a folder held over
// a moment after a message is asked for, the pane says it is being downloaded (one that is cached shows first)
constexpr UINT_PTR TIMER_DOWNLOADING = 6;
// the selection of the message list taken once the list has done changing it: a click or a key in a list of several
// selected rows takes every row away first, which is no change the reading pane should follow
constexpr UINT_PTR TIMER_SELECTION = 7;
// a moment after a find in a message started, how many places it found is told as it is then
constexpr UINT_PTR TIMER_FIND_SETTLED = 8;
// a moment after a folder changed, the tree's counts follow (once for the changes of a whole sync)
constexpr UINT_PTR TIMER_COUNTS = 10;
// a folder clicked in the tree: its list read once the highlight is painted (WM_TIMER comes after WM_PAINT)
constexpr UINT_PTR TIMER_LOAD_LIST = 11;
// a folder clicked whose list is still not read after a while: "Loading..." over the dimmed list
constexpr UINT_PTR TIMER_LIST_LOADING = 12;
// the main window's: counts down the message that waits to be sent, in the status bar (Undo Send); apart from the
// list's timers above, which the main window hands to the list
constexpr UINT_PTR TIMER_SEND_WAITING = 20;
