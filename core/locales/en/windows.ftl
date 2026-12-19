# The words of the Windows app's own windows (app/src), ids starting with win-. Placeables in { $braces } are filled in
# by the app; an & marks a menu or button letter (&& is an ampersand).

## The main window

win-still-running-detail = Inbox Classic keeps checking for new mail in the background. Click the icon to open it. To exit, right-click the icon and use its menu.
win-default-app-not-installed = This copy of Inbox Classic was not installed, so Windows does not list it as a mail app. Install it to choose it.
win-default-app-settings = Windows will open its Default apps settings. Choose Inbox Classic to open MAILTO links.
win-no-unread = No unread messages
win-unread-messages = { $count ->
    [one] 1 unread message
   *[other] { $count } unread messages
}
win-print-failed = The message could not be printed.
win-print-title-of = Print - { $subject }
win-no-bodies = Message bodies can not be shown.
win-webview-failed = Creating the WebView2 failed.
win-webview-missing = The WebView2 runtime is not available.
win-list-loading = Loading...

## Buttons and words used in many windows

win-delete-button = &Delete
win-find-label = &Find:
win-save-as-button = Sav&e As...
win-too-many-files = Too many files at once: choose fewer.

## The compose window

win-editor-failed = Messages can not be written.
win-ctrl-click-to-open = ({ $ctrl }+click to open)
win-format-bold = Bold ({ $ctrl }+B)
win-format-italic = Italic ({ $ctrl }+I)
win-format-underline = Underline ({ $ctrl }+U)
win-format-link = Hyperlink ({ $ctrl }+K)
win-show-cc = &Cc
win-show-bcc = &Bcc
win-signature-title = Signature: { $account }

## The folders, the message list and the reading pane

win-search-found-all = { $count ->
    [0] No results for “{ $words }” in all folders
    [one] { $count } result for “{ $words }” in all folders
   *[other] { $count } results for “{ $words }” in all folders
}
win-search-found-in = { $count ->
    [0] No results for “{ $words }” in { $folder }
    [one] { $count } result for “{ $words }” in { $folder }
   *[other] { $count } results for “{ $words }” in { $folder }
}
win-search-indexing = { $count ->
    [one] still indexing the text of { $count } message
   *[other] still indexing the text of { $count } messages
}
win-no-match-indexing = { $count ->
    [one] The text of { $count } message is still being indexed, so more may be found soon.
   *[other] The text of { $count } messages is still being indexed, so more may be found soon.
}
win-files = { $count ->
    [one] { $count } file
   *[other] { $count } files
}
win-save-attachments = &Save Attachments...
win-files-not-saved = { $failed } of the { $count } files could not be saved.
win-new-folder-in-highlighted = The new folder will be created inside the selected folder.
win-delete-folder-ask = Delete the folder “{ $folder }” with its messages and the folders in it? It is deleted on the server too.
win-rename = &Rename...
win-messages-not-saved = The messages could not be saved.
win-messages-not-forwarded = The messages could not be forwarded.

## The Message Inspector (Message > Advanced > Inspect Message): the headings of its outline's columns, and the
## words in its Source tab's find box before anything is typed

win-inspector-column-part = Part
win-inspector-column-type = Type
win-inspector-column-encoding = Encoding
win-inspector-column-size = Size
win-inspector-column-details = Details
win-inspector-find-cue = Find in the source

## Accounts

win-sign-in-google = Sign in with Google
win-sign-in-microsoft = Sign in with Microsoft
win-next = &Next
win-your-account = your account
win-browser-sign-in = (browser sign-in)
win-add = &Add...
win-properties-button = &Properties...
win-signature-button = Si&gnature...
win-sign-in-apps-button = &Sign-in Apps...

## AI agents

win-dont-allow = &Don’t Allow
win-col-address = Address
win-never-written-to = Never written to
win-book-find-label = Type a name or e-mail address:
win-send = &Send
win-dont-send = &Don’t Send
win-unsubscribe = &Unsubscribe
win-dont-unsubscribe = &Don’t Unsubscribe
win-forget-program-ask = Remove this program’s saved permissions and its agents’ activity history? The program will not be uninstalled. You will be asked for permission again the next time it connects.
win-clear-log-ask = Clear the agents’ activity history? This will not undo changes made by the agents.
win-agent-programs = &Programs whose agents have requested access to your mail:
win-change = &Change...
# Tools > AI Agents: takes back everything the selected program did in a span the user picks
win-undo-since = Undo &Since...
win-take-back = &Take Back
win-what-agents-did = Agent &activity:
# under the log of Tools > AI Agents: what the selected row of reads covers (the start and end of its hour), or how to see it
win-agent-reads = What was read from { $from } to { $to }:
win-agent-reads-hint = Select a row of reads above to see what was read.

## Sign-in apps

win-built-in = (built-in)
win-edit = &Edit...

## The installer

# the installer's own words (installer/inbox-classic.nsi), made into installer/languages.nsh by the build;
# { $version } and { $installed } are version numbers, 0.18.0
win-installer-start = Start Inbox Classic
win-installer-welcome-new =
    This will install Inbox Classic { $version }, an e-mail program.

    No administrator rights are needed, it is installed for your account only.
win-installer-welcome-same =
    Inbox Classic { $version } is installed already. This will install it again.

    Your accounts and mail are kept.
win-installer-welcome-update =
    This will update Inbox Classic { $installed } to { $version }.

    If it is running it is closed first. Your accounts and mail are kept.
win-installer-older-ask = Inbox Classic { $installed } is installed, which is newer than { $version }. Install the older version anyway?
win-installer-still-running = Inbox Classic is still running. Close it and try again.
win-installer-remove-mail-ask = Also remove Inbox Classic’s local data, including accounts, downloaded mail, queued messages, settings, contacts, rules and encryption keys? Mail on the servers and entries in the system credential store will remain.

## Updates (the installer's copy; the Microsoft Store and the other platforms update themselves)

win-check-updates = Check for &Updates...
win-update-available-title = Inbox Classic { $version } is available
win-update-available = You have version { $current }. To update, download the installer from the release page and run it. Your mail and settings are kept.
win-update-notify = Click for update details.
win-update-download = &Download
win-update-current = No newer version was found. You have Inbox Classic { $version }.
win-update-failed = Could not check for updates. Check your internet connection and try again.
