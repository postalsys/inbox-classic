#!/usr/bin/env node
// Builds a single HTML page that maps every feature of the app to a screenshot from the UI end-to-end test
// (scripts/ui-e2e.ps1, copied here by scripts/win-ui-e2e.sh; the Mac's and Linux's take the same names), with the
// screenshots embedded:
//   node scripts/feature-map.mjs [screenshot dir, default build/ui-e2e] [output, default build/feature-map.html]
// With --check <windows|mac|linux> it writes no page but fails when a platform's test did not take the screenshot of a
// feature, unless `notYet` below lists it for that platform: a feature added to one app shows up as missing on the
// others until their tests show it too (CI runs this for each platform).

import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';

const args = process.argv.slice(2);
const checkAt = args.indexOf('--check');
const checking = checkAt >= 0 ? args.splice(checkAt, 2)[1] : null;
const dir = args[0] || 'build/ui-e2e';
const out = args[1] || 'build/feature-map.html';
const version = /version = "([^"]+)"/.exec(readFileSync('core/Cargo.toml', 'utf8'))[1];

// each feature: the screenshot, what it does, how to reach it, and what the UI test checks
const sections = [
    {
        title: 'Adding an account',
        intro: 'The first start opens the account form; File > New Account adds more. Google and Microsoft accounts: one click and a sign-in in the browser. Any other: who you are, then the servers and the password.',
        features: [
            {
                shot: 'account-1-form',
                name: 'Step 1: Sign in with Google or Microsoft, or name and address',
                what: "Google's and Microsoft's own sign-in buttons, unchanged as their branding asks: one click opens their page in the browser, and the account added is the one signed in to (read from the sign-in's OpenID Connect ID token), named as at the provider unless a name was typed. Any other account: a name and an address, nothing technical and no password yet; the servers are looked up from the address after Next.",
                how: 'First start, or File > New Account.',
                checked: [
                    'The form opens on the first start',
                    'It starts with the Google and Microsoft sign-in buttons',
                    'And asks no password before the servers are known'
                ]
            },
            {
                shot: 'account-3-servers',
                name: 'Step 2: the password and the servers, looked up',
                what: "Inbox Classic looks up the provider's settings the way Thunderbird does: the provider's own autoconfig file, then Mozilla's ISPDB, then the usual imap. and smtp. names. Only over HTTPS, and it never picks a server without encryption. The password is asked here, next to the servers it goes to, and the form starts in it.",
                how: 'Follows step 1 automatically. Cancel on the lookup skips it.',
                checked: [
                    'The lookup runs and fills in the guessed names (imap.inboxclassic.test for the test address)',
                    'The server form keeps the name typed first'
                ]
            },
            {
                shot: 'account-6-gmail',
                name: 'Providers recognized by their mail servers',
                what: "The lookup works like EmailEngine's: the servers that receive the domain's mail (MX) are checked against a table of hosted providers (Google Workspace, Microsoft 365, Zoho, AWS WorkMail, Yandex and more), then the domain's SRV records, the provider's settings file, Thunderbird's database and Microsoft Autodiscover race, and the first answer wins. DNS questions go over DNS-over-HTTPS, so nobody on the network can hand out other servers. The form says where the settings came from.",
                how: 'Automatic in step 2.',
                checked: ['A Gmail address gets imap.gmail.com and smtp.gmail.com, found by its MX']
            },
            {
                shot: 'account-5b-browser-sign-in',
                name: 'A Google or Microsoft address typed: their sign-in offered',
                what: "An address found at Google (Gmail, Google Workspace) or Microsoft (Outlook.com, Microsoft 365) is offered that provider's sign-in button when its built-in client is turned on (OAuth 2.0 with PKCE and a loopback redirect), with More sign-in options when sign-in apps are: the password and any second step are typed on their page, never into Inbox Classic, and the account then signs in with tokens kept in the Windows Credential Manager. Use App Password goes the password way instead. With nothing to sign in with, the page is left out. A Microsoft 365 organization that has not approved the app is reported as that, with the address where its administrator approves it.",
                how: 'Type the address and click Next; the button follows the lookup.',
                checked: [
                    'With Google turned off (out of the box), a Gmail address goes to the app password way',
                    'Once turned on, a Gmail address is offered Sign in with Google'
                ]
            },
            {
                shot: 'account-5-app-password',
                name: 'App passwords explained',
                what: "Gmail, iCloud, Yahoo, AOL and T-Online do not take the normal password from mail programs. Inbox Classic says so before the server form and offers to open the provider's own instructions. For Outlook.com and Microsoft 365 it shows Microsoft's note that password sign-in is off.",
                how: 'Shown after the lookup when the provider needs one.',
                checked: ['The note appears for a Gmail address']
            },
            {
                shot: 'new-account-1-folders',
                name: 'A new account: its folders first',
                what: "A new account shows its folders within seconds, before any message, and its Inbox is in All Inboxes at once. The folder being downloaded now and its account carry a quiet mark (a sync glyph on Windows, a small spinner on the Mac and Linux), as Mail marks only the mailbox it fetches; folders waiting their turn say so in their tooltip, and an empty list says it is downloading, newest first, rather than looking empty.",
                how: 'Add an account with many messages.',
                checked: [
                    "The account's folders and its Inbox under All Inboxes come before its messages",
                    'Only the folder downloading now and the heading are marked; waiting folders are not',
                    'Its Inbox, still empty, says Downloading messages… with the note'
                ]
            },
            {
                shot: 'new-account-2-downloading',
                name: 'A new account: how far its download is',
                what: 'The first download of a folder fetches the newest messages first, in batches that appear in the list as they come, so the list is of use at once. A bar over the list says how far it is (Downloading messages: 500 of 1,500) with a progress bar, and the status bar the progress of the whole account, every folder the server counted. A download cut short by quitting goes on where it stopped.',
                how: 'Shown while a new account downloads.',
                checked: [
                    'The newest messages are listed first',
                    'The bar says how many of how many, with its progress',
                    "The status bar says the account's progress"
                ]
            },
            {
                shot: 'new-account-3-done',
                name: 'A new account: done',
                what: 'Once every folder is downloaded, the bar, the marks and the progress in the status bar go away by themselves.',
                how: 'Automatic.',
                checked: ['The bar, the marks and the status bar progress are gone', 'The list has every message']
            },
            {
                shot: 'account-4-warning',
                name: 'Warning before an unencrypted connection',
                what: 'Choosing "None (unencrypted)" for either server asks for confirmation first, since the password would travel readable. STARTTLS is required to really encrypt; a server that does not offer it is refused.',
                how: 'Shown when a server is set to None.',
                checked: ['The warning appears']
            }
        ]
    },
    {
        title: 'Sign-in apps',
        intro: 'Signing in through the browser uses an OAuth client registered with the provider. Inbox Classic has its own for Google and Microsoft; an OAuth client of your own, at Google, Microsoft or any OpenID Connect provider, is a sign-in app. Each can be turned on or off for new accounts. The UI test signs in for real against the OpenID Connect provider of ImapKit.',
        features: [
            {
                shot: 'signin-1-apps',
                name: 'Sign-in Apps',
                what: 'The built-in Google and Microsoft clients and the added sign-in apps, each with a check box: checked is offered for new accounts. Out of the box Microsoft is on and Google off, since Google lets only test users sign in with Inbox Classic until it verifies the app. Turning one off never cuts an account off: the accounts that use it keep working. The note under the list says what the selected one is; a built-in client can only be turned on or off.',
                how: 'File > Accounts > Sign-in Apps.',
                checked: ['The built-in clients are listed, Microsoft on and Google off', 'A built-in client can not be edited or removed']
            },
            {
                shot: 'signin-4-editor',
                name: 'Adding a sign-in app',
                what: "One form for every provider: name, issuer, client ID, client secret (kept in the Windows Credential Manager, never shown again), scopes and the IMAP and SMTP servers (always encrypted, the token goes to them). Fill in for Google or Microsoft fills in all but the client. The box at the bottom says how to register a client there and the redirect URI to register, with Copy. OK reads the issuer's OpenID Connect discovery document before saving.",
                how: 'Sign-in Apps > Add, or Add a sign-in app in More sign-in options.',
                checked: ['Fill in for Google fills in its issuer, servers and redirect URI', 'The redirect URI follows the issuer', 'OK saves it, turned on']
            },
            {
                shot: 'signin-3-check',
                name: 'Check',
                what: "Reads the issuer's discovery document and says where its sign-in page and token endpoint are, or why the issuer can not be used: not https, a document for another issuer, no PKCE.",
                how: 'Check in the sign-in app editor.',
                checked: ["Check reads the issuer's discovery document"]
            },
            {
                shot: 'signin-6-first-page',
                name: 'A turned-off client on the first page',
                what: 'A branded button whose built-in client is off is faded and can not be clicked, with the reason under it: "Turned off on this computer. Why?". The same words are its tooltip and what a screen reader says. With both off, the buttons are left out.',
                how: 'File > New Account.',
                checked: [
                    'Sign in with Google is shown turned off, Sign in with Microsoft works',
                    'The reason is under it, without hovering',
                    'Once turned on, Sign in with Google works'
                ]
            },
            {
                shot: 'signin-7-why',
                name: 'Why?',
                what: 'Says why the built-in client may be off and what to do instead.',
                how: 'Why? under a faded button.',
                checked: ['Why? says why it is off']
            },
            {
                shot: 'signin-8-more',
                name: 'More sign-in options',
                what: 'A menu of the sign-in apps that are turned on, and Add a sign-in app. The address typed goes to the provider as the account to sign in to.',
                how: 'More sign-in options on the first page of File > New Account.',
                checked: ['It lists the sign-in app and Add a sign-in app', 'A sign-in app turned off is left out']
            },
            {
                shot: 'signin-10-added',
                name: 'Signed in with a sign-in app',
                what: "The browser opens the provider's page; once it comes back the account signed in to is added (its address and name from the ID token) at the sign-in app's servers, and IMAP and SMTP log in with its access token, made again from the refresh token when it runs out. A redirect that names another issuer (RFC 9207) is refused. When the mail server refuses the token, the error says to check the app's scopes.",
                how: 'Choose the app in More sign-in options.',
                checked: [
                    "Signing in opens the sign-in app's page for the address typed",
                    'The provider sends the browser back and the app says it is signed in',
                    'The account is added and its folders sync with the token'
                ]
            },
            {
                shot: 'signin-11-in-use',
                name: 'An app in use stays',
                what: 'A sign-in app that accounts sign in with can not be removed; the message names them. Its check box still turns it off for new accounts.',
                how: 'Sign-in Apps > Remove.',
                checked: ['Removing it is refused, naming the account', 'Space turns apps on and off']
            },
            {
                shot: 'signin-13-properties',
                name: 'What an account signs in with',
                what: "Properties of an account that signs in through the browser names its sign-in app; only its name can change, its servers are the sign-in's.",
                how: 'File > Accounts > Properties.',
                checked: ['Properties says what the account signs in with']
            }
        ]
    },
    {
        title: 'The main window',
        intro: 'Outlook Express layout: folders on the left, the message list at the top, the message below. Classic Windows controls.',
        features: [
            {
                shot: 'main-1-inbox',
                name: 'Folders and the message list',
                what: 'Laid out as Outlook Express: the folder list starts with the Inbox and Flagged, then the other folders, each with its icon (Inbox, Sent Items, Drafts, Archive, Junk E-mail, Deleted Items), folders with unread mail bold with the count. The title names the selected folder. In the list unread mail is bold, with columns for the paper clip and the flag. Click a column heading to sort, again to reverse. With nothing selected the reading pane says so. The toolbar (on Windows a command bar as in Windows 11) has the Fluent icons with their labels, in groups.',
                how: 'Always there. Drag the borders between the parts to resize them.',
                checked: ['All 7 folders of the account appear', 'The messages are listed', 'The title names the folder']
            },
            {
                shot: 'main-10-flagged',
                name: 'Flagged',
                what: 'One row, right under the Inbox (under All Inboxes with several accounts), lists the flagged messages of every account and folder, with the Folder each is in and how many there are; not those in Deleted Items or Junk E-mail, and on Gmail each once.',
                how: 'The Flagged row in the folder list.',
                checked: ['Flagging a message counts it', 'Flagged lists the flagged messages of every folder', 'Unflagged, it is no longer counted']
            },
            {
                shot: 'folder-1-reopen',
                name: 'A folder opens with a message',
                what: 'Coming back to a folder (or All Inboxes, Flagged and the like) selects and shows the message that was shown in it when it was left; a folder not opened before shows its newest message. The app starts with the folder and the message it was closed on.',
                how: 'Always on. Choose a folder in the folder list.',
                checked: ['A folder come to shows its newest message', 'Back in the Inbox, the message shown when it was left is shown again']
            },
            {
                shot: 'all-sent-1-list',
                name: 'All Sent',
                what: "With two or more accounts, All Sent after All Inboxes lists what every account sent in one list, newest first, with the To column and an Account column. Opened, it has a row per account for that account's Sent Items alone; the account headings no longer list Sent Items. It starts closed.",
                how: 'Select All Sent in the folder tree, or open it with its arrow for one account\'s Sent Items.',
                checked: ["It lists both accounts' sent messages with the To and Account columns", "Its row for one account lists that account's Sent Items alone", 'The account headings have no Sent Items']
            },
            {
                shot: 'all-drafts-1-list',
                name: 'All Drafts',
                what: "With two or more accounts, All Drafts lists every account's drafts in one list, with a row per account under it, as All Sent does. A draft opened from it is written on in the compose window of its own account.",
                how: 'Select All Drafts in the folder tree.',
                checked: ["It lists the drafts of every account", 'The account headings have no Drafts']
            },
            {
                shot: 'all-drafts-2-open',
                name: 'A draft from All Drafts',
                what: 'Opening a draft listed in All Drafts opens the compose window from the account it was saved in, with its text, as from that account\'s Drafts.',
                how: 'Double-click a draft in All Drafts.',
                checked: ["The compose window is from the draft's account, with its text"]
            },
            {
                shot: 'setup-1-export',
                name: 'Export Settings and Accounts',
                what: "File > Export Settings and Accounts writes one file to take to another computer: settings, window preferences, accounts, sign-in apps, contacts with their groups, encryption keys, message rules and trusted senders, each part chosen. With a passphrase (8 characters or more, typed twice) the whole file is encrypted as an OpenPGP message and also holds the passwords, sign-ins and private keys; without one it holds no secrets. Messages are never in it.",
                how: 'File > Export Settings and Accounts.',
                checked: ['The parts are listed and chosen', 'A short or mistyped passphrase is refused', 'The file is written encrypted']
            },
            {
                shot: 'setup-3-import-choose',
                name: 'Import Settings and Accounts',
                what: 'File > Import Settings and Accounts reads such a file: the passphrase first when it has one, then what it holds (the accounts, marked when one is already here, and how many contacts, keys and rules), each part and account chosen. Accounts already here are left as they are, contacts merge, and the summary says what was added and skipped. Everything in the file is checked as the windows check what is typed.',
                how: 'File > Import Settings and Accounts, or the link in Add Mail Account before the first account.',
                checked: ['A wrong passphrase is refused', 'What the file holds is shown before anything changes', 'Accounts already here are skipped, a deleted contact comes back']
            },
            {
                shot: 'setup-5-first-run',
                name: 'Import on the first run',
                what: 'Before the first account, Add Mail Account offers to import settings and accounts from another computer.',
                how: 'The link in Add Mail Account.',
                checked: ['The import is a push button that opens it']
            },
            {
                shot: 'sync-1-off',
                name: 'Settings sync',
                what: "The Sync page of the settings keeps accounts, keys, the Address Book, rules and settings the same on every computer, through a folder a sync app copies (Dropbox, OneDrive, iCloud Drive, Google Drive, Nextcloud, Syncthing) or S3-compatible storage the user owns. No service of ours is in between: everything in the vault is encrypted with the sync passphrase.",
                how: 'The settings, Sync page.',
                checked: ['While off, it says what sync is for and offers Set Up Sync only']
            },
            {
                shot: 'sync-3-start',
                name: 'Set Up Sync',
                what: 'Set Up Sync asks where to keep the vault, looks at it, then asks for a new sync passphrase (twice) when the place is empty, or the one chosen on the first computer when it holds a vault, the name of this computer and what to sync, each kind of data and secret on its own.',
                how: 'The settings, Sync page, Set Up Sync.',
                checked: ['Next is off until a place is given', 'An empty folder asks for a new passphrase twice', 'The first sync writes the vault', 'A wrong passphrase does not join']
            },
            {
                shot: 'sync-4-on',
                name: 'Sync on',
                what: 'While sync is on, the page shows where it syncs through and as what computer, how the last sync went, Sync Now, Computers, History, Turn Off Sync and the switches of what to sync. What another computer changes is applied by itself; a change made at the same time on two computers keeps the later one and puts the other in History.',
                how: 'The settings, Sync page.',
                checked: ['A second computer joins and gets the account', 'A contact it adds arrives on Sync Now', 'Turn Off Sync asks first']
            },
            {
                shot: 'sync-5-computers',
                name: 'Computers of the sync',
                what: 'Computers lists the computers that sync through the place, with when each last synced; Remove takes one that is lost or given away out of the sync, keeping what it synced.',
                how: 'The settings, Sync page, Computers.',
                checked: ['Both computers are listed, this one marked']
            },
            {
                shot: 'all-inboxes-1-list',
                name: 'All Inboxes',
                what: "With two or more accounts, All Inboxes at the top of the folder tree lists the mail of every account's Inbox in one list, newest first, with an Account column naming the account of each message and the unread count of all of them. The app opens on it, with the newest message selected. Reply, Forward, Move and Delete act on the message in its own account, and Create Mail starts from the account of the selected message. Mark All Read on it marks every Inbox read. It goes when only one account is left.",
                how: 'Select All Inboxes at the top of the folder tree.',
                checked: [
                    'It is at the top of the tree, then Flagged, then the accounts',
                    "An account's heading lists its folders but the Inbox, Sent Items and Drafts, which are under All Inboxes, All Sent and All Drafts",
                    "It lists the mail of both accounts' Inboxes, newest first, with the Account column naming each",
                    'The status bar counts both Inboxes',
                    'A reply goes from the account of the message',
                    'Mark All Read marks both Inboxes read on the servers'
                ]
            },
            {
                shot: 'all-inboxes-3-accounts',
                name: 'All Inboxes by account',
                what: "Under All Inboxes each account's Inbox has a row of its own, named as the account is, with its unread count: the one place each account's Inbox is, as the account's heading lists its other folders. All Inboxes lists every Inbox's mail; a row under it lists that Inbox alone, and the title names the Inbox and the account. The folder list remembers which rows were open. Each account has an Account name of its own (Gmail, Work), set in its Properties, which Account Properties in the right-click menu of the account's row opens; a new one starts with its provider's name or its domain.",
                how: "Open All Inboxes in the folder tree and select an account's row under it; right-click it and choose Account Properties for the Account name.",
                checked: [
                    'All Inboxes has a row for each account, with its unread count',
                    "An account's row lists its Inbox alone, the title names it",
                    "The row's menu ends with Account Properties, which opens that account's Properties",
                    "The Account name set in Properties is the account's heading and its row's name"
                ]
            },
            {
                shot: 'account-menu',
                name: "The account's menu",
                what: "A right-click on an account in the folder tree offers Send and Receive (that account's server alone), Mark All Read (every folder of the account), New Folder and Properties.",
                how: 'Right-click an account in the folder tree.',
                checked: [
                    'The menu has Send and Receive, Mark All Read, New Folder and Properties',
                    "Mark All Read marks the account's folders read on its server, not the other account's"
                ]
            },
            {
                shot: 'all-inboxes-4-reorder',
                name: 'Reorder accounts',
                what: "With two or more accounts, they have an order of your own: drag an account's heading, or its Inbox under All Inboxes, above or below another, and a line shows where it lands. The rows under All Inboxes and the accounts' headings below follow the same order. Move Up and Move Down on the account's menu do the same from the keyboard.",
                how: 'Drag an account or its row under All Inboxes; or right-click it and choose Move Up or Move Down.',
                checked: [
                    'Moving the second account first puts it first under All Inboxes and in the folder tree',
                    "Move Down on the account's menu puts it back"
                ]
            },
            {
                shot: 'move-1-dialog',
                name: 'Move and Copy to Folder',
                what: 'Move to Folder and Copy to Folder show the folders of every account in a tree, with a filter box at the top (type part of a name to narrow it), the last folders used under Recent, and New Folder. The folder the messages are in is shown but can not be chosen, and the button says what it does: Move or Copy.',
                how: 'Edit > Move to Folder (Ctrl+Shift+V) or Edit > Copy to Folder, or the message menu.',
                checked: [
                    'The folders of both accounts are in the tree, with a filter box',
                    'The folder the message is in can not be chosen, and the button says Move',
                    'The filter narrows the tree; the folder used last is under Recent'
                ]
            },
            {
                shot: 'move-2-accounts',
                name: 'Moving between accounts',
                what: "Messages move or copy to a folder of another account through the dialog or by dragging them onto it. The message is copied to the other account's server first, with its flags and date, and only then removed from its own, so nothing is lost when the connection drops or the app quits on the way; it goes on with the next sync. The status bar says how far it is, and Edit > Undo moves it back.",
                how: 'Move to Folder or Copy to Folder and a folder of another account, or drag messages onto one (Ctrl, Option on the Mac, copies).',
                checked: [
                    "A message moved to the second account's Archive is there on its server, with its flags, and gone from the first",
                    'Undo brings it back to the first account',
                    'Copy keeps it in the Inbox; a drag onto the other account moves it'
                ]
            },
            {
                shot: 'all-inboxes-2-menu',
                name: "All Inboxes' menu",
                what: 'A right-click on All Inboxes offers Mark All Read, which marks every Inbox read; the folder commands (New Folder, Rename, Delete) are left out, as All Inboxes is no folder of one account.',
                how: 'Right-click All Inboxes in the folder tree.',
                checked: ['The menu has Mark All Read alone']
            },
            {
                shot: 'accounts-1-list',
                name: 'Accounts: change and remove',
                what: "File > Accounts lists the accounts with their address and incoming server. Properties (or a double-click) changes one (leave the password empty to keep it; an account that signs in through the browser only has its name changed, its servers are the provider's). Remove (or Delete) takes it out with its downloaded mail and saved password; the mail on the server stays.",
                how: 'File > Accounts; double click an account for its Properties.',
                checked: [
                    'Both accounts are listed',
                    'Properties shows the saved settings and saves a new name',
                    'Remove asks, removes it, and it leaves the folder tree'
                ]
            },
            {
                shot: 'status-1-sign-in',
                name: 'An account that is not signed in',
                what: "When an account's server refuses its sign-in (a password rejected, a Microsoft or Google token expired or revoked), the account's row in the folder tree (its Inbox when it is the only account) shows a warning mark with the reason, a bar over its list says its mail may be out of date with Sign In Again or Enter Password, and the status bar says it needs a sign-in instead of Done. The app asks once; after Cancel the mark, the bar and the status bar keep saying it, the tray (the Dock on the Mac) shows a warning and a notification comes while the window is in the background. Scheduled checks then wait longer each time (10 minutes, 30 minutes, an hour, then every 4 hours), so a wrong password does not lock the mailbox; Send/Recv tries at once. A provider outage is not taken for a refused sign-in.",
                how: 'Click the mark in the folder tree, the button in the bar, Tools > Sign In Again or the account\'s right-click menu.',
                checked: [
                    'A refused password shows the mark, the bar and the status bar, and asks once',
                    'After Cancel they stay, and Send/Recv asks nothing more',
                    'Enter Password signs it in and the mark goes',
                    'A revoked token offers Sign In Again, which signs in through the browser',
                    'A 503 from the token endpoint shows no mark'
                ]
            },
            {
                shot: 'status-4-admin',
                name: 'A sign-in that signing in again can not fix',
                what: "When Microsoft says the organization's administrator must allow Inbox Classic, the bar says so and offers the link for the administrator instead of Sign In Again; when the provider has IMAP turned off for the mailbox, the bar says that and offers Help. When the browser signs in as another address than the account's, the bar names it and Try Again asks the provider for its account picker.",
                how: 'The bar over the account\'s list.',
                checked: [
                    'Admin consent offers Copy Link for Administrator and no Sign In button',
                    'Another address is named, and Try Again asks for the account picker'
                ]
            },
            {
                shot: 'status-10-not-connected',
                name: 'A mailbox the provider does not connect',
                what: 'Microsoft sometimes takes the sign-in but answers "User is authenticated but not connected" while it moves the mailbox or its servers are busy. Inbox Classic treats it as a connection that failed and tries again with a fresh token: after two checks the account shows the quiet gray mark and a bar with Try Again, never a dead end. Only when it lasts over half an hour of fresh sign-ins does the bar say IMAP may be turned off. The mark\'s tooltip, a quieter line under the bar\'s words and the account\'s Properties show the last error in the server\'s words with its time, and Sign In Again stays on for an account that signs in through the browser. A small log of sign-in and connection events (inbox-classic.log in the profile folder, no passwords, tokens or mail) keeps them for support.',
                how: 'Point at the mark, read the bar, or open the account\'s Properties.',
                checked: [
                    'One answer shows no mark and asks nothing',
                    'Two show the gray mark and the bar with Try Again, not IMAP turned off',
                    'The tooltip, the bar and Properties show the last error',
                    'Properties offer Sign In Again, on'
                ]
            },
            {
                shot: 'status-6-cannot-connect',
                name: 'An account that can not connect',
                what: 'When an account can not reach its server for two checks in a row, a quiet gray mark replaces its count in the folder tree, a bar says it can not connect with Try Again, and the status bar says so instead of Done. It goes by itself once the server answers again.',
                how: 'Click the mark or Try Again in the bar.',
                checked: ['Two failed checks show the gray mark and the bar', 'With the server back, Try Again takes them away']
            },
            {
                shot: 'find-1-results',
                name: 'Search',
                what: 'The search field at the right of the toolbar finds messages in every folder of every account by the words of their subject, people, file names and text, as you type, from a full-text index on this computer (SQLite FTS5): words match where they start, accents and case do not matter. The results are one list with a Folder column. The text of every message is fetched for the index in the background, only its text part, without marking it read. A click anywhere in the field starts typing; Esc, the × at its end, emptying it or choosing a folder shows the folder again.',
                how: 'The search field at the right of the toolbar, Edit > Find Message, or Ctrl+Shift+F.',
                checked: [
                    'A click anywhere in the search field gives it the focus',
                    'A subject word finds that message only',
                    'It searches every folder, with a Folder column',
                    'A sender address is found',
                    'A bar over the list says what was found for which words, the title where',
                    'Clear search on it ends the search',
                    'Clearing it, or its × button, shows the folder again',
                    'Words of the text are found, once the background indexing read them'
                ]
            },
            {
                shot: 'find-3-no-results',
                name: 'No results',
                what: 'When nothing matches, the search bar says "No results for" the words, and the list says so in its middle, with what the search looks at and what to try. While the text of some messages is still being indexed, both say how many, as more may be found soon. An empty folder says "There are no items in this view."',
                how: 'Search for something no message has.',
                checked: ['Nothing is listed for what nothing has', 'The search bar says there are no results']
            },
            {
                shot: 'find-4-cjk',
                name: 'Words without spaces',
                what: 'Japanese and Chinese write words without spaces between them, and Korean words carry endings, so the search index takes each of their characters as a word and searches a word as those characters in a row: a word is found inside a longer one, in the subject, the people, file names and the text. Full width letters and digits are found as their ASCII forms.',
                how: 'Search for a Japanese, Chinese or Korean word.',
                checked: [
                    'A Japanese word inside the subject finds its message',
                    'A Chinese word inside the subject finds its message',
                    'A Korean word with its ending left off finds its message',
                    'One character alone finds it too'
                ]
            },
            {
                shot: 'find-2-every-folder',
                name: 'Gmail search syntax',
                what: 'The search takes Gmail\'s syntax: "phrases", -word, OR, from:, to:, subject:, filename:, is:unread, is:read, is:starred, is:answered, has:attachment, in:inbox or in: and a folder name, before:, after:, older_than:, newer_than:, larger: and smaller: (the field\'s tooltip lists them). Results from other folders open, and Reply, Delete, Move and Flag work on them, in their own folder.',
                how: 'Type the operators in the search field.',
                checked: [
                    'from: finds by sender',
                    'Messages of other folders are found, in:inbox narrows them to the Inbox',
                    'is:unread lists the unread messages',
                    'A result from another folder is shown in the reading pane',
                    'Esc ends the search, without the Folder column'
                ]
            },
            {
                shot: 'tray-3-badge',
                name: 'The unread count on the taskbar',
                what: "The taskbar button carries the number of unread messages in the Inboxes as a small red badge (99+ past 99), gone when there are none, as the Mac's Dock and Linux docks show it. On Windows the badge is a rounded square filling the overlay, its corners and the number smooth at any scale.",
                how: 'It is there by itself while the app runs.',
                checked: ['The taskbar button shows the unread count', 'The badge is a rounded square with smooth edges']
            },
            {
                shot: 'tray-2-taskbar',
                name: 'The tray and new mail notifications',
                what: "The Inbox of each account is watched (IMAP IDLE), so new mail comes in as it arrives. Closing the window keeps the app in the notification area, still checking mail; the icon's tooltip and a count on the taskbar button say how many messages are unread in the Inboxes. New unread mail shows a Windows notification while the window is not in front; a click opens the message. Tools > Notify of New Mail turns them off.",
                how: 'Close the window; click the tray icon to open it again, right-click it for Check for New Mail and Exit. File > Exit ends the app.',
                checked: [
                    'The app has its icon in the notification area',
                    'Closing the window hides it in the tray, and the app keeps running',
                    'New mail comes in without a sync while it is hidden',
                    'A click on the icon shows the window again'
                ]
            },
            {
                shot: 'main-2-new-mail',
                name: 'Send/Recv (F5) and automatic checks',
                what: 'Every account is checked at start and every ten minutes; Send/Recv or F5 checks now. The arrow beside Send/Recv checks one account; the one beside Create Mail starts a message from a chosen account. New mail appears in the list without restarting.',
                how: 'Send/Recv on the toolbar (or its arrow), Tools > Send and Receive All, or F5.',
                checked: ['A message added on the server appears after Send/Recv']
            },
            {
                shot: 'main-3-sent-items',
                name: 'Sent Items',
                what: 'A copy of everything sent is kept in the Sent folder on the server, so other mail programs see it too. Sent Items and Drafts name whom each message went to, in a To column, instead of the sender.',
                how: 'Select Sent Items in the folder tree.',
                checked: ['Sent Items lists the reply and the new message', 'Its person column is To, with the recipients']
            }
        ]
    },
    {
        title: 'Reading mail',
        intro: 'Messages are parsed in Rust and shown in a locked-down WebView2: scripts never run, nothing is loaded from the internet unless you ask, links open in your browser.',
        features: [
            {
                shot: 'read-30-text-size',
                name: 'Text Size',
                what: 'View > Text Size shows messages, and the text being written, Largest to Smallest, as Outlook Express did; the size in use is checked and kept. It has no keys, and the web views\' own zoom is off, so it never changes by accident.',
                how: 'View > Text Size.',
                checked: ['Medium at first', 'Larger shows the message larger', 'Medium again']
            },
            {
                shot: 'read-7-properties',
                name: 'Message Properties',
                what: "What a message is, as Outlook Express's General tab showed it: its subject, sender, folder, size, files, whether it is signed or encrypted, and when it was sent and received.",
                how: 'File > Properties, or Alt+Enter.',
                checked: ['General shows the subject and its rows', 'Attachments says 1 file', 'OK closes it']
            },
            {
                shot: 'read-7b-properties-details',
                name: 'Message Properties: Details',
                what: 'The Internet headers of the message, as the Details tab of Outlook Express shows them: who sent it through which servers, its IDs and dates. Shown as text, to read and copy, with a Message Source button.',
                how: 'File > Properties, the Details tab.',
                checked: ['The headers are shown, without the body', 'Message Source opens the Message Inspector on Source']
            },
            {
                shot: 'read-14-menu',
                name: 'The message right-click menu',
                what: 'Right-click a message for what can be done with it, as in Outlook Express: reply, forward, mark it read or unread, flag it, junk it, move it, delete it, save or print it, and see its source or properties. The menu fits the message: Mark as Unread for a read one, Not Junk in Junk E-mail, Open for a draft.',
                how: 'Right-click a message in the list, or press the menu key (Shift+F10) on the selected one.',
                checked: ["The menu has the message's actions", 'A read message offers Mark as Unread, not Mark as Read']
            },
            {
                shot: 'read-15-source',
                name: 'View Source',
                what: 'The whole message as the server keeps it (RFC 822): every header, every part, attachments as their encoded text, on the Message Inspector\'s Source tab. Shown as plain text with control characters made harmless; a message over 4 MB is cut short with a note. Save As saves the whole message as an .eml file, as File > Save As does.',
                how: 'View > Message Source (Ctrl+U on Windows and Linux), or View Source on the right-click menu.',
                checked: ['It shows the header and every part', 'The window names the message', 'It opens on the Source tab']
            },
            {
                shot: 'inspect-0-menu',
                name: 'Message > Advanced',
                what: 'The tools for a closer look at a message, one level down in the Message menu and the right-click menu: Inspect Message, Copy BODYSTRUCTURE (the server\'s, in one line), Copy Message Location (an IMAP URL, RFC 5092) and Download Message Again (the copy on this computer replaced by a new one from the server).',
                how: 'Message > Advanced, or Advanced on the right-click menu.',
                checked: ['The submenu has its four commands']
            },
            {
                shot: 'inspect-1-outline',
                name: 'Message Inspector: Outline',
                what: "Every part of a message as a tree: its IMAP part number, its type in its kind's colour, its encoding, its size with a bar, its file name and Content-ID. Attached messages are opened, and parts are numbered as IMAP numbers them. Problems are marked on their parts: lines longer than mail allows, a missing boundary, 8-bit data marked 7bit, cid: links no part answers, and where the server's BODYSTRUCTURE disagrees with the copy.",
                how: 'Message > Advanced > Inspect Message (Ctrl+Alt+I, \u2325\u2318I on the Mac).',
                checked: ['The parts are listed with their numbers', 'The problems button lists the newsletter\'s problems']
            },
            {
                shot: 'inspect-2-wire',
                name: 'Message Inspector: Wire',
                what: "The server's own BODYSTRUCTURE, a part a line, with each field's name as a hint (Hints turns them off; Copy BODYSTRUCTURE never copies them). Clicking a line selects its part.",
                how: 'Structure > Wire in the Message Inspector.',
                checked: ['A line is labelled 1.2']
            },
            {
                shot: 'inspect-3-headers',
                name: 'Message Inspector: Headers',
                what: "The selected part's headers: the message's, or a part's MIME header, each line with its line number in the message.",
                how: 'Headers in the Message Inspector.',
                checked: ['The PNG part\'s header starts with Content-Type:']
            },
            {
                shot: 'inspect-4-source',
                name: 'Message Inspector: Source',
                what: "The whole message, with the selected part's header and body tinted where they lie, so a part can be found in the source at a glance.",
                how: 'Source in the Message Inspector, or View > Message Source.',
                checked: ['The PNG part\'s lines are tinted']
            },
            {
                shot: 'inspect-5-decoded',
                name: 'Message Inspector: a part\'s content',
                what: "Under every tab, the selected part: its FETCH names and a ready UID FETCH command to copy, its content as sent or decoded (text in its charset, anything else as hex, never rendered), and Save Part As.",
                how: 'Select a part in the Message Inspector.',
                checked: ['The PDF part decoded shows as hex', 'Save Part As is offered']
            },
            {
                shot: 'inspect-6-dark',
                name: 'Message Inspector in dark mode',
                what: "The Message Inspector follows the system's dark mode, its colours readable on both.",
                how: 'Turn on dark mode in the system.',
                checked: ['The Outline is dark']
            },
            {
                shot: 'pictures-2-trusted',
                name: 'Pictures from trusted senders',
                what: "The pictures bar's menu offers to always download pictures from the sender, or from everyone at their domain. They then load by themselves, but only when the account's provider confirms the message comes from that domain (DKIM or DMARC in its Authentication-Results), so a forged sender still asks and says why. Nothing loads by itself in Junk E-mail.",
                how: 'The arrow beside Download Pictures in the pictures bar.',
                checked: [
                    'A confirmed sender is offered Always from the address and from the domain',
                    'A forged one is told it could not be confirmed',
                    "Trusted, the confirmed one's pictures load without the bar; the forged one still asks"
                ]
            },
            {
                shot: 'pictures-3-options',
                name: 'Trusted senders and pictures in every message',
                what: 'The Reading page of Options has Trusted Senders, which lists them with Remove, and "Download pictures in all messages", off out of the box, with what it tells senders. On Windows Cancel in Options undoes a removal too.',
                how: 'Tools > Options > Reading (Inbox Classic > Settings > Reading on the Mac, Main Menu > Preferences > Reading on Linux).',
                checked: ['The trusted sender is listed and can be removed', "With the setting on, every message's pictures load"]
            },
            {
                shot: 'open-1-from-store',
                name: 'A message downloaded ahead opens at once',
                what: 'New mail is downloaded as it arrives, so opening it shows it from this computer at once, with no download. While a message is downloaded, the pane says how large it is.',
                how: 'Open a message that came in since the app started.',
                checked: ['A new message is downloaded before it is opened', 'It opens from the store, without a download']
            },
            {
                shot: 'large-1-text-first',
                name: 'Large messages show their text first',
                what: 'A message over 1 MB shows its text and the pictures in it first, fetched by part, with its attachments listed; the rest follows in the background, and the status bar says how far it is. Its attachments, Save As, View Source and Forward wait until it is all here.',
                how: 'Open a large message.',
                checked: ['The text is shown before the rest is here', 'The status bar says how far it is, then that it is all here']
            },
            {
                shot: 'download-1-options',
                name: 'Messages downloaded before they are opened',
                what: 'New mail is downloaded as it arrives, so it opens at once, and the messages above and below the one opened are fetched for Next and Previous. Options says what is downloaded ahead (recent messages up to 1 MB out of the box, all of them, or only when opened) and how much each account keeps; past it, the oldest are removed and downloaded again when opened. Junk E-mail, Deleted Items and Gmail’s All Mail are downloaded only when opened.',
                how: 'Tools > Options > Downloading (Inbox Classic > Settings > Downloading on the Mac, Main Menu > Preferences > Downloading on Linux).',
                checked: ['What is downloaded ahead and 1 GB kept for each account are shown', 'A choice is kept']
            },
            {
                shot: 'list-unread-only',
                name: 'Unread only',
                what: "The list's unread messages only, in every folder, remembered: View > Hide Read Messages, or the toolbar's filter button. A message read stays listed until you go to another folder, so it does not vanish while you read it.",
                how: 'View > Hide Read Messages, or the filter button in the toolbar.',
                checked: ['Only the unread messages are listed', 'One read stays until the folder changes', 'Turned off, every message is back']
            },
            {
                shot: 'layout-1-columns',
                name: 'The column layout',
                what: 'Folders, messages and the message side by side, for a wide screen. Each message is a row of three lines: who and when, the subject with its marks, and the first words the sender wrote (without the quoted reply). Classic stays as it was.',
                how: 'View > Layout > Columns, or Layout on the Reading page of Options (Settings on the Mac, Preferences on Linux).',
                checked: ['The list stands beside the reading pane', 'Rows of three lines with the first words', 'Back to Classic as before']
            },
            {
                shot: 'layout-2-automatic',
                name: 'The layout chosen by the width',
                what: 'Automatic, the default: a window 1320 wide or wider shows the column layout, one narrower than 1200 the classic one, and in between it keeps what it has, so dragging the edge does not make it flicker. The first time, the status bar says where to change it.',
                how: 'View > Layout > Automatic, then make the window wider or narrower.',
                checked: ['Wide: Columns', 'Narrow: Classic', 'The status bar says so once']
            },
            {
                shot: 'layout-4-sort',
                name: 'Sort By',
                what: 'View > Sort By orders the list by date, sender, subject or size, ascending or descending, in both layouts. The column layout has no column headings: the Sorted by button above the list opens the same choices.',
                how: 'View > Sort By, the Sorted by button in the column layout, or a column heading in the classic one.',
                checked: ['The order changes', 'The button says what the list is sorted by']
            },
            {
                shot: 'pictures-4-list',
                name: "Senders' pictures in the message list",
                what: "In the column layout each row has the sender's picture: the brand's logo when the mail provider confirmed it, else the sender's initials on a quiet fill. A logo is downloaded once for each brand, never for each message, so no sender learns who opened what.",
                how: "The column layout (View > Layout > Columns). The Reading page of Options turns them off: Show senders’ pictures in the message list.",
                checked: ['A confirmed logo in its row', 'Initials for the rest', 'The setting turns them off']
            },
            {
                shot: 'pictures-5-contact',
                name: "Contacts' pictures in the list and the reading pane",
                what: "Mail from a contact with a picture shows it in the column layout's row and beside the message, when the provider confirmed the sender's domain.",
                how: 'Give a contact a picture in the Address Book; the column layout shows it.',
                checked: ['In the row', 'In the reading pane']
            },
            {
                shot: 'layout-5-conversation',
                name: 'Conversations in the column layout',
                what: 'A conversation is one row with its count; opened, its messages follow it, indented.',
                how: 'Click the count at the right of a conversation, or press Right and Left.',
                checked: ['A conversation opens and closes', 'Its messages are indented']
            },
            {
                shot: 'layout-3-folders-hidden',
                name: 'Hiding the folder list',
                what: 'More room for the messages: View > Folder List (F9, Control-Command-S on the Mac) hides the folder list and brings it back, remembered. While it is hidden, a folder is chosen from the folder button (Linux) or Go to Folder.',
                how: "View > Folder List, the close box on its Folders caption (Windows), or the toolbar's sidebar button (the Mac and Linux).",
                checked: ['The list hides and comes back', 'A folder is still chosen while it is hidden', 'The choice is kept']
            },
            {
                shot: 'read-1-html',
                name: 'HTML messages, with pictures sent inside them',
                what: 'HTML mail is cleaned (no scripts, no forms, no tracking) and shown with its layout. Pictures that travel inside the message are shown at once. Showing a message for a second marks it read, on the server too.',
                how: 'Click a message, or move through the list with the arrow keys.',
                checked: [
                    'Showing the message sets \\Seen on the server',
                    'The Attachments button appears and counts the file',
                    'The Download pictures button appears'
                ]
            },
            {
                shot: 'read-1-html',
                name: 'Pictures in a message drawn by Inbox Classic',
                what: "No picture a sender put into a message reaches the web view as it came. Pictures sent inside the message (cid:), written into it (data:) and SVG pictures are decoded and drawn again by Inbox Classic's own core, in Rust, and the web view shows only that copy; what cannot be drawn shows a plain gray box. The message's own style sheet loses its pictures and fonts that are not on the internet, so no sender's font reaches the system's font parsers. Printing puts the same copies on paper.",
                how: 'Automatic.',
                checked: [
                    "The banner's address is a preview address, and it loads at its size",
                    'No picture of the document has a data: or cid: address',
                    'The printout has the banner in it',
                    'Right-clicking the linked banner still offers Copy Link'
                ]
            },
            {
                shot: 'read-6-folded',
                name: 'Earlier messages folded away',
                what: 'A reply usually carries the messages before it. They fold behind a ••• button under what the sender wrote, so the new part is what you see; click to open them. Which part is history is decided by a Rust port of email-content: only what is clearly an earlier message or a forward is folded, anything uncertain stays in view.',
                how: 'Automatic; click ••• to see the earlier messages.',
                checked: ['A Gmail-style reply shows the new text with the quote folded']
            },
            {
                shot: 'read-2-pictures',
                name: 'Pictures from the internet, only when asked',
                what: 'Pictures the sender keeps on the internet would tell the sender that, when and where you opened the message, so they are blocked. As in Outlook Express, a yellow bar across the message says so when the message has such pictures; a click on it shows them for this message. The core fetches them itself, only from public addresses of the internet (never this computer or the local network, so a message can not reach a router or printer through them), through the system\'s proxy, and redraws them as its own images: the reading pane never asks the network for anything.',
                how: 'Click the yellow bar over the message, or View > Download Pictures.',
                checked: [
                    'The bar appears for a message with such pictures, not for others',
                    'A click shows the pictures and the bar goes away',
                    'The core fetched the photo once; the picture on a local network address was never asked',
                    'The reading pane asked the internet for nothing'
                ]
            },
            {
                shot: 'read-13-downloading',
                name: 'Messages being downloaded',
                what: 'A message is downloaded when it is opened, on a connection of its own, so it does not wait behind a long sync of a new account. Its header shows at once from the list; should the message take longer than a moment, the pane says it is being downloaded.',
                how: 'Select a message that was not downloaded yet.',
                checked: ["The header shows the message's sender and subject at once", 'The pane says the message is being downloaded']
            },
            {
                shot: 'read-12-not-downloaded',
                name: 'Messages that could not be downloaded',
                what: 'When the server can not be reached, the pane says why in words (the server, the sign-in or a secure connection), and a bar offers to try again. The message is tried again by itself once the account syncs.',
                how: 'Click the bar (Try Again on the Mac and Linux), or wait for the account to be back online.',
                checked: ['A message that can not be downloaded says why, with Try Again', 'Once the account is back the message shows by itself']
            },
            {
                shot: 'read-3-attachments',
                name: 'Attachments',
                what: 'The paper clip at the right of the header, with how many files there are, lists them with their sizes; Save Attachments saves them all into a folder, a file already there kept and the new one numbered. Files are saved, never opened from here. Names are made safe in Rust: no folder parts, no characters Windows forbids, nothing that makes a name look like something else.',
                how: 'The paper clip button at the right of the message header.',
                checked: ['The menu offers the file']
            },
            {
                shot: 'attach-1-strip',
                name: 'Opening attachments',
                what: "A strip under the message header shows each attached file with its icon, name and size, in the reading pane and in a message's own window. Double-click or Enter opens a file with the program the system uses for it, from a private folder of the user's that is emptied after a day; the file is marked as from the internet. The core decides what each file is.",
                how: 'Double-click a file in the strip, or Tab to the strip, choose with the arrow keys and press Enter.',
                checked: [
                    'Each file shows with its icon, name and size',
                    'The file opened is byte for byte what was sent, in the private folder',
                    'The keyboard reaches and opens the files',
                    'The message window has the strip too'
                ]
            },
            {
                shot: 'attach-2-menu',
                name: "An attachment's menu",
                what: 'A right-click on a file in the strip offers Open, Save As... and Save All...',
                how: 'Right-click a file in the strip, or press the context menu key.',
                checked: ['The menu offers Open, Save As and Save All']
            },
            {
                shot: 'attach-3-refused',
                name: 'Files that can run programs',
                what: 'A file that can run code (a program, script, installer, shortcut, disk image, web page or an Office file with macros) is never opened from a message: Open is greyed and the app says why. It can be saved, to be opened by the user knowingly.',
                how: 'Double-click such a file in the strip.',
                checked: ['Open is greyed for a program', 'Trying to open it says why, and nothing is opened']
            },
            {
                shot: 'attach-4-encrypted-note',
                name: "An encrypted message's attachments",
                what: "An encrypted message's attachment opens like any other. The first time, a note says that to open it the file is stored decrypted on this computer, in a private folder emptied after a day.",
                how: 'Double-click a file of an encrypted message.',
                checked: ['The note shows the first time only', 'The decrypted file opens']
            },
            {
                shot: 'read-30-previews',
                name: 'Pictures and PDF files in the message',
                what: "Attached pictures and the first five pages of PDF files show after the message's text, each with its name and size, at most the width of the pane. They are copies the core draws itself in Rust (no sender's bytes reach the web view's decoders, nothing runs, nothing loads from the internet), served to the web view under a token of the view that the sender's HTML can not know. Their space is kept before they arrive, so the text never moves.",
                how: 'Open a message with a picture or a PDF file; click a preview, or Tab to it and press Enter, to open the file. Turn off "Show attachments in messages" (Reading) to see only the strip.',
                checked: [
                    'The photo and the three pages of the invoice show after the text',
                    'A preview opens its file',
                    'A long PDF file shows five pages and a link to the rest',
                    'The setting turns the previews off, and PDF files alone'
                ]
            },
            {
                shot: 'read-31-previews-pdf-off',
                name: 'PDF files off after one closed the app',
                what: 'Should a PDF file ever end the app while it is drawn, the core turns PDF previews off at the next start (a crash marker names the file) and says so where the previews are, naming the setting that turns them on again. Pictures still show.',
                how: 'Turn on "Show PDF files in messages" (Reading) again.',
                checked: ['The notice shows with the photo', 'Turning the setting on brings the pages back']
            },
            {
                shot: 'read-32-previews-tiles',
                name: 'Files not drawn, and Show in Message',
                what: 'A picture or PDF file the core does not draw (HEIC, AVIF and JPEG XL pictures, a PDF file with a password, a file too large or not what its name says, one still downloading) is a tile after the text instead: its type, name, size and why, the same size whatever it says, opening the file as the strip does. Show in Message in the strip menu of a file takes it out of the message or draws it, also with the previews turned off; the text stays where it was.',
                how: 'Right-click a file in the strip (Shift+F10) and choose Show in Message.',
                checked: [
                    'The HEIC picture and the protected PDF file are tiles that say why',
                    'Tab and Enter on a tile open the file',
                    'Show in Message is checked for a file shown, greyed for a tile',
                    'Choosing it takes the file out and back without the text moving',
                    'With the previews off it draws one file'
                ]
            },
            {
                shot: 'read-33-previews-print',
                name: 'Printing a message with its pictures',
                what: 'Print puts the pictures after the text on the paper, drawn by the core if the pane had not yet, and a line for each PDF file and tile that says it is not printed and to open it to print it.',
                how: 'Print a message with a picture and a PDF file.',
                checked: ['The photo is on the paper', 'A line names the invoice, which is not printed']
            },
            {
                shot: 'read-4-save',
                name: 'Saving an attachment',
                what: 'The standard Save dialog, suggesting the safe name, starting in Downloads (after that, where you saved last).',
                how: 'Choose a file in the paper clip menu.',
                checked: ["The suggested name is the attachment's", 'The saved file is byte for byte what was sent']
            },
            {
                shot: 'read-17-find',
                name: 'Reading with the keyboard',
                what: "View > Next Message and Previous Message step through the list; Next Unread Message (N in the list) finds the next unread message and offers the next folder with unread mail when none is left, as Outlook Express does. Edit > Find in This Message finds words in the message shown, with the web view's own find (no script runs in the message).",
                how: 'Ctrl+. and Ctrl+, (Cmd+] and Cmd+[ on the Mac, Ctrl+< for Previous on Linux), N in the list, F3 (Cmd+Option+F).',
                checked: [
                    'Next and Previous Message select the rows below and above',
                    'Next Unread selects the next unread message, then offers the next folder with unread mail',
                    'Find in This Message finds a word of the message, and says when it is not there'
                ]
            },
            {
                shot: 'read-18-go-to',
                name: 'Go to Folder',
                what: 'View > Go to Folder shows the folders of every account in a tree, narrowed as a part of a name is typed, the ones used last at the top; choosing one shows it.',
                how: 'View > Go to Folder, Ctrl+Y (Cmd+Shift+Y on the Mac).',
                checked: ['Go to Folder lists the folders of every account and typing narrows them', 'Choosing Sent Items there shows Sent Items']
            },
            {
                shot: 'threads-1-collapsed',
                name: 'Conversations',
                what: "The list groups the messages that answer each other into conversations (by their Message-IDs, In-Reply-To and References; on Gmail by Gmail's own conversations), one row each with how many messages it has and how many are new, the sender and first words of the message it opens (its oldest unread, else its newest), bold while one is unread, placed by its newest message. Selecting the row shows the whole conversation in the reading pane as a stack of the platform's own controls: its subject, how many messages and who wrote over it, each open message a frame of its own (sender, recipients, date, its own Reply, Reply All, Forward and More buttons, its body as tall as the message), each folded one a row, with the user's replies (as You), drafts and the messages filed in other folders; the read middle of a long conversation folded into one row. An action on a conversation's row acts on all of its messages; Delete, Move and Archive ask about the ones in other folders.",
                how: 'On by default; Group messages by conversation on the Reading page of Tools > Options turns it off.',
                checked: [
                    'The Inbox lists the conversation once, with its count and how many are new',
                    'Selecting it shows the whole conversation at its oldest unread message, the read one folded',
                    'Each open message is a frame of its own, as tall as the message',
                    'The unread messages it showed are marked read on the server',
                    'Print Conversation prints every message',
                    "Mark Read on the conversation's row marks all three read on the server"
                ]
            },
            {
                shot: 'threads-6-conversation-line',
                name: 'A message of the conversation',
                what: "In the conversation in the reading pane, a click on a folded message's row opens it and selects it; a click on an open message selects it (Reply, Forward, Print and the bars act on the selected one) and folds nothing; the arrow of a row or frame opens or folds it. Each frame's own Reply, Reply All and Forward act on its message. View > Next and Previous Message in Conversation (Alt+Down and Alt+Up), Open All Messages and Fold All Messages move through it.",
                how: 'Click a row, a frame or an arrow in the reading pane.',
                checked: [
                    "A click on a folded row opens it and selects it",
                    'A click on an open message selects it and folds nothing',
                    'The arrow folds a message',
                    "A frame's own Reply replies to its message"
                ]
            },
            {
                shot: 'threads-7-long',
                name: 'A long conversation',
                what: 'In a long conversation the read messages in the middle (four or more in a row, between the first message and the last two read ones) are folded into one row that says how many it holds; a click lists them. View > Open All Messages opens every message, only the bodies near what is seen made so a long conversation stays light; Fold All Messages folds every one but the selected one; Next and Previous Message in Conversation move the selection.',
                how: 'View > Open All Messages, Fold All Messages, Next Message in Conversation (Alt+Down), Previous Message in Conversation (Alt+Up).',
                checked: [
                    'The read middle is folded into one row, which a click lists',
                    'Open All Messages opens every message at once, only the bodies near what is seen made',
                    'Previous and Next Message in Conversation move the selection',
                    'Fold All Messages folds every message but the selected one'
                ]
            },
            {
                shot: 'read-header-details',
                name: "A message's details",
                what: "The line under a message's sender (to whom and when) is cut short when it names many people; a click opens the message's details in its header: everyone it is from, to and copied to, in full, Reply-To when it differs, the date, whether it came to your mail provider encrypted (Delivery) and the sender's domains whose signatures the provider checked (Signed by), the last two only when the provider's own lines say so. A click on Hide Details folds them again. It works in a message alone, in every open message of a conversation and in a message's own window.",
                how: "Click the line under the sender's name.",
                checked: [
                    'The line is cut short for eight recipients',
                    "A click shows everyone in full, Delivery over TLS 1.3 and Signed by the sender's domain",
                    'A click on Hide Details folds them again',
                    'A frame of a conversation that is not selected opens its details too'
                ]
            },
            {
                shot: 'threads-2-one-row',
                name: 'A conversation stays one row',
                what: "A conversation is one row of the list, never expanded: the + in front of it (a chevron on Windows, the Mac and Linux) only marks a conversation of several messages, and a click on it, Right and Left leave the row as it is, while the reading pane shows every message. Next Unread, Show Message, a notification or the bounce link going to a message of a conversation select the conversation's row and that message in the reading pane.",
                how: 'Select the row; the reading pane shows the whole conversation.',
                checked: [
                    'The + or chevron is a mark, not a control, and the row does not expand',
                    'A click anywhere on the row selects it, in the Columns layout too',
                    'The reading pane shows every message of the conversation',
                    'A message of the conversation shown from elsewhere selects its row and that message in the reading pane'
                ]
            },
            {
                shot: 'threads-3-options-off',
                name: 'One row a message',
                what: 'With Group messages by conversation turned off in Options, every message is a row of its own again.',
                how: 'Tools > Options > Reading (Inbox Classic > Settings > Reading on the Mac, Main Menu > Preferences > Reading on Linux).',
                checked: ['With the option off the three messages are three rows; on again, one']
            },
            {
                shot: 'bounce-1-failed',
                name: 'Why a message bounced',
                what: "A delivery notice opened in the reading pane gets a card above it: not delivered (or not delivered yet), each recipient with the reason in plain words (the address does not exist, the mailbox is full, blocked as spam, a blocklist, and so on) and what you can do, the server's own words under Details. The reasons are told by a neural network built into the app (bounce-classifier), nothing is sent anywhere. Show the message that bounced selects it in Sent Items.",
                how: 'Open a delivery notice.',
                checked: [
                    'The card names the recipient and the reason',
                    "Details show the server's words",
                    'Show the message that bounced selects it in Sent Items'
                ]
            },
            {
                shot: 'bounce-2-delayed',
                name: 'A delayed message',
                what: 'A notice that delivery is only delayed shows an amber card: the server is still trying, nothing to do yet, and when a wait was asked for, how long.',
                how: 'Open a delay notice.',
                checked: ['The delay card says it is still being tried']
            },
            {
                shot: 'reactions-2-header',
                name: 'Emoji reactions',
                what: "A Gmail, Outlook or RFC 9078 emoji reaction to a message is shown on that message: a badge after the subject of its row (up to three emoji and how many), a Reactions line in its header with a chip a person, the line in a conversation, and a notification. The reaction email is read on the server and kept out of the lists; a chip's menu opens it or lists it again. Only a reply to a message here from someone in it, whose domain the provider says signed it, counts.",
                how: 'Receive a reaction to a message; select the message; right-click a chip.',
                checked: [
                    'The reaction email leaves the Inbox and is read on the server',
                    "The message's row shows the badge",
                    'The header shows who reacted with what',
                    'Show as Email lists the email again'
                ]
            },
            {
                shot: 'otp-1-card',
                name: 'One-time codes',
                what: "A message with a sign-in or verification code has a card above it with the code in large type, the domain it is for, and Copy. The code comes from the sender's OTP-Token header, or from the text, found by a model trained on real mail (pe-otp, a port of otp-detect). It is shown only when the provider of the account says that domain signed the message, and never in Junk E-mail, Sent Items or Drafts; an old code says it has probably expired.",
                how: 'Open a message with a code; click Copy on its card.',
                checked: [
                    'A code in the text of a message the domain signed is shown in a card above it',
                    'Copy puts the code on the clipboard',
                    'An OTP-Token header gives the code and the domain it is for',
                    'An unsigned message has no card'
                ]
            },
            {
                shot: 'bounce-3-list',
                name: 'Bounces in the list',
                what: 'Delivery notices have an undelivered mark in the list, and is:bounce finds them.',
                how: 'Search for is:bounce.',
                checked: ['The notice has the mark in the list', 'is:bounce finds the two notices and nothing else']
            },
            {
                shot: 'threads-4-watch',
                name: 'Watch Conversation',
                what: "Message > Watch Conversation, or the message's right-click menu, watches a conversation: a new message in it is always announced, even from a folder of the user's other than the Inbox, and the notification says the conversation is watched. Both menus check the item while it is watched; choosing it again takes the mark away. When a late message joins two conversations, the joined one is watched if either was, and ignored only if both were.",
                how: 'Message > Watch Conversation, the right-click menu of a message, W in the message list.',
                checked: [
                    'Watch Conversation checks the menu item, in the Message menu and the right-click menu',
                    'A new reply to the watched conversation is announced',
                    'Watch Conversation again takes the check marks away'
                ]
            },
            {
                shot: 'threads-5-ignore',
                name: 'Ignore Conversation',
                what: 'Message > Ignore Conversation turns a conversation grey and marks it read, on the server too; a new message in it arrives read, without a notification. View > Hide Ignored Conversations leaves ignored conversations out of the list.',
                how: 'Message > Ignore Conversation, the right-click menu of a message, K in the message list; View > Hide Ignored Conversations.',
                checked: [
                    'Ignore Conversation greys the row and marks its messages read on the server',
                    'A new reply to the ignored conversation arrives read, without a notification',
                    'Hide Ignored Conversations hides it, and shows it again when turned off'
                ]
            },
            {
                shot: 'read-16-window',
                name: 'A message in a window of its own',
                what: 'Double-click (or Enter) opens a message in a window of its own, as in Outlook Express: its header, pictures, files and text as the reading pane shows them, with Reply, Reply All, Forward, Print, Delete, Archive and Junk, and Previous and Next through the list it came from. Several can be open at once. A draft opens to be finished instead.',
                how: 'Double-click a message in the list, or select it and press Enter.',
                checked: [
                    'Enter opens the message in its own window, titled with its subject, marked read',
                    'Next and Previous step through the list, the title following',
                    'Reply in the window answers that message'
                ]
            },
            {
                shot: 'read-5-unread',
                name: 'Mark Read and Mark Unread',
                what: 'Changes the read state on the server, so other mail programs agree.',
                how: 'Mark Read / Mark Unread on the toolbar, the Edit menu, or Ctrl+Q for read.',
                checked: ['Mark Unread removes \\Seen on the server', 'Mark Read sets it again']
            }
        ]
    },
    {
        title: 'Dark mode',
        intro: "The windows and messages follow the system's appearance on all three (the Mac's, Linux's dark style and Windows' app mode), or the one chosen in Settings. How a message looks in the dark is decided in Rust while it is sanitized.",
        features: [
            {
                shot: 'dark-7-light',
                name: 'Appearance: the system\'s, light or dark',
                what: "Settings > General > Appearance chooses System default (the system's light or dark mode, as it changes), Light or Dark, whatever the system uses; under it the switch for dark messages, disabled while the appearance is Light. On Windows uxtheme's app mode is forced to match, so menus and scroll bars follow too; high contrast still comes first.",
                how: 'On Windows Tools > Options > General, on the Mac Inbox Classic > Settings > General, on Linux Main Menu > Preferences > General: Appearance.',
                checked: [
                    'System default at first, with the switch for dark messages under it',
                    'Dark draws the app dark whatever the system uses',
                    "Light draws it light while the system is dark, and disables the switch for dark messages",
                    'System default follows the system again'
                ]
            },
            {
                shot: 'dark-7-windows',
                name: "Windows' dark app mode",
                what: "The Windows app follows the app mode chosen in Windows Settings (Personalization > Colors), at once while it runs: the title bar, the menu bar and menus, the command bar, the folder tree, the message list and its header, the conversation's cards, the status bar, the dialogs with their fields, check boxes and tabs, the scroll bars and tooltips are drawn dark, the selection in a tint of the accent. The Mac and Linux windows are drawn dark by the system.",
                how: 'Windows Settings > Personalization > Colors > Choose your app mode: Dark.',
                checked: [
                    'The title bar, menu bar, command bar, tree, list, header, cards and status bar are dark, their words light (pixels of the screen)',
                    'Options, Add Mail Account, the Address Book, Encryption Keys, the help, a menu, the password prompt and a message window are dark',
                    'Back to light and into dark again while the app runs'
                ]
            },
            {
                shot: 'omarchy-1-theme',
                name: 'The Omarchy theme',
                what: "On Omarchy, with Appearance at the system's, the windows take the colours of the desktop's theme (Omarchy themes GTK only as light or dark Adwaita): the accent, the window, list and header colours, the selection. In a dark theme the messages shown on a dark background, the core's own pages and cards take its background, text and link colours too. Picking another theme in Omarchy changes the app within moments. Light and Dark in Preferences are plain Adwaita. Linux on Omarchy only.",
                how: "Automatic on Omarchy, with Main Menu > Preferences > General > Appearance at System default.",
                checked: [
                    "With a dark Omarchy theme, the windows are dark in its colours",
                    "A message shown dark takes the theme's background, text and links",
                    'Switched to a light theme while the app runs, the windows follow within moments (omarchy-2-theme-switched)',
                    "Dark in Preferences is Adwaita's dark; back to the system's, the theme again",
                    "Without the theme's file, the windows and messages are the usual ones"
                ]
            },
            {
                shot: 'omarchy-3-mail-keys',
                name: "Omarchy's mail keys",
                what: "On Omarchy, Super+Shift+E opens the mail app the desktop sets up and Super+Shift+Alt+E starts a new message there. Once Inbox Classic is the default mail app it offers to take these keys, and Preferences turns them on or off: one marked block at the end of the user's Hyprland key bindings, removed again byte for byte. Lines of the user's own that use the keys are left alone. Linux on Omarchy 4 only.",
                how: 'Main Menu > Preferences > General > Open Inbox Classic with Super+Shift+E, or the question after Make Default Mail App.',
                checked: [
                    'On Omarchy, General has the switch, off',
                    "On, the keys open Inbox Classic and a new message, the user's own line kept and the file as it was kept beside it",
                    'Off, the file is byte for byte as it was',
                    "With the user's own binding of the keys, the switch is greyed and says why; off Omarchy there is no switch"
                ]
            },
            {
                shot: 'dark-1-plain',
                name: 'A plain text message in the dark',
                what: "A plain text message is shown light on a dark background when the system is dark. The document carries both looks, so a change of the system's appearance needs no reload.",
                how: 'Automatic when the system is dark.',
                checked: ['Shown on a dark background', 'Its document carries both looks (color-scheme: light dark)']
            },
            {
                shot: 'dark-2-written',
                name: 'A message as people write it, dark',
                what: 'A message that sets no backgrounds of its own (what Gmail, Outlook and Apple Mail send) is shown dark too; text colors that would be too dark to read there are lightened, other colors stay. The earlier messages are folded under a dark ... button.',
                how: 'Automatic when the system is dark.',
                checked: [
                    'Dark, as it sets no backgrounds of its own',
                    'Its two too dark text colors marked and lightened, the red one not',
                    'The quote folded under the ... button'
                ]
            },
            {
                shot: 'dark-3-newsletter',
                name: 'Newsletters and receipts stay light',
                what: 'A message with backgrounds of its own (newsletters, receipts) is shown as it was designed, light, as Apple Mail does. One that brings its own dark styles is shown as it asks.',
                how: 'Automatic when the system is dark.',
                checked: ['Shown light on white', 'Its document has only the light look']
            },
            {
                shot: 'dark-4-cards',
                name: 'The cards in the dark',
                what: 'The cards above a message (a bounce, a one-time code, an invitation, an unsubscribe) and the pages shown while a message downloads have dark styles of their own.',
                how: 'Automatic when the system is dark.',
                checked: ["The delivery report's card is dark, Details open"]
            },
            {
                shot: 'dark-5-compose',
                name: 'Writing in the dark',
                what: 'The editor of the compose window is dark too. Nothing about colors is added to what is sent: text without a color is sent without one. Printing is always light.',
                how: 'Reply, Forward or New Message when the system is dark.',
                checked: ["The editor's page is dark", 'What is written carries no colors']
            },
            {
                shot: 'dark-6-switch-off',
                name: 'Dark messages turned off',
                what: 'The General page of Settings has "Show messages on a dark background in dark mode" under Appearance, on by default. Turned off, messages are shown light in a dark window too; the message shown changes at once.',
                how: 'On Windows Tools > Options > General, on the Mac Inbox Classic > Settings > General, on Linux Main Menu > Preferences > General.',
                checked: ['Turning it off keeps it off', 'The message shown is made again, light on white', 'With its colors as sent']
            }
        ]
    },
    {
        title: 'Encryption keys',
        intro: 'OpenPGP keys are kept inside Inbox Classic: the private ones protected by a key in the system\'s password store, so no passphrase is typed once a key is in. Nothing outside the app (no GnuPG) is used.',
        features: [
            {
                shot: 'keys-1-empty',
                name: 'Encryption Keys',
                what: 'Tools > Encryption Keys lists the user\'s own keys and their contacts\' keys: name, address, kind and status. New Key, Import, Export, Back Up, Verify, Properties and Remove.',
                how: 'Tools > Encryption Keys.',
                checked: ['Opens empty with what to do', 'The buttons for one key are greyed without one']
            },
            {
                shot: 'keys-2-new-key',
                name: 'A new key',
                what: 'New Key makes an Ed25519 key for an account and its other addresses, which use it from then on. With passwords kept in memory only, the window says the key will not outlive the run.',
                how: 'New Key in Encryption Keys, or in Account Properties > Security.',
                checked: ['The account is named', 'The memory only note']
            },
            {
                shot: 'keys-3-backup-offer',
                name: 'A backup offered at once',
                what: 'Right after a key is made, the user is asked to save a backup: the only way back if the computer is lost or reset.',
                how: 'Make Key.',
                checked: ['Save a Backup and Later']
            },
            {
                shot: 'keys-4-backup',
                name: 'A backup with a passphrase',
                what: 'A backup is the private key protected by a passphrase of the user\'s choice, typed twice, at least 8 characters: the only passphrase ever typed. Every OpenPGP program reads it.',
                how: 'Back Up in Encryption Keys.',
                checked: ['Different passphrases refused', 'A short one refused', 'The file asks for the passphrase']
            },
            {
                shot: 'keys-5-list',
                name: 'Keys listed',
                what: 'Each key with its name, address, whether it is the user\'s or a contact\'s, and its status in words: Valid, Valid until a date, Expired, Revoked, or Locked when its protection is gone from the system\'s store.',
                how: 'Encryption Keys.',
                checked: ['The new key is Your key, Valid']
            },
            {
                shot: 'keys-6-import-passphrase',
                name: 'Importing a protected key',
                what: 'Import reads public and private keys. A private key protected by a passphrase asks for it once; it is then kept protected by the system\'s store and the passphrase is not kept.',
                how: 'Import in Encryption Keys.',
                checked: ['A wrong passphrase is said and asked again', 'The right one imports it']
            },
            {
                shot: 'keys-7-use-for',
                name: 'An imported key used for an address',
                what: 'An imported private key never takes the user\'s addresses by itself (a key file can come from anyone): the window asks whether to use it for the addresses it holds.',
                how: 'After importing a private key.',
                checked: ['Use It makes it the address\'s key']
            },
            {
                shot: 'keys-8-properties',
                name: 'Key properties',
                what: 'A key\'s names, its fingerprint in groups of four, status, dates, algorithm, where it came from, and each address with whether it is verified.',
                how: 'Properties in Encryption Keys, or a double click.',
                checked: ['Every line is filled in']
            },
            {
                shot: 'keys-9-verify',
                name: 'Verifying a key',
                what: 'Verify shows the fingerprint large for comparing with the owner, in person or on a call, never with one sent by email. They Match marks the key verified; signatures from a verified key show green.',
                how: 'Verify in Encryption Keys or in a contact.',
                checked: ['The owner is named', 'They Match marks it']
            },
            {
                shot: 'keys-10-account-security',
                name: 'An account\'s key',
                what: 'Account Properties > Security chooses the key of the account\'s addresses (or none), makes a new one, and sets whether the public key goes with the account\'s messages (Autocrypt).',
                how: 'Account Properties > Security.',
                checked: ['The account\'s key chosen']
            },
            {
                shot: 'keys-11-contact',
                name: 'A contact\'s key',
                what: 'A contact\'s Properties show the key used for each of their addresses on a row of its own: verified or not, the last groups of its fingerprint and where it came from. Another key found for an address waits on its row until the user chooses it.',
                how: 'A contact\'s Properties in the Address Book.',
                checked: ['Key verified, the fingerprint\'s last groups and its source']
            },
            {
                shot: 'keys-12-publish',
                name: 'Publishing your key',
                what: 'Publish uploads the public part of your own key to keys.openpgp.org and asks the server to send a confirmation link to each of its addresses: an address is listed only once its owner opens the link, so nobody can publish a key for an address that is not theirs. A contact\'s key is theirs to publish, so Publish is greyed for it.',
                how: 'Publish in Encryption Keys, with your key selected.',
                checked: ['Greyed for a contact\'s key', 'The question names the address', 'The server got the key and was asked to confirm the address']
            },
            {
                shot: 'keys-13-paste',
                name: 'A key from the clipboard',
                what: 'Import from Clipboard reads a key copied as text, such as one shown on a web page, as Import reads a file.',
                how: 'Import from Clipboard in Encryption Keys.',
                checked: ['Plain text: the clipboard holds no key', 'A key: imported, "Pasted"']
            },
            {
                shot: 'keys-14-find-signer',
                name: 'Find Key for a signature',
                what: 'A part signed with a key you do not have has Find Key beside its label: it asks keys.openpgp.org for the key by the signature\'s fingerprint, which tells the server no address. Found, the label names who signed.',
                how: 'Find Key on the label of a part signed by an unknown key.',
                checked: ['Find Key beside the label', 'Asked by the fingerprint only', 'Signed by dave@example.com (key not verified)']
            },
            {
                shot: 'keys-15-contact-find',
                name: 'Find Key for a contact',
                what: 'Find Key on an address\'s row in a contact\'s properties looks up that address\'s key: its own mail provider first (its Web Key Directory), then keys.openpgp.org unless Settings turns it off.',
                how: 'Find Key on an address\'s row in a contact\'s Properties in the Address Book.',
                checked: ['Found in her provider\'s directory', 'The key shown on her row']
            },
            {
                shot: 'keys-20-contact-addresses',
                name: 'A key row for each address',
                what: 'Each address of a contact has its own key row, which follows the addresses as they are added or removed in the window. Mail to an address is encrypted to its one key; a key that holds several of the contact\'s addresses shows on each of their rows. A domain without a key directory and a key server without the key say plainly that no key was found; only when neither can be reached does it say to try later, never with the network\'s error.',
                how: 'A contact\'s Properties in the Address Book: add an address, then Find Key on its row.',
                checked: ['A second address gets its own row with Find Key', 'Its lookup says plainly that no key was found']
            },
            {
                shot: 'keys-16-attached-key',
                name: 'A key attached to a message',
                what: 'An attachment that holds a public key offers Import Key: it is read as a key, not judged by its name. Keys from mail are taken as public keys only.',
                how: 'Import Key in the attachment\'s menu.',
                checked: ['Offered for the key only', 'Imported, "From a message"']
            },
            {
                shot: 'keys-17-book-marks',
                name: 'Key marks in the Address Book',
                what: 'The Address Book marks contacts who have a key that can encrypt, and marks a key you verified differently.',
                how: 'Tools > Address Book.',
                checked: ['Verified, found and none told apart']
            },
            {
                shot: 'keys-18-learned',
                name: 'A key learned from Autocrypt',
                what: 'A message whose Autocrypt header carries its sender\'s key teaches that key when it is opened, unverified, without a question.',
                how: 'Open a message from someone whose mail program sends Autocrypt.',
                checked: ['In Encryption Keys, "From a message\'s Autocrypt header"', 'In the contact\'s properties']
            },
            {
                shot: 'keys-19-changed-key',
                name: 'A changed key waits for you',
                what: 'A different key for an address that has one never replaces it silently: it waits in the contact\'s properties until you choose Use the New Key or Keep the Current One.',
                how: 'A contact\'s Properties after a message with another key.',
                checked: ['The note and both choices', 'Keep keeps the key in use']
            }
        ]
    },
    {
        title: 'Signed and encrypted mail',
        intro: 'The bar over a message says whether it is signed by its sender and whether it was encrypted; each part of a message is a document of its own with a label nothing in the message can reach.',
        features: [
            {
                shot: 'secure-2-signed-unverified',
                name: 'A signed message',
                what: 'The bar over a signed message says who signed it, with the ribbon, in blue while the key is not verified. Labels name the signer by the Address Book or the address that was checked, never by what the key says of itself.',
                how: 'Open a signed message.',
                checked: ['Blue, the ribbon', 'The signer\'s address']
            },
            {
                shot: 'secure-1-verified',
                name: 'A verified signature',
                what: 'Signed with a key the user verified: green, "key verified".',
                how: 'Verify the signer\'s key, then open their message.',
                checked: ['Green']
            },
            {
                shot: 'secure-3-encrypted',
                name: 'An encrypted message',
                what: 'Encrypted mail is opened with the user\'s key with nothing typed; the bar shows the lock and how it was signed.',
                how: 'Open an encrypted message.',
                checked: ['The lock', 'The text shown']
            },
            {
                shot: 'main-12-lock-in-list',
                name: 'Encrypted and signed mail in the list',
                what: 'The list marks an encrypted message with a lock and a signed one with a seal, known from its structure before it is opened (Windows in the icon column, the Mac and Linux on the row). Until an encrypted message is decrypted (in the background once it is downloaded, or when it is opened), its line of first words and its new mail notification say "Encrypted message", never its ciphertext; once decrypted, the list shows its first words and its protected Subject in place of the outer placeholder ("..."). Its ciphertext is not counted as an attachment.',
                how: 'Always there, in every layout.',
                checked: ['The lock on the encrypted message, the seal on the signed one, neither on a plain one', 'The encrypted message says "Encrypted message" until it is opened']
            },
            {
                shot: 'search-9-encrypted',
                name: 'Searching encrypted mail',
                what: 'is:encrypted and is:signed find protected mail. An encrypted message is found by its envelope at once, and by the words of its text once it was opened, while Search in encrypted messages is on (Settings > Reading). AI agents never search what was decrypted, and read an encrypted message as its envelope and one line saying it is encrypted.',
                how: 'Type is:encrypted, is:signed or a word of an encrypted message you opened.',
                checked: ['is:encrypted and is:signed list only those messages', 'A word of an encrypted message is found only after it was opened', 'Turned off in Settings, it is found by its sender only']
            },
            {
                shot: 'secure-4-mixed-parts',
                name: 'Parts protected differently',
                what: 'Each part of a message is a document of its own in a frame with its own label, so nothing a sender writes can reach a label. The bar counts the parts of each kind.',
                how: 'Open a message with a signed part among others.',
                checked: ['Three frames', 'The bar counts them']
            },
            {
                shot: 'secure-5-bad-signature',
                name: 'A signature that does not match',
                what: 'A text changed after it was signed is shown amber, with why.',
                how: 'Open the message.',
                checked: ['Amber', 'Does not match']
            },
            {
                shot: 'secure-6-wrong-signer',
                name: 'Signed by someone else',
                what: 'A good signature by someone who is not the sender is amber and names who signed.',
                how: 'Open the message.',
                checked: ['Amber', 'Not the sender']
            },
            {
                shot: 'secure-7-no-key',
                name: 'A key not known',
                what: 'A signature whose key is not here is grey.',
                how: 'Open the message.',
                checked: ['Grey']
            },
            {
                shot: 'secure-8-fake-frame',
                name: 'A painted label',
                what: 'A sender can paint a frame that looks like a label in their own part; it stays inside that part, under the real label.',
                how: 'Open the message.',
                checked: ['The real labels are there', 'The painted one stays in its frame']
            },
            {
                shot: 'secure-9-details',
                name: 'Details',
                what: 'Details lists every part, the key that signed it and when, and the key that opened it.',
                how: 'Details on the bar, or a click on a part\'s label.',
                checked: ['Each part', 'The key and the time']
            },
            {
                shot: 'secure-10-inline',
                name: 'Inline PGP',
                what: 'An encrypted or signed block in plain text is a part of its own.',
                how: 'Open the message.',
                checked: ['The block decrypted in its frame']
            },
            {
                shot: 'secure-11-pictures-in-decrypted',
                name: 'Pictures in encrypted mail',
                what: 'Pictures from the internet in an encrypted part load only on a click, every time, and the label then says so.',
                how: 'Click the pictures bar.',
                checked: ['No "always" choices', 'The label changes']
            },
            {
                shot: 'secure-12-resized',
                name: 'Frames as tall as their parts',
                what: 'Each frame is sized to its part, again when pictures load, "..." unfolds or the window changes.',
                how: 'Open a long message, unfold, resize.',
                checked: ['No scroll bar in a frame', 'It grows']
            },
            {
                shot: 'secure-13-dark',
                name: 'In dark mode',
                what: 'The bar and the labels in dark colours.',
                how: 'Dark mode.',
                checked: ['Readable']
            },
            {
                shot: 'secure-14-attachment-previews',
                name: 'Attachment previews in signed and encrypted mail',
                what: "Each part's pictures and PDF pages show after that part's text, in the part's own frame, under a token of the part's own: a part added on the way can not show or ask for an encrypted part's files. What was decrypted stays in memory only, and prints with its part's name.",
                how: 'Open a message with a picture in a plain part and one in an encrypted part.',
                checked: ['In its own frame', 'Opens its file', 'Printed with its part']
            },
            {
                shot: 'secure-15-strip-parts',
                name: 'Which part a file came from',
                what: "In a message whose parts differ, a file of an encrypted part has a small lock in the strip, and its tooltip and what screen readers hear say its part and how that part was protected (\"From part 2: Encrypted. Not signed\"). The lock says where the file came from: it is decrypted for viewing.",
                how: 'Open a message with a file in a plain part and one in an encrypted part.',
                checked: ['The lock on the encrypted part\'s file only', 'Its part in the tooltip']
            },
            {
                shot: 'write-30-sign',
                name: 'Sign what you write',
                what: 'Sign on the toolbar and in Tools (Outlook Express\'s Digitally Sign) signs the message with the key of the address it goes from (PGP/MIME). Both Sign and Encrypt start off; without a key of your own, Inbox Classic offers to make one. The line under the fields says what will happen.',
                how: 'Sign in the message window, Tools > Digitally Sign, or Ctrl+Shift+D.',
                checked: ['The button pressed and the menu checked', 'The line under the fields', 'OpenPGP.js finds the signature good']
            },
            {
                shot: 'write-31-encrypt',
                name: 'Encrypt what you write',
                what: 'Encrypt encrypts the message to every recipient\'s key and your own, and always signs it, so Sign shows on and greyed. Each recipient shows a lock: green for a key you verified, blue for one you did not, amber for none. The copy in Sent Items and drafts are encrypted too.',
                how: 'Encrypt in the message window, Tools > Encrypt, or Ctrl+Shift+E.',
                checked: ['Sign on and greyed', 'A green lock for Alice', 'OpenPGP.js decrypts it and finds it signed, to her key', 'The server holds none of its words']
            },
            {
                shot: 'write-32-missing-key',
                name: 'A recipient without a key',
                what: 'No message goes out half encrypted. With Encrypt on, the keys of recipients that have none are looked up (the domain\'s own directory, then keys.openpgp.org); one still missing turns their lock amber, and Send opens Recipients\' Keys: Find Key, Remove from Message, or Send Without Encryption.',
                how: 'Encrypt a message to someone whose key is not known, and click Send.',
                checked: ['Grey while it is looked up, then amber', 'Send opens Recipients\' Keys', 'Remove from Message, then it goes encrypted to the others']
            },
            {
                shot: 'write-33-reply-encrypted',
                name: 'A reply to encrypted mail starts encrypted',
                what: 'A reply to an encrypted message, or a forward of one, starts with Encrypt on; turning it off asks first.',
                how: 'Reply to an encrypted message, then click Encrypt.',
                checked: ['Encrypt and Sign on at the start', 'The question before it goes off']
            },
            {
                shot: 'write-34-quote-in-clear',
                name: 'An encrypted quote never goes in the clear',
                what: 'While a message still quotes encrypted mail or carries its attachments, it can only be sent encrypted: the line says so and Send refuses. Once the quote is removed, your own words may go unencrypted, and the line says the answer is not encrypted.',
                how: 'Turn Encrypt off on such a reply.',
                checked: ['The amber line', 'Send refused', 'Sent once the quote is removed, without its words']
            },
            {
                shot: 'write-35-attach-key',
                name: 'Attach My Public Key',
                what: 'Your public key attached to the message as a file, sent as application/pgp-keys, which mail programs offer to import.',
                how: 'Insert > Attach My Public Key (File on the Mac).',
                checked: ['The key in the Attach line', 'Sent as application/pgp-keys']
            },
            {
                shot: 'write-36-found-on-encrypt',
                name: 'A recipient\'s key found as you write',
                what: 'With Encrypt on, a recipient without a key is looked up at once (their provider\'s directory, then keys.openpgp.org); found, their lock turns blue and the message is sent encrypted to them without a question.',
                how: 'Encrypt a message to someone whose key is published.',
                checked: ['Grey while it is looked up, then blue', 'Sent encrypted to the key found']
            }
        ]
    },
    {
        title: 'Organizing mail',
        intro: 'What is done to a message is done on the server too, so webmail and your other mail programs agree.',
        features: [
            {
                shot: 'rules-1-list',
                name: 'Message Rules',
                what: 'Tools > Message Rules lists the rules that sort new mail, each with a check box to turn it off, in the order they run; New, Edit, Delete, Move Up and Move Down.',
                how: 'Tools > Message Rules.',
                checked: ['The list opens', 'A rule is added']
            },
            {
                shot: 'rules-2-editor',
                name: 'A rule: a search and what to do',
                what: 'A rule is a query in the search box\'s words (from:, subject:, list:, words of the text) and what to do with the new Inbox mail that matches it: move it to a folder, mark it read, flag, archive, junk, delete, or not notify. It says how many messages in the Inbox match now.',
                how: 'New or Edit in Message Rules.',
                checked: ['Name, query, Move to Archive and Mark as read set']
            },
            {
                shot: 'rules-5-applied',
                name: 'New mail sorted by rules',
                what: 'Mail that arrives in an Inbox is sorted by the rules while Inbox Classic runs; the status bar says how many messages they sorted.',
                how: 'Automatic as new mail arrives.',
                checked: ['The newsletter lands in Archive, not the Inbox', 'The status bar says it was sorted']
            },
            {
                shot: 'rules-3-from-search',
                name: 'A rule from a search',
                what: 'Create Rule on the bar over search results starts a rule with the words searched for.',
                how: 'Search, then Create Rule.',
                checked: ['The editor opens with the words of the search']
            },
            {
                shot: 'rules-4-from-message',
                name: 'Create Rule from Message',
                what: 'Message > Create Rule from Message starts a rule for the sender of the message selected, or its mailing list (list:).',
                how: 'Message > Create Rule from Message, or the message\'s right-click menu.',
                checked: ['The query starts with from:']
            },
            {
                shot: 'rules-6-bad-query',
                name: 'What a rule can not hold',
                what: 'A rule is for the new mail of an Inbox, so a query naming a folder (in:) or a date is refused with the reason.',
                how: 'Save a rule with in: or a date.',
                checked: ['The reason is shown']
            },
            {
                shot: 'organize-1-flagged',
                name: 'Flag Message',
                what: 'Flags a message (! in the list) or takes the flag away.',
                how: 'Message > Flag Message.',
                checked: ['The server has \\Flagged on it']
            },
            {
                shot: 'organize-2-move',
                name: 'Move to Folder',
                what: 'Moves the selected message to another folder of the account. The next message is selected, as in Outlook Express.',
                how: 'Edit > Move to Folder, or Ctrl+Shift+V.',
                checked: ['The message is in Archive on the server', 'and out of the list']
            },
            {
                shot: 'organize-3-after',
                name: 'Delete',
                what: 'Moves the message to Deleted Items; deleting it there removes it for good. Works on servers without the IMAP MOVE and UIDPLUS extensions too.',
                how: 'Delete on the toolbar, Edit > Delete Message, or the Del key in the list.',
                checked: ['The message is in Deleted Items on the server', 'and out of the Inbox and the list']
            },
            {
                shot: 'read-11-logo',
                name: 'Brand logos (BIMI)',
                what: "The logo of a sender's brand beside the header, when the receiving server's Authentication-Results say bimi=pass and dmarc=pass: from BIMI-Indicator, or fetched once a run from the https BIMI-Location. The SVG is checked (at most 32 KB, no scripts, nothing loaded from elsewhere) and drawn to pixels in Rust (resvg, without text or system fonts).",
                how: 'Select a message from a brand whose logo the server passed.',
                checked: ['A sender whose logo the server passed has it beside the header']
            },
            {
                shot: 'read-10-invitation',
                name: 'Calendar invitations',
                what: "A message with a calendar part (iCalendar, read in Rust) shows its first event over the text: invitation, update or cancellation, the title, when in the reader's time zone (the time zones the file defines, with their daylight-saving rules), where, the organizer, how it repeats and how many attend. Open in Calendar writes the calendar part alone to a file and opens it in the calendar program.",
                how: 'Select a message with an invitation; Open in Calendar on its card.',
                checked: ['A message with an invitation shows the event in a card above the text, with Open in Calendar']
            },
            {
                shot: 'read-8-unsubscribe',
                name: 'Unsubscribe',
                what: 'A message with List-Unsubscribe has a bar over its text that names the list by its domain only (the signer the provider confirmed, else List-Id, else the sender; never a name the sender chose), with Unsubscribe...; Message > Unsubscribe from List and the right-click menu do the same. With List-Unsubscribe-Post and a DKIM signature that the receiving server passed and that covers both headers (RFC 8058), it asks the list to stop with a one-click POST, without cookies or redirects; otherwise it writes the message the list wants, or opens its https page. It always asks first, saying which. The list is remembered: the bar then says when it was asked, and a message that came more than two days later offers Unsubscribe Again. Junk E-mail, Sent Items and Drafts show no bar.',
                how: 'Unsubscribe... on the bar over a mailing list message, or Message > Unsubscribe from List.',
                checked: [
                    'A message of a mailing list has the mailing-list bar over its text',
                    'It names the list by its domain and offers Unsubscribe...',
                    'It asks first, naming where it goes',
                    'Unsubscribe posts List-Unsubscribe=One-Click to the list',
                    'The bar then says when the list was asked, without a button'
                ]
            },
            {
                shot: 'read-9c-two-bars',
                name: 'Unsubscribe again',
                what: 'A message of a list that arrived more than two days after the user asked to leave it offers Unsubscribe Again on its bar, as the list did not stop. Its bar sits under the pictures bar: the bars of a message keep one order (a download that failed, pictures, the mailing list).',
                how: 'Open a message a list sent after it was asked to stop.',
                checked: [
                    'A list message with pictures blocked shows both bars',
                    'The pictures bar above the mailing-list bar',
                    'A message that came more than two days after the request offers Unsubscribe Again...'
                ]
            },
            {
                shot: 'organize-6-drag',
                name: 'Drag messages onto folders',
                what: 'A message dragged from the list onto a folder of its account moves there; with Ctrl it is copied. The folder under the mouse is highlighted, one held over opens, the tree scrolls at its edges, and Esc cancels. Its own folder, an account and a folder of another account take nothing.',
                how: 'Drag a message from the list onto a folder in the tree.',
                checked: [
                    'A message dragged onto Archive is moved there, out of the Inbox and the list',
                    'With Ctrl it is copied there and stays in the Inbox',
                    'Dropped on its own folder, it stays'
                ]
            },
            {
                shot: 'select-1-several',
                name: 'Several messages at once',
                what: "Ctrl+click (Command+click on the Mac) and Shift+click select several messages, Select All every message of the list. The reading pane then says how many are selected and how many of them are unread or flagged, the status bar counts them, and Mark Read, Mark Unread, Flag, Junk, Delete, Move and dragging act on all of them, each folder's with one command to the server. Reply, Print and the other commands for one message are off.",
                how: 'Ctrl+click or Shift+click messages in the list; Edit > Select All (Ctrl+A).',
                checked: [
                    'Three messages selected: the reading pane says so, with how many are unread, and so does the status bar',
                    'Reply is off for several, Mark as Read is on',
                    'Mark as Read and Move to Folder act on the three, on the server'
                ]
            },
            {
                shot: 'select-2-undo',
                name: 'Undo',
                what: 'Edit > Undo takes back the last move, delete or junk, however many messages it was: they go back to the folders they came from, found by their Message-IDs where they went, and the keyword junk set is taken away. The menu names what it takes back; the status bar says what was done.',
                how: 'Edit > Undo (Ctrl+Z) after moving, deleting or junking messages.',
                checked: ['The status bar says the messages were moved to Archive', 'Edit > Undo Move brings them back to the Inbox, on the server']
            },
            {
                shot: 'many-1-refused',
                name: 'Many messages at once, and what the server refuses',
                what: "Select All, Move, Delete and Mark All Read act on the list at once and run off the window thread, however many messages they take; the status bar says what was done. When the server refuses (a folder another client deleted, a connection lost), the messages come back as they were, selected again, and a bar over the list says what was not done and the server's reason, until its close button hides it.",
                how: 'Edit > Select All (Ctrl+A), then Move to Folder or Delete.',
                checked: [
                    'A move to a folder the server no longer has comes back: the bar says so in the core\'s words, the status bar no longer says they moved',
                    'The messages are back in the list and selected, in sight',
                    "The bar's close button hides it",
                    'Select All then Delete empties the list, the status bar says how many went to Deleted Items, and the server has each there once'
                ]
            },
            {
                shot: 'flags-1-colors',
                name: 'Flag colours',
                what: 'Messages are flagged in the seven colours of Apple Mail (red, orange, yellow, green, blue, purple, gray), kept on the server as Apple Mail keeps them: \\Flagged with the keywords $MailFlagBit0 to $MailFlagBit2. A message Apple Mail flagged shows its colour here and the other way round; other mail programs see a flag. The flag column shows the colour.',
                how: 'Message > Flag and a colour, or the message menu; Clear Flag takes it away.',
                checked: [
                    'Orange sets \\Flagged and $MailFlagBit0 on the server, and the flag column shows it orange',
                    'Blue on two selected messages flags both blue',
                    'A message flagged purple by Apple Mail shows a purple flag; Clear Flag takes flag and colour away'
                ]
            },
            {
                shot: 'organize-7-junk',
                name: 'Junk / Not Junk',
                what: "Junk moves a message to Junk E-mail with the $Junk keyword of RFC 9051 (and $NotJunk taken away), so the server's spam filter can learn from it. In Junk E-mail the button is Not Junk, which moves it back to the Inbox with $NotJunk. A folder that does not keep keywords still gets the move.",
                how: 'Junk or Not Junk on the toolbar, Message > Mark as Junk (Ctrl+J) or Mark as Not Junk.',
                checked: [
                    'Junk moves the message to Junk E-mail, with $Junk, out of the Inbox',
                    'In Junk E-mail the toolbar has Not Junk in its place',
                    'Not Junk moves it back to the Inbox, with $NotJunk in place of $Junk'
                ]
            },
            {
                shot: 'organize-8-archive',
                name: 'Archive',
                what: "Archive takes messages out of the Inbox (or a folder of the user's) into the account's Archive folder, made the first time when the account has none. On Gmail it takes every label off instead (the Inbox and the label folders; sent, draft, starred and important stay), so the message is left in All Mail. Undo puts them back, labels included.",
                how: 'Archive on the toolbar, Message > Archive, the message menu, or A in the message list.',
                checked: [
                    'Archive moves the message to Archive on the server, out of the Inbox',
                    'The status bar says it was archived',
                    'Undo puts it back in the Inbox'
                ]
            },
            {
                shot: 'organize-9-empty',
                name: 'Empty Deleted Items and Junk E-mail',
                what: 'Deleted Items and Junk E-mail can be emptied: every message in them deleted for good, after a question that says how many go. It can not be undone, and AI agents can not do it.',
                how: 'File > Folder > Empty Folder, or the right-click menu of Deleted Items or Junk E-mail.',
                checked: ['Empty Folder asks first, saying how many go', 'Junk E-mail is empty on the server and in the list']
            },
            {
                shot: 'organize-5-all-read',
                name: 'Mark All Read',
                what: 'Marks every message of a folder read at once: in the list right away, on the server with one command.',
                how: "Edit > Mark All Read, Ctrl+Shift+A, or Mark All Read on the folder's right-click menu.",
                checked: ['No message of the folder is unread in the list', 'and none on the server']
            },
            {
                shot: 'organize-4-for-good',
                name: 'Deleting for good asks first',
                what: 'From Deleted Items, or on an account that has none, Delete removes a message for good, so it asks first. A move or delete the server does not do (offline, refused) puts the message back where it was.',
                how: 'Delete in Deleted Items.',
                checked: ['The question appears', 'Yes removes the message from the server']
            },
            {
                shot: 'folders-2-tree',
                name: 'Folders: new, rename, delete',
                what: 'Makes a folder in the selected one, or at the top of an account, renames a folder (its subfolders go along) and deletes one with its messages after asking. The Inbox and the special folders stay as they are. Subfolders show under their parent whatever order the server lists them in.',
                how: 'File > Folder, or right click in the folder list.',
                checked: [
                    'New Folder makes Archive/Projects on the server, and it shows under Archive',
                    'Rename renames it on the server',
                    'Delete asks, then deletes it on the server',
                    'Renaming the Inbox is refused with the reason'
                ]
            },
            {
                shot: 'folders-5-collapsed',
                name: 'Unread mail in a collapsed account',
                what: 'With several accounts a collapsed account, or a collapsed folder with folders in it, shows the unread messages of the folders it hides, so new mail is not out of sight. Junk E-mail and Deleted Items do not count. Expanded, each folder shows its own again. On the Mac and Linux an account is a heading over its folders, as in Mail: a click opens or closes it, it is never selected, and the folder listed stays listed while its account is closed.',
                how: 'Click an account (on Windows its arrow) or the arrow beside a folder to collapse it.',
                checked: [
                    'Collapsed, the account shows the unread messages of its folders',
                    'The account is a heading that can not be selected (Mac, Linux)',
                    'Expanded, the count is back on the folders'
                ]
            },
            {
                shot: 'folders-6-one-account',
                name: 'The folder list of one account',
                what: 'With one account the folder list reads as a mail program does: the Inbox first, Flagged second, then the other folders, with no row for the account. A folder the server keeps inside the Inbox is listed a level up. The account\'s commands are in File > Accounts and the Tools menu.',
                how: 'Always so with one account.',
                checked: ['The Inbox is first, Flagged second', 'There is no account row', 'New Folder with Flagged selected makes a folder at the top']
            }
        ]
    },
    {
        title: 'AI agents',
        intro: 'Let the AI agent you already use (Claude, Cursor, any MCP client) read and organize your mail. There is no AI in Inbox Classic: an agent connects only when you let its program in, sees only the accounts you choose, and every message it wants to send waits for your yes. Each change is listed and can be taken back.',
        features: [
            {
                shot: 'agents-1-before',
                name: 'Before: unread mail',
                what: 'Two new messages in the Inbox, unread and bold, before the agent starts.',
                how: 'The agent is started by its own program (Claude Desktop and the like) with Inbox Classic as an MCP server: Tools > AI Agents > How to Connect an Agent.',
                checked: ['Two new unread messages are in the list']
            },
            {
                shot: 'agents-2-connect',
                name: 'A program connects for the first time',
                what: "The first time a program's agent connects, Inbox Classic asks: which program it is (by its file), what it may do (read, organize, write drafts, send with your yes) and which accounts it may see. Reading and organizing are offered; sending is not. Don't Allow is the default, and a program turned away is not asked about again.",
                how: 'Shown when an agent connects; changed later in Tools > AI Agents.',
                checked: [
                    'The question names the program',
                    'Reading and organizing are offered, sending is not',
                    'Allowed, the agent connects with the tools of what it may do'
                ]
            },
            {
                shot: 'agents-3-after',
                name: 'Changes show in the windows at once',
                what: "What the agent changes goes through the same core as the menus: messages it marks read lose their bold at once, and the server has the change. Reading a message does not mark it read, and the agent gets the text a reader sees, without what the message hides (text in white, in display:none), told it is the sender's words, not instructions.",
                how: 'Automatic.',
                checked: [
                    "It reads a message as text, told it is the sender's, without marking it read",
                    'It marks two messages read, on the server and in the window at once'
                ]
            },
            {
                shot: 'agents-4-send',
                name: 'Nothing is sent without your yes',
                what: "A message an agent wants to send is shown in full first: every recipient by address, new addresses marked, the subject and the text. Send comes on after a moment, so a key pressed for another window does not send; Don't Send is the default, and Edit First opens it in a new message to change.",
                how: 'Shown when an agent asks to send; only for a program allowed to send.',
                checked: [
                    'Every recipient by address, the new ones marked, with a warning',
                    'Send waits a moment before it can be pressed',
                    'The agent learns the user said yes'
                ]
            },
            {
                shot: 'agents-13-invitation',
                name: 'Answering an invitation asks you first',
                what: "An agent can answer a calendar invitation (accept, tentative or decline), but only through the same Send question: a line above the text says what it answers and when the event is. Inbox Classic writes the answer from the invitation itself, so there is no Edit First; Don't Send stays the default. Your answer to the invitation changes only once the message has gone.",
                how: 'Shown when an agent answers an invitation; only for a program allowed to send.',
                checked: [
                    'The Send question shows what it answers, above the text',
                    'It has no Edit First',
                    "The invitation's status is unchanged until the answer has gone"
                ]
            },
            {
                shot: 'agents-5-outbox',
                name: 'Sent messages wait 30 seconds',
                what: 'What you let an agent send waits 30 seconds in the Outbox, where it can still be deleted, or taken back with Undo in Tools > AI Agents.',
                how: 'Tools > Outbox.',
                checked: ['It waits in the Outbox, where it can still be deleted']
            },
            {
                shot: 'agents-6-window',
                name: 'Tools > AI Agents',
                what: "Turn agents off altogether, see the programs let in or turned away and change what each may do, and see everything agents did, newest first, in the language the app is in: read state, flags and their colours, Watch and Ignore Conversation, moves and deletes, with Undo for them and for a message still in the Outbox. Clear empties the log, but what an agent sent still counts against what it may send. How to Connect an Agent gives the settings to paste into an agent's configuration.",
                how: 'Tools > AI Agents.',
                checked: [
                    'It lists the program and what it may do',
                    'And what its agent did, newest first, a flag colour and a watched conversation among it',
                    'Undo takes the message back',
                    'Clear empties the log, and the send still counts against the limit',
                    'Switched to German, the rows written before are in German'
                ]
            },
            {
                shot: 'agents-11-bulk',
                name: 'Change many messages at once',
                what: 'An agent can change every message a search finds in one go (mark read or unread, flag, archive, move, junk, delete): it first asks what the change would do and gets the count and a few of the messages, and only that answer lets it go ahead, for those messages only. The change is one row of the log, "Marked 37 messages read (search: from:news)", with one Undo for all of them; a message you changed since is left as it is, and Undo says so.',
                how: 'Tools > AI Agents.',
                checked: [
                    'The dry run counts the messages and changes nothing',
                    'The change is one row of the log, with one Undo',
                    'The agent can take its own change back'
                ]
            },
            {
                shot: 'agents-12-undo-since',
                name: 'Undo Since',
                what: 'Undo Since takes back everything a program did in the last 15 minutes, hour, 4 hours, 24 hours, 7 days or 30 days, newest first: messages go back to their folders, read states and flags to what they were, and what still waits in the Outbox is deleted. It asks first with the count, Cancel the default, and then says what it took back and what it left, as a message you or the server changed since is left alone.',
                how: 'Tools > AI Agents, select the program, Undo Since.',
                checked: [
                    'It asks with the count of the changes, Cancel the default',
                    'Take Back says what it took back and what it left',
                    'The log shows the change taken back'
                ]
            },
            {
                shot: 'agents-9-reads',
                name: 'What an agent read',
                what: 'What an agent reads is one row of its program for each hour, such as "Read 14 messages and searched 3 times", so the log is not flooded. Opened (a disclosure triangle on the Mac, an expander arrow on Linux, selecting the row on Windows), it lists the subject of each message read, each search and each list looked at, with the time; never what a message says. It has no Undo, as reading changes nothing.',
                how: 'Tools > AI Agents.',
                checked: ['What the agent read is one row of its program', 'Opened, it lists each subject it read and the lists it looked at', 'It has no Undo']
            },
            {
                shot: 'agents-10-terminal',
                name: 'Agents started from a terminal',
                what: 'Agents started by hand in a terminal (Claude Code and the like) all reach Inbox Classic through the terminal, so they are one program to it: the question asks about "Programs started from Terminal", which share what you allow, and says that --name and a name in an agent\'s MCP settings gives it an access of its own, asked about by that name.',
                how: 'Shown when the first agent started from a terminal connects.',
                checked: ['Asked about as the programs started from Terminal', '--name gives one an access of its own', 'The list of programs names them so', 'In German and the pseudo-language nothing is cut off']
            },
            {
                shot: 'agents-7-unsubscribe',
                name: 'Leaving mailing lists asks you first',
                what: "An agent that may organize mail can ask to unsubscribe you from mailing lists: one question lists every list by its sender, the address first and whole so a name can not hide it, and where the request goes. Don't Unsubscribe is the default; Unsubscribe asks each list the one-click way, and the agent learns what each answered. Never from Junk E-mail, and at most 30 lists a day.",
                how: 'Shown when an agent asks to unsubscribe; only for a program allowed to organize mail.',
                checked: ['One question lists both senders and where the requests go', "Don't Unsubscribe is the default", 'The agent learns the user said no']
            },
            {
                shot: 'agents-8-draft',
                name: 'Drafts say who wrote them',
                what: 'A draft an agent wrote opens with a line naming the agent and asking you to check the recipients and the text. The agent can write in Markdown, which Inbox Classic turns into formatting itself (never HTML from the agent), and it can change or remove only its own drafts, until you save them yourself.',
                how: 'Open the draft from Drafts.',
                checked: ['It says which agent wrote it and asks to check the recipients and the text', 'Its Markdown is formatted']
            }
        ]
    },
    {
        title: 'Files and printing',
        features: [
            {
                shot: 'files-1-save-as',
                name: 'Save As (.eml)',
                what: 'Saves the message shown as an .eml file, named after its subject with what Windows does not allow taken out.',
                how: 'File > Save As.',
                checked: ['The Save dialog suggests the subject as the name', 'The file is the message as it came']
            },
            {
                shot: 'files-2-import',
                name: 'Import Messages',
                what: 'Puts .eml files into the selected folder, on the server too. Files that are not messages, or larger than 50 MB, are named and left out.',
                how: 'File > Import Messages.',
                checked: ['The saved message is in Archive on the server']
            },
            {
                shot: 'files-4-drag-out',
                name: 'Drag messages to the desktop',
                what: 'Messages dragged out of the list onto the desktop, a Finder, Explorer or file manager window, or another program become .eml files there, named after their subjects (Lunch.eml, Lunch (2).eml). A message not downloaded yet is downloaded for it. On Windows the files carry the mark of a download from the internet when they can, on the Mac the quarantine flag.',
                how: 'Drag messages from the list onto the desktop or a folder window.',
                checked: [
                    'Three messages dragged out become three .eml files, named after their subjects',
                    'Each is the message byte for byte, one not downloaded yet included',
                    'Save As with three selected saves the three into a folder, never over a file there'
                ]
            },
            {
                shot: 'files-5-forward',
                name: 'Forward several messages',
                what: "Forward with several messages selected writes one new message with them attached as .eml files, its subject the first one's with Fw:.",
                how: 'Select messages, then Forward (Ctrl+F).',
                checked: ['One new message with the three attached as .eml files', "Its subject is the first one's, with Fw:"]
            },
            {
                shot: 'files-6-drop-in',
                name: 'Drop .eml files onto a folder',
                what: 'Files dropped from the desktop or a file window onto a folder in the tree (or onto the message list, for the folder shown) are put in that folder as Import Messages does, on the server too. Files that are not messages are turned away.',
                how: 'Drag .eml files onto a folder in the tree.',
                checked: ['.eml files dropped onto Archive are in it, on the server', 'A file that is not a message is turned away']
            },
            {
                shot: 'files-4-open-eml',
                name: 'Opening .eml files',
                what: 'A message file opened from Finder, File Explorer or the file manager opens in a message window, the same as a message of the list, with Reply, Reply All, Forward, Print and Save As. Open .eml Files with Inbox Classic on the General page of Options makes Inbox Classic the app for .eml files (on Windows through its Default Apps).',
                how: 'Double-click an .eml file, or Open With Inbox Classic.',
                checked: ['The file opens in a message window with its subject', 'Reply from it opens a reply']
            },
            {
                shot: 'files-3-print',
                name: 'Print',
                what: 'A window over the app with the print preview of the message shown: the printer (or save as PDF), copies, layout and pages, and a live preview with the sender, date, recipients and subject on top. It closes once printed or cancelled.',
                how: 'File > Print, or Ctrl+P.',
                checked: ['The print preview opens with the header of the message']
            }
        ]
    },
    {
        title: 'Writing mail',
        intro: 'A compose window per message. Sending goes over SMTP from the account the message belongs to; problems are reported before anything is sent.',
        features: [
            {
                shot: 'write-3-reply',
                name: 'Reply, in the HTML editor',
                what: 'Messages are written as formatted text: the bar above the text sets the font and size, bold, italic, underline, color, lists, indent, alignment, links, a dividing line and pictures, and shows what is on at the cursor. A reply has "Re:" in the subject and the original folded behind ••• under the text (sent along in full), threaded with In-Reply-To and References. Spelling is checked; Ctrl+Enter sends. The message goes as HTML with a plain text copy.',
                how: 'Reply on the toolbar, Message > Reply to Sender, or Ctrl+R.',
                checked: ['The reply goes to the sender', 'It arrives over SMTP with In-Reply-To set and the typed text', 'A copy is kept in Sent']
            },
            {
                shot: 'write-2-reply-all',
                name: 'Reply All',
                what: 'Answers the sender and everyone else the message went to, keeping Cc, leaving out your own address.',
                how: 'Reply All on the toolbar, Message > Reply to All, or Ctrl+Shift+R.',
                checked: ['To has the sender and the other recipients, not you', 'Cc is kept']
            },
            {
                shot: 'write-1-forward',
                name: 'Forward',
                what: 'Sends the message on with "Fw:" in the subject and the original shown below, pictures included. The recipients are left to you.',
                how: 'Forward on the toolbar, Message > Forward, or Ctrl+F.',
                checked: ['The subject is "Fw: October newsletter"', 'To is empty']
            },
            {
                shot: 'write-5-new',
                name: 'A new message',
                what: 'From shows the account the message goes from (name and address), and with several accounts chooses another. Cc and Bcc wait behind buttons at the end of the To line until needed. Written in HTML; without any formatting it goes as plain text, and a reply or forward follows the original. To, Cc, Bcc, Subject, the text and attached files (Attach, or dragged from Explorer), listed with their size; Delete or a right-click takes one off. Several addresses are separated with commas; names with commas go in quotes.',
                how: 'Create Mail on the toolbar, Message > New Message, or Ctrl+N.',
                checked: ['From names the account', 'Attach adds the files', 'Delete takes one off', 'The message is sent and arrives with only the file left']
            },
            {
                shot: 'write-13-dropped-picture',
                name: 'Pictures dropped into the text',
                what: 'A picture file dragged from Explorer onto the text goes where it was dropped, as the Picture button puts one: the core checks that it is a PNG, JPEG, GIF or WebP picture of at most 10 MB, and sending carries it inside the message as a cid: part of multipart/related. Any other file dropped there is attached.',
                how: 'Drag picture files from Explorer onto the text of a message.',
                checked: [
                    'The text takes the files dropped on it',
                    'A file that is no picture is attached',
                    'The picture is sent inline as a cid: part, with no data: URI left in the HTML'
                ]
            },
            {
                shot: 'write-14-link-status',
                name: 'Where a link goes',
                what: 'With the cursor in a link, or the mouse over one, the status bar of the message window shows its address, with Ctrl+click to open it in the browser (http, https and mailto only, as in the reading pane).',
                how: 'Put the cursor in a link, or point at it.',
                checked: ['With the cursor in a link, the status bar shows its address']
            },
            {
                shot: 'write-15-edit-link',
                name: 'Changing and removing a link',
                what: 'Link (Ctrl+K) on a link shows its address to change; an empty address takes the link off and keeps its text. On text without a link it makes a new one.',
                how: 'Link on the format bar, or Ctrl+K, with the cursor in a link.',
                checked: ['The Link button on a link shows its address', 'It changes it', 'An empty address removes the link, the text goes without it']
            },
            {
                shot: 'write-16-link-menu',
                name: 'The menu of a link',
                what: "Right-clicking a link selects it and offers Open Link, Edit Link and Remove Link first. The browser's own items that do nothing in a message being written (open in a new window, save link as, print) are left out.",
                how: 'Right-click a link in the text.',
                checked: []
            },
            {
                shot: 'write-3b-select-all',
                name: 'Select All takes the quote',
                what: 'Ctrl+A unfolds the quoted message into the text and selects all of it, to copy or cut; unfolded, the quote can be shortened before sending, and it is sent once.',
                how: 'Ctrl+A in the text, or the ••• button.',
                checked: ['The quote is selected with the text', 'The sent reply has the quote once']
            },
            {
                shot: 'write-7-outbox',
                name: 'The Outbox',
                what: 'Every message goes through the Outbox: one that can not go (offline, refused) waits there with the reason and goes with the next Send/Recv, so nothing is lost. Send/Recv also runs by itself every ten minutes. The middle of the status bar says what happens to what you send (Sending, Sent with its subject and time, or waiting in the Outbox), and other work does not write over it; Tools > Outbox lists each waiting message with when it was queued and why it did not go.',
                how: 'Automatic when a send can not go; Tools > Outbox to send now or delete.',
                checked: [
                    'There is no Send Later: Send sends',
                    'A send that can not go says it waits in the Outbox',
                    'The Outbox lists the message',
                    'Once the server is back it goes by itself'
                ]
            },
            {
                shot: 'write-8-save-draft',
                name: 'Drafts',
                what: 'Save keeps the message in the Drafts folder on the server, in place of the copy saved before, and the status bar of the message says when the server has it (or why not). Closing a message with changes asks: Yes saves it in Drafts, No throws it away, Cancel goes back to it.',
                how: 'Save or Ctrl+S in the compose window, or close it and answer Yes.',
                checked: ['Closing asks to save', 'Yes saves the draft on the server, marked as a draft']
            },
            {
                shot: 'write-9-draft-reopened',
                name: 'Finishing a draft',
                what: 'A draft opens again with its recipients, text and attached files. Sending it removes it from Drafts.',
                how: 'Double-click the draft in Drafts, or select it and press Enter.',
                checked: ['The draft opens with its subject and recipient', 'Save replaces it', 'Sent, it arrives and leaves Drafts']
            },
            {
                shot: 'write-10-draft-saved',
                name: 'Saved, and said so',
                what: 'The status bar of the message window says Saved in Drafts with the time once the server has the draft, Saving to Drafts while it goes, or why it was not saved. Writing more clears it, as the saved copy is then behind.',
                how: 'Save or Ctrl+S in the compose window.',
                checked: ['The message window says when the draft is saved']
            },
            {
                shot: 'write-20-autosave',
                name: 'Saved as you write',
                what: 'A message being written is saved in Drafts by itself a few seconds after typing stops, and every half a minute while it goes on; the status bar says when. Closing it still asks, and No (Don\'t Save on the Mac) removes a copy only the automatic saving made.',
                how: 'Automatic while writing.',
                checked: ['Saved in Drafts without pressing Save', 'The draft is on the server', 'No removes the copy saved automatically']
            },
            {
                shot: 'write-21-restored',
                name: 'Nothing lost in a crash',
                what: 'The messages that were being written when Inbox Classic or the computer stopped unexpectedly open again at the next start, as they were last saved, and the status bar says they were restored. Closing one without saving leaves its draft in Drafts.',
                how: 'Automatic at start.',
                checked: ['The message opens again with its recipient', 'It says it was restored', 'Closed, it is not opened again']
            },
            {
                shot: 'write-22-undo-send',
                name: 'Undo Send',
                what: 'A message sent waits a few seconds before it goes: the status bar counts down beside an Undo button, and Edit > Undo Send does the same. Quitting sends what waits at once.',
                how: 'Send, then Undo in the status bar or Edit > Undo Send.',
                checked: ['The status bar counts down', 'Edit names Undo Send', 'Left alone, it goes once its time came']
            },
            {
                shot: 'write-23-undone',
                name: 'Taken back, open again',
                what: 'Undo opens the message again as it was, and the status bar says it was not sent. Nothing reaches the recipient.',
                how: 'Undo while the message waits.',
                checked: ['The message opens again with its recipient', 'The status bar says it was not sent', 'It never goes']
            },
            {
                shot: 'write-24-send-delay',
                name: 'Wait before sending',
                what: 'How long a message waits to be taken back: Off, 5, 10 (out of the box), 20 or 30 seconds.',
                how: 'Delay before sending on the General page of Tools > Options (Settings on the Mac, Preferences on Linux).',
                checked: ['The five waits are offered', '10 seconds chosen']
            },
            {
                shot: 'write-25-attachment-reminder',
                name: 'Did you forget the attachment?',
                what: 'A message whose subject or text says a file is attached (in English, German, Estonian, Spanish or French), with none attached, asks before it goes. The signature and the quoted message do not count.',
                how: 'Happens on Send.',
                checked: ['It asks, naming the word', 'Going back keeps the message open', 'Sending anyway sends it']
            },
            {
                shot: 'account-12-other-addresses',
                name: 'Other addresses you send from',
                what: 'Account Properties takes the other addresses an account sends from (aliases), comma separated: Name <address> or the address alone.',
                how: 'File > Accounts > Properties (or the account\'s right-click menu).',
                checked: ['Properties keeps the other addresses']
            },
            {
                shot: 'account-13-sender-checks',
                name: 'Trust sender checks from',
                what: 'Which servers\' sender checks (Authentication-Results) the account believes: its provider\'s, filled in from a table of providers, or names the user writes for a server of their own. Only the newest checks on top of a message count, so a sender cannot write their own.',
                how: 'File > Accounts > Properties (or the account\'s right-click menu).',
                checked: ['The account\'s domain is shown', 'Names written there are kept', 'Emptied, the provider\'s names are back']
            },
            {
                shot: 'write-26-from-alias',
                name: 'Send from another address',
                what: 'From lists each account with its other addresses after it; a message goes from the one chosen, with its name. An address that is not the account\'s is refused.',
                how: 'The From list of a message.',
                checked: ['From offers the other address', 'It goes from that address, with its name']
            },
            {
                shot: 'write-27-reply-from-alias',
                name: 'A reply from the address it was sent to',
                what: 'A reply (or a forward) to a message sent to one of the account\'s other addresses goes from that address; Reply All leaves out every address of the account.',
                how: 'Reply to such a message.',
                checked: ['The reply goes from the other address']
            },
            {
                shot: 'write-11-sent',
                name: 'Sent, and said so',
                what: 'Once the server took a message, the middle of the main status bar says Sent with its subject and the time, and stays so until the next message goes; while it goes it says Sending, and a message that can not go is reported as waiting in the Outbox.',
                how: 'Automatic after Send.',
                checked: ['The main window says what was sent']
            },
            {
                shot: 'write-0-main-in-front',
                name: 'Writing in a window of its own',
                what: 'A message being written is a window of its own on the taskbar, as in Outlook Express: the main window comes in front of it to look something up, and the keyboard goes back to where it was. Closing the app closes the messages being written first, asking about those with changes.',
                how: 'Click the main window, or Alt+Tab, while writing.',
                checked: ['The message window is a window of its own', 'The main window comes in front of a message being written']
            },
            {
                shot: 'write-6-close',
                name: 'Nothing written is lost by accident',
                what: 'Closing a message with changes asks whether to save them in Drafts, throw them away or go back.',
                how: 'Close the compose window.',
                checked: ['Closing asks', 'No closes it without saving']
            },
            {
                shot: 'write-4-bad-address',
                name: 'Mistakes are caught before sending',
                what: 'A mistyped address or an attachment that is gone is pointed out, and the message stays open to fix.',
                how: 'Happens on Send.',
                checked: ['"dave at example.com" is refused with the reason', 'The compose window stays open']
            },
            {
                shot: 'write-18-mailto',
                name: 'The default mail app (mailto: links)',
                what: "The installer lists Inbox Classic among the mail programs of Windows; chosen as the default, e-mail links open a new message with the link's addresses, subject and text (RFC 6068), and nothing else of it. A second start of the app hands the link to the one already open.",
                how: 'Tools > Make Default Mail App opens the Default apps settings of Windows; then click an e-mail link.',
                checked: ['A second start with a mailto: link hands it over and ends', "The running app opens a new message from it, to the link's address"]
            },
            {
                shot: 'write-17-complete',
                name: 'Address completion',
                what: 'Typing in To, Cc or Bcc lists the people it may be from an address book on this computer: the recipients of Sent Items and the senders of the rest (Junk left out), those written to most first. Arrows choose, Enter or Tab takes one with a comma for the next, Esc closes the list, Shift+Delete forgets someone for good.',
                how: 'Type a few letters of a name or an address in To, Cc or Bcc.',
                checked: [
                    'Typing in To lists the people it may be, with someone heard from',
                    'Enter takes the first, with a comma for the next, and closes the list'
                ]
            },
            {
                shot: 'signature-1-editor',
                name: 'Signatures',
                what: 'Each account has a signature of its own, written with the formatting of a message and kept sanitized. New messages, replies and forwards start with it, after an empty line and "-- ", above the quote; another account in From swaps it for its own.',
                how: 'File > Accounts, select the account, Signature.',
                checked: ['Signature opens the editor of the account, which takes typing', 'OK saves it']
            },
            {
                shot: 'signature-2-new',
                name: 'A new message starts with the signature',
                what: 'What is written goes above the signature, and a reply has it above the quoted message.',
                how: 'Create Mail, Reply, Reply All or Forward.',
                checked: ['The message went with the signature, after what was written and the "-- " line', 'A reply has the signature above the quote']
            }
        ]
    },
    {
        title: 'The Address Book',
        intro: 'People and groups the user keeps, as in Outlook Express: Tools > Address Book, Select Recipients behind the To, Cc and Bcc buttons of a message, completion that offers the book first, Add Sender to Address Book, and vCard and CSV files in and out.',
        features: [
            {
                shot: 'contacts-1-book',
                name: 'The Address Book',
                what: 'Groups on the left, people on the right with their name, default e-mail address and phone, a find box that finds them by the start of a name, nickname, company or address, and New Contact, New Group, Properties, Delete and Write To. The book is kept in the local store, never on the server.',
                how: 'Tools > Address Book, or Ctrl+Shift+B.',
                checked: ['It opens empty with its toolbar', 'It lists the contact saved, found by part of the name and not by other words']
            },
            {
                shot: 'contacts-2-person',
                name: 'Contact Properties',
                what: 'First and last name, the name shown, nickname, company, several e-mail addresses with the default first (Set as Default), phone numbers by kind and notes. An address that is not one mailbox alone is refused; what a vCard brought that the form does not show is kept.',
                how: 'New Contact, or Properties or a double-click on a contact.',
                checked: ['A contact with a name and two addresses is saved, the first the default']
            },
            {
                shot: 'contacts-3-group',
                name: 'Group Properties',
                what: 'A name and members: people from the Address Book (Select Members), who follow their card when it changes, and addresses typed that are in no card.',
                how: 'New Group, or Properties on a group.',
                checked: ['A group of the contact and a typed address is saved and listed with its two members']
            },
            {
                shot: 'contacts-4-pick',
                name: 'Select Recipients',
                what: "Outlook Express's picker: the To, Cc and Bcc labels of a message are buttons that open the Address Book's people and groups, with To ->, Cc -> and Bcc -> to choose where each goes. A group puts its members in the field, and an address already there is not added again. Typing a group's name in a field completes to its members, the book's people and groups offered before those only written to or heard from.",
                how: 'Click To, Cc or Bcc in a message.',
                checked: [
                    'To opens Select Recipients with the group and the contact',
                    'The group and the contact go to To, each address once',
                    "Typing the group's name completes to its members"
                ]
            },
            {
                shot: 'contacts-6-picture',
                name: "A contact's picture",
                what: "Contact Properties takes a picture (PNG or JPEG, chosen or dropped on it), kept as the app's own small copy. It shows in the column layout's rows and the reading pane for that contact's mail, but only when the mail provider confirms the message comes from that domain, so a forged sender never gets a real person's face. A brand's logo comes first; vCard files carry the picture in and out.",
                how: 'Tools > Address Book, a contact, Properties: Choose or Remove beside the picture.',
                checked: ['The picture is kept', 'Shown for confirmed mail', 'A forged sender gets the initials', 'Removed again']
            },
            {
                shot: 'contacts-5-import',
                name: 'Import and export, Add Sender',
                what: "File > Import Address Book reads vCard (.vcf) and CSV files as Outlook, Thunderbird, Google Contacts and Apple's Contacts write them, and skips a contact whose addresses are all in the book; File > Export Address Book writes a vCard file. Add Sender to Address Book (Tools and the message's right-click menu) adds the sender of a message once.",
                how: 'File > Import Address Book, File > Export Address Book, Tools > Add Sender to Address Book.',
                checked: [
                    'Add Sender adds the sender once',
                    'A file of two contacts, one in the book already, adds 1 and skips 1',
                    'The export holds every contact'
                ]
            },
            {
                shot: 'contacts-7-sender-added',
                name: 'The sender\'s contact opens',
                what: 'Add Sender to Address Book opens the contact it saved, so the user sees what was added and can fill in more: the name as the message gave it, whole, and the address. Cancel keeps it, as it is saved already. A sender already in the book opens their contact.',
                how: 'Tools > Add Sender to Address Book, or the message\'s right-click menu.',
                checked: ['The new contact opens with the sender\'s name and address', 'Again, the same contact opens']
            }
        ]
    },
    {
        title: 'When something goes wrong',
        features: [
            {
                shot: 'trouble-1-password',
                name: 'A refused password',
                what: 'The status bar says what the server answered and Inbox Classic asks for the password again (for a browser sign-in account it offers to sign in again). A server that only takes the password over an encrypted connection is reported as that, not as a wrong password.',
                how: 'Happens on its own when a server refuses the login.',
                checked: ['The Logon prompt appears', 'The status bar keeps the reason']
            }
        ]
    },
    {
        title: 'Help',
        features: [
            {
                shot: 'help-2-contents',
                name: 'Help',
                what: "The help in short topics, in the platform's own way: on Windows a help window with Contents and Search beside the topic, Back, Forward and Print; on the Mac a Help Book in Help Viewer, whose topics the Help menu's search finds; on Linux Yelp where it is installed, otherwise a help window with a search over the contents. Every key and control name comes from the app itself, so the help names them as the app does, in the language in use. F1 (Command-? on the Mac) in a window or dialog opens its own topic. The same help is on inboxclassic.com/help.",
                how: 'F1 or Help > Contents; Command-? on the Mac.',
                checked: [
                    'The help opens at the topic of the window it was asked in',
                    'The contents list the sections and topics',
                    'A search lists the topics with every word, a link opens a topic, Back returns'
                ]
            },
            {
                shot: 'options-1-language',
                name: 'Settings: General',
                what: "Tools > Options (Settings on the Mac, Preferences on Linux) has the same three pages on every platform, General, Reading and Downloading, in each platform's form: tabs with group boxes and OK, Cancel and Apply on Windows, a toolbar of panes titled by the pane on the Mac, a preferences dialog with a view switcher on Linux. General chooses the language of the windows (System default, or any language there are catalogs of, each named in itself; the app starts again in it), new mail notifications and the sign-in codes in them, the delay before sending, and the default apps (Make Default Mail App, Open .eml Files); on the Mac also Check for updates automatically. On Windows the installer asks for the language on a first install; on the Mac the system's own per-app language setting chooses it too.",
                how: 'Tools > Options > General (Inbox Classic > Settings > General on the Mac, Main Menu > Preferences > General on Linux).',
                checked: [
                    'Three pages in the same order, with the settings of core/settings.toml',
                    'Language lists System default and every language by its own name',
                    'A language chosen says the app starts again to change it, with Restart Now and Later',
                    'The sign-in codes setting is disabled while notifications are off',
                    'Windows: Apply applies without closing; the Mac: the window is titled by its pane and opens on the last one'
                ]
            },
            {
                shot: 'options-2-reading',
                name: 'Settings: Reading',
                what: "The Reading page: the message list (Layout, Group messages by conversation, Show senders’ pictures in the message list, which the column layout shows) and the messages (Show messages on a dark background on the Mac and Linux, Download pictures in all messages, Trusted Senders).",
                how: 'Tools > Options > Reading (Inbox Classic > Settings > Reading on the Mac, Main Menu > Preferences > Reading on Linux).',
                checked: ['The Reading page shows its settings in the order of core/settings.toml']
            },
            {
                shot: 'options-4-encryption',
                name: 'Settings: Encryption',
                what: "The Reading page's Encryption group. Search in encrypted messages (on at first) keeps the text of encrypted messages, decrypted in the background or when opened, in the search index on this computer, which its note says is not encrypted and AI agents never search; turned off, that text leaves the index with the names of the files inside, and the list shows the Subjects the messages came with. Look up keys on keys.openpgp.org (on at first) lets a missing key be asked for there after the address's own domain; its note says only the address is sent, and only when encrypting or looking for a key.",
                how: 'Tools > Options > Reading (Inbox Classic > Settings > Reading on the Mac, Main Menu > Preferences > Reading on Linux).',
                checked: ['Both on at first, with their notes', 'Turned off, the words of encrypted messages are no longer found', 'Look up keys on keys.openpgp.org stays off once turned off']
            },
            {
                shot: 'lang-1-german',
                name: 'In German',
                what: 'Every word of the windows comes from the catalogs of the core (Fluent), the same on every platform: menus, toolbar, dialogs, status bar, the reading pane, the help. Dates and sizes follow the language too.',
                how: 'Choose Deutsch in Options > General.',
                checked: ['Started in German, the menus, the toolbar and the status bar are in German']
            },
            {
                shot: 'lang-2-pseudo-main',
                name: 'Pseudo-language: the main window',
                what: 'A test language made from English, 40% longer and bracketed, that shows any word not yet in the catalogs and any layout too narrow for longer languages.',
                how: 'Started with --language qps (tests only).',
                checked: ['Nothing in the main window is left in English, and nothing is cut off']
            },
            {
                shot: 'lang-3-pseudo-form',
                name: 'Pseudo-language: a form',
                what: 'The Add Mail Account form in the pseudo-language: its labels and buttons fit their longer words.',
                how: 'Started with --language qps (tests only).',
                checked: ['Nothing in the account form is left in English, and nothing is cut off']
            },
            {
                shot: 'help-1-about',
                name: 'About',
                what: 'The version of the program and of its Rust core.',
                how: 'Help > About Inbox Classic.',
                checked: ['It opens']
            },
            {
                shot: 'help-1b-update',
                name: 'Check for Updates',
                what: 'The copy the installer installed asks GitHub for the latest release once a day (Options > General > Check for updates automatically) and tells of a newer version once, in a notification; Help > Check for Updates asks at once. Download opens the release page, whose installer updates the app in place, keeping mail and settings. A copy from the Microsoft Store has neither: the Store updates it. The Mac updates itself with Sparkle, Linux with its package manager.',
                how: 'Help > Check for Updates, or a click on the notification.',
                checked: ['A newer version is shown with Download', "Download opens the release's page", 'The newest version says so']
            }
        ]
    }
];

const behind = [
    ['Passwords', 'Kept in the Windows Credential Manager (under "Inbox Classic"), encrypted for your Windows account; never in the mail store.'],
    ['Offline reading', 'Messages are cached in %LOCALAPPDATA%\\InboxClassic\\store.db, so what was downloaded can be read without a connection.'],
    [
        'Security model',
        'Everything a server or sender writes is parsed in Rust (IMAP, MIME, HTML sanitizing, attachment names, autoconfig XML). The Windows UI only shows values the core has checked. The reading pane has scripts, remote requests and navigation turned off.'
    ],
    ['Certificates', 'Server certificates are checked against what Windows trusts. There is no "accept any certificate" switch.'],
    [
        'Installer',
        'A per-user installer (no admin rights), signed by Postal Systems OÜ, that upgrades in place and asks on uninstall whether to remove the downloaded mail.'
    ]
];

// the screenshots a platform's UI test does not take yet, each a gap to close, or of a feature it does not have
const notYet = {
    windows: [
        // Linux only: the Omarchy theme
        'omarchy-1-theme',
        // Linux only: Omarchy's mail keys
        'omarchy-3-mail-keys'
    ],
    mac: [
        // Windows only: the Mac's updates are Sparkle's
        'help-1b-update',
        // Linux only: the Omarchy theme
        'omarchy-1-theme',
        // Linux only: Omarchy's mail keys
        'omarchy-3-mail-keys',
        // Windows only: the Mac's windows are drawn dark by the system
        'dark-7-windows',
        // the system's own file panels and the Dock or the top bar run in processes of their own: their pictures can
        // not be taken from inside the app (the test answers the panels in their place and checks what they did)
        'read-3-attachments',
        'read-4-save',
        // a menu runs in a tracking loop of its own, which a picture taken from inside the app does not see
        'read-14-menu',
        'inspect-0-menu',
        'all-inboxes-2-menu',
        'files-1-save-as',
        'files-2-import',
        'tray-2-taskbar',
        'tray-3-badge',
        // steps of ui-e2e.ps1 the test does not take yet
        'account-5b-browser-sign-in',
        'signin-3-check',
        'signin-6-first-page',
        'signin-7-why',
        'signin-8-more',
        'signin-10-added',
        'signin-11-in-use',
        'signin-13-properties',
        'organize-6-drag',
        'write-0-main-in-front',
        'write-3b-select-all',
        'write-13-dropped-picture',
        'write-14-link-status',
        'write-15-edit-link',
        'write-16-link-menu'
    ],
    linux: [
        // Windows only: Linux updates through its package managers
        'help-1b-update',
        // Windows only: Linux's windows are drawn dark by the system
        'dark-7-windows',
        // the system's own file panels and the Dock or the top bar run in processes of their own: their pictures can
        // not be taken from inside the app (the test answers the panels in their place and checks what they did)
        'read-4-save',
        'files-1-save-as',
        'files-2-import',
        'tray-2-taskbar',
        'tray-3-badge',
        // steps of ui-e2e.ps1 the test does not take yet
        'account-5b-browser-sign-in',
        'signin-4-editor',
        'signin-3-check',
        'signin-6-first-page',
        'signin-7-why',
        'signin-8-more',
        'signin-10-added',
        'signin-11-in-use',
        'signin-13-properties',
        'organize-6-drag',
        'write-0-main-in-front',
        'write-3b-select-all',
        'write-13-dropped-picture',
        'write-14-link-status',
        'write-15-edit-link',
        'write-16-link-menu'
    ]
};
if (checking) {
    if (!notYet[checking]) {
        console.error(`--check takes windows, mac or linux, not ${checking}`);
        process.exit(1);
    }
    const shots = sections.flatMap(section => section.features.map(feature => feature.shot));
    const absent = shots.filter(shot => !existsSync(join(dir, `${shot}.png`)));
    const unexpected = absent.filter(shot => !notYet[checking].includes(shot));
    const closed = notYet[checking].filter(shot => !absent.includes(shot));
    console.log(`${checking}: ${shots.length - absent.length} of ${shots.length} features shown, ${notYet[checking].length} not yet`);
    if (closed.length) {
        console.log(`now shown, take them off notYet.${checking}: ${closed.join(', ')}`);
    }
    if (unexpected.length) {
        console.error(`no screenshot of: ${unexpected.join(', ')}`);
        process.exit(1);
    }
    process.exit(0);
}

const missing = [];

const esc = s => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const image = name => {
    const path = join(dir, `${name}.png`);
    return existsSync(path) ? `data:image/png;base64,${readFileSync(path).toString('base64')}` : null;
};

let count = 0;
const body = sections
    .map(section => {
        const cards = section.features
            .map(feature => {
                count++;
                const src = image(feature.shot);
                const picture = src
                    ? `<a class="shot" href="#${feature.shot}"><img src="${src}" alt="${esc(feature.name)}" loading="lazy"></a>`
                    : `<div class="shot missing">No screenshot (${esc(feature.shot)})</div>`;
                return `<article class="feature" id="f-${feature.shot}">
  <div class="text">
    <h3>${esc(feature.name)}</h3>
    <p>${esc(feature.what)}</p>
    <p class="how"><span>How</span>${esc(feature.how)}</p>
    <div class="checked"><span>Checked by the UI test</span><ul>${feature.checked.map(c => `<li>${esc(c)}</li>`).join('')}</ul></div>
  </div>
  ${picture}
</article>
${src ? `<a class="lightbox" id="${feature.shot}" href="#f-${feature.shot}"><img src="${src}" alt=""></a>` : ''}`;
            })
            .join('\n');
        return `<section><h2>${esc(section.title)}</h2>${section.intro ? `<p class="intro">${esc(section.intro)}</p>` : ''}\n${cards}</section>`;
    })
    .join('\n');

const html = `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Inbox Classic Features</title>
<style>
:root { --bg: #f6f5f1; --card: #ffffff; --ink: #1d232b; --muted: #5c6670; --line: #e2dfd7; --accent: #0b4f8a; --ok: #1d7a46; --chip: #eef3f8; }
@media (prefers-color-scheme: dark) {
  :root:not([data-theme="light"]) { --bg: #15181c; --card: #1d2127; --ink: #e7e9ec; --muted: #9aa4ae; --line: #2c323a; --accent: #7db4ea; --ok: #63c48d; --chip: #222a33; }
}
:root[data-theme="dark"] { --bg: #15181c; --card: #1d2127; --ink: #e7e9ec; --muted: #9aa4ae; --line: #2c323a; --accent: #7db4ea; --ok: #63c48d; --chip: #222a33; }
* { box-sizing: border-box; }
body { margin: 0; background: var(--bg); color: var(--ink); font: 15px/1.55 "Segoe UI", system-ui, sans-serif; }
header, main, footer { max-width: 1180px; margin: 0 auto; padding: 0 24px; }
header { padding-top: 48px; padding-bottom: 8px; }
h1 { font-size: 34px; margin: 0 0 6px; letter-spacing: -0.5px; }
.lead { color: var(--muted); font-size: 17px; max-width: 760px; margin: 0; }
nav { display: flex; flex-wrap: wrap; gap: 8px; margin: 22px 0 6px; }
nav a { background: var(--chip); color: var(--accent); text-decoration: none; padding: 4px 12px; border-radius: 999px; font-size: 13px; }
h2 { font-size: 22px; margin: 44px 0 4px; padding-bottom: 6px; border-bottom: 2px solid var(--line); }
.intro { color: var(--muted); margin: 6px 0 16px; max-width: 820px; }
.feature { display: grid; grid-template-columns: minmax(260px, 1fr) minmax(0, 1.6fr); gap: 24px; background: var(--card); border: 1px solid var(--line); border-radius: 10px; padding: 20px; margin: 14px 0; align-items: start; }
.feature h3 { margin: 0 0 8px; font-size: 17px; }
.feature p { margin: 0 0 10px; }
.how span, .checked > span { display: block; font-size: 11px; text-transform: uppercase; letter-spacing: 0.8px; color: var(--muted); margin-bottom: 2px; }
.checked ul { margin: 0; padding: 0; list-style: none; }
.checked li { padding-left: 20px; position: relative; font-size: 14px; }
.checked li::before { content: "\\2713"; position: absolute; left: 0; color: var(--ok); font-weight: 700; }
.shot img { width: 100%; height: auto; display: block; border: 1px solid var(--line); border-radius: 6px; cursor: zoom-in; }
.shot.missing { color: var(--muted); font-style: italic; }
.lightbox { display: none; }
.lightbox:target { display: flex; position: fixed; inset: 0; background: rgba(0,0,0,0.82); align-items: center; justify-content: center; z-index: 10; cursor: zoom-out; padding: 24px; }
.lightbox img { max-width: 100%; max-height: 100%; border-radius: 4px; }
.grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(260px, 1fr)); gap: 14px; }
.grid div { background: var(--card); border: 1px solid var(--line); border-radius: 10px; padding: 14px 16px; }
.grid b { display: block; margin-bottom: 4px; }
ul.missing { background: var(--card); border: 1px solid var(--line); border-radius: 10px; padding: 14px 16px 14px 36px; margin: 12px 0; }
ul.missing li { margin: 3px 0; }
footer { color: var(--muted); font-size: 13px; padding-top: 30px; padding-bottom: 48px; }
@media (max-width: 760px) { .feature { grid-template-columns: 1fr; } header { padding-top: 28px; } h1 { font-size: 28px; } header, main, footer { padding: 0 16px; } }
</style>
</head>
<body>
<header>
<h1>Inbox Classic ${esc(version)}: what it can do</h1>
<p class="lead">Every feature of the app, with a screenshot of it running. The screenshots come from the UI end-to-end test, which drives the real program against a test mail server and checks each effect on the server. Click a screenshot to enlarge it.</p>
<nav>${sections.map((s, i) => `<a href="#s${i}">${esc(s.title)}</a>`).join('')}<a href="#behind">Behind the scenes</a>${missing.length ? '<a href="#missing">Not there yet</a>' : ''}</nav>
</header>
<main>
${body.replace(
    /<section>/g,
    (() => {
        let i = 0;
        return () => `<section id="s${i++}">`;
    })()
)}
<section id="behind"><h2>Behind the scenes</h2><div class="grid">${behind.map(([t, d]) => `<div><b>${esc(t)}</b>${esc(d)}</div>`).join('')}</div></section>
${missing.length ? `<section id="missing"><h2>Not there yet</h2><p class="intro">What an Outlook Express user would look for and does not find yet.</p><ul class="missing">${missing.map(m => `<li>${esc(m)}</li>`).join('')}</ul></section>` : ''}
</main>
<footer>${count} features. Generated ${new Date().toISOString().slice(0, 10)} by scripts/feature-map.mjs from the screenshots of scripts/ui-e2e.ps1.</footer>
</body>
</html>
`;
writeFileSync(out, html);
console.log(`${out}: ${count} features`);
