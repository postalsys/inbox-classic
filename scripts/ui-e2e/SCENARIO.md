# The UI end-to-end scenario

One scenario for the three apps, in this order. Each platform's test drives the real app through it against ImapKit (`core/e2e`) and checks the results on the server over its REST API, saving each screenshot under the name below, so `scripts/feature-map.mjs` (with `--check <platform>`) maps every feature to its picture on each platform:

- Windows: `scripts/ui-e2e.ps1` (UI Automation and window messages, `scripts/win-ui-e2e.sh`)
- Mac: `mac/Sources/InboxClassic/UITest.swift` and `UITestSteps.swift` (in the app's process, `scripts/mac-ui-e2e.sh`)
- Linux: `linux/src/e2e.rs` and `linux/src/e2e/` (in the app's process with the `e2e` feature, `scripts/linux-ui-e2e.sh`)

A new feature adds its step here and to all three tests, and its entry to `scripts/feature-map.mjs`. A screenshot a platform does not take yet is in `notYet` there (marked below), which makes the gap visible until it is closed.

## 1. Starting ImapKit

## 2. Starting Inbox Classic with a store of its own

Screenshots: `account-1-form`, `account-2-lookup`, `account-3-servers`, `account-4-warning`

- the account form opens
- it starts with the Google and Microsoft sign-in buttons
- and asks no password before the servers are known
- the server settings form follows the lookup
- the lookup guessed the IMAP server
- the server form keeps the name typed first
- a connection without encryption is warned about
- the window that waits while the lookup runs is shown on a lookup that never ends (the real one is over too soon for a picture, `account-2-lookup`), and Cancel ends it (Linux; the others shoot the real one when it lasts)

## 3. Syncing

Screenshots: `main-1-inbox`

- the folders of the account are in the tree
- the messages are in the list

## 4. Reading an HTML message

Screenshots: `read-1-html`, `read-1c-html-dark`

- showing the message marked it read on the server
- the attachments are there
- the information bar says pictures are blocked
- the title names the folder
- the same window in the system's dark mode (the homepage's dark page shows it), then light again
- the banner sent inside the message (`cid:banner@example.com`) is drawn by Inbox Classic: its `src` is a preview address (`/pv/...`) and it loads, 560 pixels wide
- no picture of the document has a `data:` or `cid:` source
- printing the newsletter puts the banner into the printout as a `data:image/png` picture (Windows counts it with the `kTestPrint` hook)
- right-clicking the linked banner still offers Copy Link

## 5. Message properties

Screenshots: `read-7-properties`, `read-7b-properties-details`

- File > Properties opens on its General tab: the subject, Type, From, Folder, Size, Attachments (1 file), Security,
  Sent and Received
- the Details tab has the headers, without the body, and a Message Source button that opens the Message Inspector on
  its Source tab
- OK closes it

## 6. The message list menu and the message source

Screenshots: `read-14-menu` (not on the Mac: its menus run in a tracking loop of their own), `read-15-source`

- the message list has a right-click menu with the message's actions
- a read message offers Mark as Unread, not Mark as Read
- View Source opens the Message Inspector on its Source tab: the whole message
- with its header and every part, as the server has it

## 6b. The Message Inspector (Message > Advanced)

Screenshots: `inspect-0-menu` (not on the Mac: its menus run in a tracking loop of their own), `inspect-1-outline`,
`inspect-2-wire`, `inspect-3-headers`, `inspect-4-source`, `inspect-5-decoded`, `inspect-6-dark`

- Message > Advanced has Inspect Message, Copy BODYSTRUCTURE, Copy Message Location and Download Message Again, and
  so has the message's right-click menu
- Inspect Message (Ctrl+Alt+I, ⌥⌘I) opens the Message Inspector of the newsletter on Structure, Outline: its parts
  as the core numbers them, the PNG part selected; once the server's BODYSTRUCTURE is here the problems button lists the
  newsletter's problems: HTML with no plain text alternative, and the PNG's long base64 line where the seed keeps it
  on one line
- Wire, with Hints: the server's BODYSTRUCTURE, a line labelled 1.2
- Headers of the PNG part: its MIME header, a line starting with Content-Type:
- Source: the PNG part's lines tinted
- the PDF part selected, Decoded: its content as hex with the line under it, Save Part As offered
- the Outline in the dark theme
- the window names the message
- Save As in it asks where, with the subject as the name, and saves the message as it came
- and the source stays open
- Close closes it

## 7. Pictures from the internet

Screenshots: `read-2-pictures`

The newsletter's photo is on the harness's picture server (`--picture-server`, the one address on this computer the
core may fetch pictures from), and a second picture is on a local network address (`192.168.0.1`).

- clicking the bar shows the pictures, and the bar goes away
- the core fetched the photo, once; the picture on the local network was never asked
- the reading pane asked the internet for nothing (Windows counts it with the `kTestRemoteRequests` hook; Linux checks
  that the document names no address of the pictures, only its preview addresses)

## 8. Saving the attachment

Screenshots: `read-3-attachments` (not yet on the Mac), `read-4-save` (not yet on the Mac, not yet on Linux), `read-4-save-failed`

- the paper clip offers the files to save
- choosing one asks where to save it
- the attachment is saved as it was sent
- and marked as from the internet

## 8a. Opening an attachment

Screenshots: `attach-1-strip`, `attach-2-menu`, `attach-3-refused`, `attach-4-encrypted-note`

A message with a PDF and a program (`setup.exe`) attached, and an encrypted message with a text file attached
(`scripts/ui-e2e/pgp`). Opening a file goes to the test hooks in place of the system, so nothing is launched.

- the strip under the header shows each file with its icon, name and size
- double-clicking the PDF opens it: the file handed to the system is in the private folder, byte for byte what was sent
- opened again, the same file is handed over (no second copy)
- Tab reaches the strip, the arrow keys move between the files and Enter opens the one chosen
- a right-click offers Open, Save As... and Save All...
- the program's Open is greyed, and trying to open it says it can run programs and is only saved
- pages are files that can not be opened either: `statement.xht` by its extension, and `statement` (no extension) by
  what it holds, an HTML page; Open is greyed and the refusal names the file
- the encrypted message's file opens, and the first time a note says it is stored decrypted; the second time no note
- in a message's own window the strip is there and opens the same way

## 8b. Pictures and PDF files in the message

Screenshots: `read-30-previews`, `read-31-previews-pdf-off`

Two messages of `scripts/ui-e2e/previews/` (made by its `generate.py`) are put in the Inbox over ImapKit's API, and
taken away after: `photo-and-pdf.eml`, a photo (`lake.jpg`) and a three-page invoice (`invoice-2026-118.pdf`), and
`long-pdf.eml`, a twelve-page manual. Opening a file goes to the test hooks, as in 8a.

- the photo and the invoice's three pages show after the text, each file's name and size above it ("3 pages" for the
  invoice), the pages on white with an edge; the text does not move while the pictures arrive (`read-30-previews`)
- the strip still lists both files
- clicking the photo opens it as a double-click in the strip does: the file handed over is byte for byte what was sent
- Tab reaches the previews, and Enter on the invoice opens the invoice
- the manual shows its first five pages and "Open to see all 12 pages", which opens it
- in a message's own window the previews are there too
- Options (Settings on the Mac, Preferences on Linux), Reading page, has "Show attachments in messages", on, with its
  note, and "Show PDF files in messages" under it, on
- "Show attachments in messages" off: the message shows no previews, and the PDF control is disabled (insensitive on
  Linux) and keeps its value; on again, the previews are back
- "Show PDF files in messages" off: the photo shows, the invoice does not, and nothing says why (the user chose it);
  on again
- PDF previews turned off as after the app closed while drawing a file (`pe_pdf_previews_crashed_for_tests`, with the
  test switch): the message shows the photo and the notice that Inbox Classic closed while showing a file, naming "Show
  PDF files in messages" (`read-31-previews-pdf-off`); the setting shows it off; turned on, the notice is gone and the pages are back
- on the Mac and Linux in dark mode: the photo as it is, the pages still on white, the names in the dark colours
- `tiles.eml` (a HEIC picture, a photo and a PDF file with a password): the photo shows, the HEIC picture and the PDF
  file are tiles of the same size with their type, name, size and why they are not shown; Tab and Enter on a tile
  opens its file (`read-32-previews-tiles`)
- the strip menu of the invoice of `photo-and-pdf.eml` has Show in Message, checked; choosing it takes the invoice out
  of the message and the text stays where it was scrolled to; choosing it again brings the invoice back. On the HEIC
  picture the item is greyed
- with "Show attachments in messages" off, Show in Message on the invoice draws it alone; the setting on again
- Print of `photo-and-pdf.eml`: the printout has the photo and a line naming the invoice, which is not printed (the
  print document, or the print preview where the platform's print steps check that) (`read-33-previews-print`)

## 9. Marking unread and read

Screenshots: `read-5-unread`

- Mark Unread clears \Seen on the server
- Mark Read sets it again

## 10. A reply with the earlier message folded

Screenshots: `read-6-folded`

## 11. Forwarding

Screenshots: `write-1-forward`

- Forward opens a compose window
- the subject is marked Fw:
- the recipients are left to the user

## 12. Replying to all

Screenshots: `write-2-reply-all`

- Reply All opens a compose window
- it goes to the sender and the others
- but not to the account itself
- with the Cc kept
- the Cc row is open, as it has someone in it

## 13. Replying

Screenshots: `write-3-reply`, `write-3b-select-all` (not yet on the Mac, not yet on Linux)

- Reply opens a compose window
- the reply goes to the sender
- B shows bold is on
- the editor takes typing
- the reply arrived over SMTP
- the reply refers to the message it answers
- the reply has what was typed
- it is HTML with a text part
- what was typed in bold is bold
- the folded quote is sent along
- the quote is sent once
- a copy of the reply is in Sent

## 14. A new message

Screenshots: `write-0-new-empty`, `write-4-bad-address`, `write-5-new`

- Create Mail opens an empty compose window
- a new message shows no empty Cc, Bcc or Attach row
- the Cc and Bcc buttons are at the end of the To row
- Cc opens its row, and its button goes
- From names the account it goes from
- the editor of a new message takes typing
- a mistyped address is pointed out before sending
- and the message stays open to fix it
- Attach adds the files to the Attach row
- Delete in the Attach row takes one off
- the new message was sent
- with what was typed
- with only the file left attached
- nothing formatted: it went as plain text

## 15. Pictures dropped into the text

Screenshots: `write-13-dropped-picture` (not yet on the Mac, not yet on Linux)

- the editor takes typing
- a file that is no picture is attached
- the message with the dropped picture was sent
- the picture went inline, as a cid: part, like Insert Picture puts one
- with no data: URI left in the HTML
- the other file went as an attachment, the picture not

## 16. Links in a message being written

Screenshots: `write-14-link-status` (not yet on the Mac, not yet on Linux), `write-15-edit-link` (not yet on the Mac, not yet on Linux), `write-16b-unlinked`

- the Link button asks for an address
- with the cursor in a link, the status bar shows its address
- the Link button on a link shows its address to change
- and changes it
- the dialog shows the changed address
- an empty address removes the link
- the link text went, without the link

## 17. A message that is not downloaded yet

Screenshots: `read-13-downloading`, `read-12-not-downloaded`

- the header shows the message's sender and subject at once, from the list
- the pane says the message is being downloaded
- a message that can not be downloaded says why, with Try Again
- once the account is back the message shows by itself
- and Try Again goes

## 17a. A large message shows its text first

Screenshot: `large-1-text-first`

A message of 3 MB with a line of text and a PDF attached, which ImapKit sends slowly (in pieces of 256 KB, 300 ms
apart):

- opened, the pane shows its text before the rest of it is here
- the status bar says how far the rest is ("Downloading 1.0 MB of 4.1 MB"), then that it is all here ("Downloaded
  4.1 MB")

## 17b. A very long message scrolls in its body

A plain message of 6,000 lines, much taller than the most a body of the stack is made (`pe_stack_body_max`, 16,000
CSS pixels):

- opened, its document is found taller than a body is made, and the body scrolls by itself (the wheel over it is its
  own, not the stack's)
- its body stops at the most, times the text size's zoom

## 18. The Outbox: a send that can not go

Screenshots: `write-7-outbox`

- there is no Send Later: Send sends
- Send closes the message
- a send that can not go says it waits in the Outbox
- and it was not sent
- Tools > Outbox lists what waits
- the message is in it
- once the server is back it goes by itself

## 19. Drafts

Screenshots: `write-0-main-in-front` (not yet on the Mac, not yet on Linux), `write-8-save-draft`, `write-9-draft-reopened`, `write-10-draft-saved`, `write-11-sent`

- the message window is a window of its own
- the main window comes in front of a message being written
- closing a written message asks to save it
- Yes saves it and closes the window
- the draft is in Drafts on the server
- marked as a draft
- Drafts lists it
- opening the draft opens a compose window
- with its subject
- and its recipient
- Save replaces the draft
- the message window says when the draft is saved
- the finished draft is sent
- with all that was written
- and its draft is gone
- the main window says what was sent

## 19a. Drafts saved automatically

Screenshots: `write-20-autosave`, `write-21-restored`

- a message being written is saved in Drafts once typing stops, without pressing Save
- the draft is in Drafts on the server
- closing a message saved only automatically asks whether to keep it
- No (Don't Save on the Mac) closes the window
- and removes the copy saved automatically from Drafts
- a message being written when the app crashed (the test drops its window without closing it) opens again
- with its recipient
- and says it was restored
- closing it asks whether to keep it, and No leaves its draft in Drafts, as it may be one the user kept
- closed, it is not opened again at the next start

## 19b. Undo Send

Screenshots: `write-24-send-delay`, `write-22-undo-send`, `write-23-undone`

The UI tests send at once (the wait is set to Off at their start); this step turns it on.

- Options (Settings, Preferences), General page, Delay before sending offers Off, 5, 10, 20 or 30 seconds
- 10 seconds chosen
- Send closes the message, and the status bar counts down to sending
- with an Undo button, and Edit names Undo Send
- Undo opens the message again, as it was, and the Undo button goes
- the status bar says it was not sent
- taken back, it never goes
- sent again and left alone, it goes once its time came, and the Undo button goes with it

## 19c. A reminder when an attachment is missing

Screenshot: `write-25-attachment-reminder`

- a message that says “the attached plan”, with no file, asks before it goes, naming the word
- Go Back (No on Windows) keeps the message open
- Send Anyway (Yes on Windows) sends it

## 19d. Text Size

Screenshot: `read-30-text-size`

- View > Text Size is Medium at first, with no keys
- Larger shows the message larger, and is checked in the menu
- it is kept for the next start
- the text being written is that size too (the Mac and Linux)
- Medium is the usual size again

## 19e. The Flagged folder

Screenshot: `main-10-flagged`

- Flagged is in the folder list right under the Inbox with one account (under All Inboxes with several)
- flagging a message of Archive counts it under Flagged
- Flagged lists the flagged messages of every folder, with the Folder column, and names the window
- unflagged, it is no longer counted (the Mac and Linux; on Windows the row and its count are shown)

## 19e2. A folder opens with a message

Screenshot: `folder-1-reopen`

- in the Inbox a message that is not the newest is shown, then Archive is chosen: Archive's newest message is selected and shown
- back in the Inbox, the message shown when it was left is selected and shown again
- Fresh with 40 more, its top row shown, scrolled to its end, then a new message comes: the list read again stays where it was scrolled, not at the message shown (found by the deep test)
- what each list showed and the row of the tree chosen are kept through a restart (`pe-core` `a_list_come_to_opens_with_a_message`, as the test does not start the app again)

## 19f. Sending from another address

Screenshots: `account-12-other-addresses`, `write-26-from-alias`, `write-27-reply-from-alias`, `account-13-sender-checks`

- Properties keeps the other addresses the account sends from (`Sales Desk <sales@inboxclassic.test>`)
- From offers the other address, after the account
- a message sent from it goes from that address, with its name
- a reply to a message sent to it (in Archive, so the Inbox's rows stay as they are) goes from it
- the other address is taken away again for the steps after
- Properties' Trust sender checks from shows the account's domain (`inboxclassic.test`, as the test's provider is in no table); `mx.inboxclassic.test, relay.example.net` written there is kept (`account-13-sender-checks`); emptied, the account's domain is back

## 19g. Message rules

Screenshots: `rules-1-list`, `rules-2-editor`, `rules-5-applied`, `rules-6-bad-query`, `rules-3-from-search`, `rules-4-from-message`

- Tools > Message Rules, chosen in the menu bar, opens, empty
- a new rule: Newsletters, `from:news@example.com`, moved to Archive and marked read; it is listed
- a message from news@example.com arriving lands in Archive, not the Inbox, and the status bar says the rules sorted it
- a query with `in:` is refused with the reason
- Create Rule on the search bar starts a rule with the words searched for
- Create Rule from Message starts a rule with `from:` the sender
- the rule is deleted again for the steps after

## 19h. Encryption keys

Screenshots: `keys-1-empty`, `keys-2-new-key`, `keys-3-backup-offer`, `keys-4-backup`, `keys-4b-backup-low` (Linux only), `keys-5-list`, `keys-6-import-passphrase`, `keys-7-use-for`, `keys-8-properties`, `keys-9-verify`, `keys-10-account-security`, `keys-11-contact`

The key files are `scripts/ui-e2e/keys/`: `bob.pub.asc` (Bob Example, bob@example.net, a public key) and `carol.sec.asc` (Carol Example, carol@example.org, a private key protected by the passphrase `correct horse battery`). The account's address is added to Carol's key for the "Use this key" question: the test imports Carol's key after adding `carol@example.org` as another address of the account, and takes it away after.

- Tools > Encryption Keys, chosen in the menu bar, opens with no keys: the empty words, New Key, Import; Export, Back Up, Verify, Properties and Remove greyed (`keys-1-empty`)
- New Key: the window names the account the key is for (the only one, chosen) and says that passwords are kept in memory only (the tests run with `--memory-passwords`) (`keys-2-new-key`); Make Key makes it, and the backup is offered at once (`keys-3-backup-offer`)
- Save a Backup asks for a passphrase twice (`keys-4-backup`): two different ones are refused, a short one is refused, then a good one saves the file (the system's save panel answered by the test); the file read back is an armored private key that asks for that passphrase
- (Linux) In a window lower than the backup window, as on a small screen or a tiled window, it scrolls and its OK stays in reach (`keys-4b-backup-low`)
- the list shows the new key: the account's name and address, Your key, Valid (`keys-5-list`); Account Properties > Security names it as the account's key
- Import of `bob.pub.asc`: listed as Contact, Valid; the core's summary is shown
- Import of `carol.sec.asc` asks for its passphrase (`keys-6-import-passphrase`); a wrong one says so and asks again; the right one imports it, and the window asks "Use this key for carol@example.org?" (`keys-7-use-for`); Use It makes it that address's key
- Properties of Bob's key: names, the fingerprint in groups of four, Valid, created, expires Never, Ed25519, Imported from a file, bob@example.net (not verified) (`keys-8-properties`)
- Verify on Bob's key: the fingerprint in large groups, the intro naming Bob, the addresses They Match marks, They Match and They Differ (`keys-9-verify`); They Match marks it: the list says Valid, verified
- Export of Bob's key saves an armored public key named "Bob Example public key.asc"
- Account Properties > Security: the account's key chosen, None and the other own keys offered, New Key, and Send my public key with my messages (on) (`keys-10-account-security`)
- the Address Book's Bob (a card for bob@example.net, added by the test) shows, in his Properties, a row for bob@example.net: "Key verified", the last four groups of his key's fingerprint and "Imported from a file", with Verify (`keys-11-contact`)
- Remove of Bob's key asks first and removes it; Carol's key and the account's stay for the steps after

## 19i. Signed and encrypted mail

Screenshots: `secure-1-verified`, `secure-2-signed-unverified`, `secure-3-encrypted`, `secure-4-mixed-parts`, `secure-5-bad-signature`, `secure-6-wrong-signer`, `secure-7-no-key`, `secure-8-fake-frame`, `secure-9-details`, `secure-10-inline`, `secure-11-pictures-in-decrypted`, `secure-12-resized`, `secure-13-dark` (Windows in its dark pass), `secure-14-attachment-previews`, `secure-15-strip-parts`

The keys and messages are `scripts/ui-e2e/pgp/` (made by pe-pgp's `ui_fixtures` example; `pe-core/tests/ui_fixtures.rs` checks what each reads as): `me.asc`, a private key of testuser@inboxclassic.test protected by the passphrase in `me.passphrase`; `alice.asc` and `mallory.asc`, public keys; Dave's key (`dave.asc`) is imported by no step, so his signature's key is not known (19k puts it on the harness for Find Key). Each `secure-*.eml` is put in the Inbox over ImapKit's API, and taken away after.

- Import of `me.asc` (with its passphrase), `alice.asc` and `mallory.asc` in Encryption Keys, as in 19h
- `secure-signed.eml`: the bar is blue with the ribbon and says "Signed by alice@example.org (key not verified)", the part has one frame labelled the same (`secure-2-signed-unverified`); after Verify of Alice's key (They Match) the same message shows green, "key verified" (`secure-1-verified`)
- `secure-encrypted.eml`: the bar has the lock and says "Encrypted. Signed by alice@example.org, key verified", the text "old mill" is shown (`secure-3-encrypted`)
- `secure-mixed.eml`: three frames, each with its own label (Not signed, Signed by..., Not signed), the bar counts them: "This message has 3 parts: 1 verified, 2 without a confirmed signature" (`secure-4-mixed-parts`); "The mill" clicked in part 1's frame opens https://example.org/mill in the browser (the test records the link instead) and the page stays as it was
- `secure-bad.eml`: amber, "does not match" (`secure-5-bad-signature`); `secure-wrong-signer.eml`: amber, signed by mallory@example.net, "who is not the sender" (`secure-6-wrong-signer`); `secure-no-key.eml`: grey, "Signed, but the key is not known" (`secure-7-no-key`)
- `secure-fake-frame.eml`: the painted green label stays inside its own frame, under the real label "Not signed"; the bar counts 2 parts; the real labels are all there (`secure-8-fake-frame`)
- Details (on the bar, and a click on a part's label) opens the window with each part, the key that signed it and when (`secure-9-details`)
- `secure-inline.eml`: the inline encrypted block is a part of its own, "4711" shown, the text around it in frames of their own (`secure-10-inline`)
- `secure-pictures.eml`: the pictures bar shows without the "always" choices; nothing was asked of the internet; after its click the label says pictures were loaded, and the reading pane still asked the internet for nothing, as the core fetches the picture (`secure-11-pictures-in-decrypted`)
- `secure-long.eml`: the frame is as tall as its part (its last line shown without a scroll bar inside the frame), and grows when "..." is unfolded and when the window is made narrower (`secure-12-resized`)
- in dark mode, the bar and the labels keep their colours readable (`secure-13-dark`; Windows in its dark pass, with a signed message)
- `secure-previews.eml` (made by pe-pgp's `ui_fixture_previews` example): the bar says "This message has 2 parts: 1 encrypted, 1 without a confirmed signature"; in the strip `floor-plan.png` has a small lock (it came from the encrypted part, in the colour of that part's label) and its tooltip and accessible description end "From part 2: Encrypted. Not signed", `harbour.png` has no lock and ends "From part 1: Not signed" (`secure-15-strip-parts`); the page itself has no preview; frame 1 (the plain part) shows `harbour.png` and frame 2 (the encrypted part) `floor-plan.png`, each frame as tall as its part, no scroll bar inside it after the pictures load; clicking the floor plan in frame 2 opens it (with the decrypted-file note the first time); opened in a window of its own, dark messages turned off and on leave both the window and the reading pane showing it (neither says "The message could not be shown"; Windows, which has no dark messages, checks this in 8b's Options with the photo message in a window of its own, Show attachments in messages turned off and on); Print gives each part's picture right after that part's text, captioned "Part 1: harbour.png" (before part 2's text) and "Part 2: floor-plan.png" (`secure-14-attachment-previews`)

Encrypted mail in the list and the search (screenshots `main-12-lock-in-list`, `search-9-encrypted`), with
`secure-signed.eml`, `secure-encrypted.eml` and a plain message in the Inbox together:

- the list marks the encrypted message with the lock and the signed one with the seal, the plain one with neither
  (Windows: in the icon column beside the paper clip; the Mac and Linux: on the row, as the attachment mark is), in
  light and dark; with Search in encrypted messages off (46), the encrypted row's line of first words in the column
  layout says "Encrypted message" and its Subject is the outer "..." (`main-12-lock-in-list`)
- `is:encrypted` lists the encrypted message alone, `is:signed` the signed one alone, `-is:encrypted` all but the
  encrypted one
- with the switch off, a word of its text ("mill") finds nothing while "alice" finds it; turned on, the background
  pass decrypts it once it is downloaded, without opening it: "mill" finds it (`search-9-encrypted`), and its row
  shows its first words; `secure-protected-subject.eml` (an encrypted message with a protected Subject, in
  `scripts/ui-e2e/pgp/`) is listed by its protected Subject, not "..."

## 19j. Signing and encrypting what is written

Screenshots: `write-30-sign`, `write-31-encrypt`, `write-32-missing-key`, `write-33-reply-encrypted`, `write-34-quote-in-clear`, `write-35-attach-key`

After 19i: `me.asc` is the account's key, Alice's key is imported and verified, Dave's (dave@example.com) is not imported, and the harness serves it only from 19k on. The app runs with `--key-server http://127.0.0.1:<pgp>` (the harness's port), so its lookups never leave the computer and Dave's key is not found. Each message sent lands in the Inbox (ImapKit's SMTP server delivers there) and is checked with `POST /pgp/check` of the harness: its raw source as the REST API gives it, `me.asc` and its passphrase as `key`, and `alice.asc` in `recipients`. Each is taken away after.

- a new message starts with Sign and Encrypt off on the toolbar and unchecked in Tools, and no line under the fields
- Sign (Tools > Digitally Sign, Ctrl+Shift+D, the Mac's Option-Command-Y) on a message to alice@example.org: the button pressed, the menu item checked, the line under the fields says "Will be signed: recipients can check that the signed content has not changed. They must also verify who owns your key." in blue (`write-30-sign`); sent, the harness says `signed`, `valid`, and the text is the one written
- Encrypt (Ctrl+Shift+E, Option-Command-X) on a message to Alice Example <alice@example.org>: Sign shows on and greyed, its tooltip "An encrypted message is always signed"; the Keys line shows Alice with a green lock; the line says "Will be encrypted and signed for you and Alice Example." in green, with the lock and, Alice's key being verified, the shield, as the reading pane's bar shows them (`write-31-encrypt`); sent, the harness says `encrypted`, `signed`, `valid`, `to: [true]`, and the server's copy holds none of the words written
- Encrypt on a message to Alice and Dave <dave@example.com>: Dave's lock is grey ("Looking for a key...") until the harness answers, then amber ("No key: none was found on" today); the line is amber and names Dave; Send opens Recipients' Keys instead of sending: the intro "One recipient has no usable encryption key...", Alice (Key verified) and Dave (No key) with their locks, Find Key greyed for Dave (asked less than a minute ago), Remove from Message, Send Without Encryption and Cancel (`write-32-missing-key`); Remove from Message takes Dave out of To, the window then shows only Alice and Send sends it encrypted to her
- Reply to `secure-encrypted.eml` (put in the Inbox again): the message opens with Encrypt and Sign on, Alice's lock green; Encrypt clicked off asks "This message quotes or forwards an encrypted message..." with Turn Encryption Off and Keep It Encrypted (`write-33-reply-encrypted`); Keep It Encrypted leaves it on
- Turn Encryption Off: the line is amber, "This message quotes or forwards an encrypted message, so it can only be sent encrypted..." (`write-34-quote-in-clear`); Send is refused with the same words and the message stays open; the quote unfolded ("...") and deleted, the line says "Not encrypted, although the message it answers or forwards was."; sent, the harness says `signed` (Sign stayed on) and its text holds no "old mill"
- Insert > Attach My Public Key (File > Attach My Public Key on the Mac) on a message to Alice: the Attach line lists "Alex Morgan public key.asc" (`write-35-attach-key`); sent, the harness lists an attachment of type `application/pgp-keys` with that name

## 19k. Finding, publishing and passing on keys

Screenshots: `keys-12-publish`, `keys-13-paste`, `keys-14-find-signer`, `keys-15-contact-find`, `keys-20-contact-addresses`, `keys-20-contact-addresses-dark` (Linux), `keys-16-attached-key`, `keys-17-book-marks`, `keys-18-learned`, `keys-19-changed-key`, `write-36-found-on-encrypt`

After 19j, with the same `--key-server`: `me.asc` is the account's key, Alice's key is verified, Bob's key was removed in 19h (his card stays), Dave's key is not imported. The files are `scripts/ui-e2e/pgp/` (pe-pgp's `ui_fixtures` example writes them; `--finding-only` writes only these and `secure-no-key.eml`; `pe-core/tests/ui_fixtures.rs` checks what each reads as): `dave.asc` (Dave, dave@example.com, the key that signs `secure-no-key.eml`), `grace.asc` (Grace Example, grace@example.net), `heidi.asc` (Heidi Example, heidi@example.net) and `judy.asc` (Judy Example, judy@example.net), public keys; `key-attached.eml` (from Erin Example <erin@example.org>, "My public key", her public key attached as `application/pgp-keys` named "Erin Example public key.asc"); `autocrypt-frank-1.eml` (from Frank Example <frank@example.org>, "Hello from Frank", 1 November 2026, his key in its `Autocrypt` header) and `autocrypt-frank-2.eml` ("Frank's new computer", 3 November 2026, another key of his in its header). Each message is put in the Inbox over ImapKit's API when its step starts, and taken away after.

The harness serves keys put there with `POST /pgp/keys` `{ key, address, wkd }` (the armored key; see `core/e2e/harness.mjs`): every key by its fingerprints and key ids (`/vks/v1/by-fingerprint/`, `/vks/v1/by-keyid/`), with `address` by that address (`/vks/v1/by-email/`), and with `wkd: true` also in the address's Web Key Directory, which pe-core asks at the same base. `GET /pgp/lookups` lists each lookup asked, in order (`{ kind: "email" | "fingerprint" | "keyid" | "wkd", value, found }`; a directory lookup's `value` is the address), and `GET /pgp/uploads` what was published. A step that checks lookups notes how many the list held before it.

The steps are the same on all three apps; where they differ, it is said.

- My Keys (Tools > Encryption Keys) with Alice's key selected: Publish (`P&ublish...`) is greyed, a contact's key is not the user's to publish. With the account's key (`me.asc`, testuser@inboxclassic.test) selected it is enabled; clicked, it asks "Publish your public key on keys.openpgp.org so that others can find it by your address? The server sends a confirmation link to testuser@inboxclassic.test; each address is listed only after you open its link." with Publish and Cancel (Windows: a message box with Yes and No) (`keys-12-publish`); Publish (Yes) says "keys.openpgp.org sent a confirmation link to these addresses: testuser@inboxclassic.test. Confirm each address so your key can be found using that address."; `GET /pgp/uploads` then holds one upload, its `fingerprint` that of `me.asc` (as Properties shows it, without the spaces), `addresses` and `asked` both `["testuser@inboxclassic.test"]`
- Import from Clipboard (`Import from C&lipboard`) with plain text on the clipboard ("not a key") says "The clipboard holds no OpenPGP key." and imports nothing; with the text of `judy.asc` on the clipboard it says "One key was imported." and the list shows Judy Example, judy@example.net, Contact, Valid (`keys-13-paste`); her Properties say "Pasted". The test puts the text on the system's clipboard itself (Windows' clipboard, the Mac's general pasteboard, GTK's clipboard of the display)
- `secure-no-key.eml`, with `dave.asc` put on the harness without an address (`{ key }`, so Dave's address still finds nothing): the bar is grey, "Signed, but the key is not known", and the part's label has Find Key beside it (the link `inboxclassic:find-key?<Dave's fingerprint>`, which the app hands to the core as Find Key and does not open); clicked, the lookups after it are one, `{ kind: "fingerprint", value: <Dave's fingerprint>, found: true }` (no address is asked), and the message is shown again: the bar blue with the ribbon, "Signed by dave@example.com (key not verified)", the label the same and without Find Key (`keys-14-find-signer`); My Keys lists Dave, dave@example.com, Contact, Valid, his Properties "From keys.openpgp.org"
- the Address Book: a card for Grace Example, grace@example.net (added by the test); `grace.asc` put on the harness with `address: "grace@example.net"` and `wkd: true`. Her Properties show, under "Encryption keys:", one row for her address: grace@example.net, "No key", with a Find Key (`&Find Key`) of its own; clicked, the lookups after it are `{ kind: "wkd", value: "grace@example.net", found: true }` alone (the directory answered first, the key server is not asked), and her row then says "Key not verified" with the last four groups of her key's fingerprint and "From the sender's mail provider", and Verify in place of Find Key (`keys-15-contact-find`); My Keys lists Grace Example, Contact, Valid, her Properties "From the sender's mail provider"
- a key row for each address (`keys-20-contact-addresses`): in Grace's Properties, grace@home.example added as a second address (not saved) adds a second row, "No key" with Find Key, while her first row keeps her key; that row's Find Key asks `{ kind: "wkd", value: "grace@home.example", found: false }` then `{ kind: "email", value: "grace@home.example", found: false }`, and the row then says "No key: none was found on" today ". Ask them to send you their public key." (the core's `pgp-contact-not-found`, no error of the network) with nothing said again under the rows, its Find Key greyed for a minute; the same in dark (`keys-20-contact-addresses-dark`, Linux); Cancel leaves her card with its one address
- `key-attached.eml`: the strip shows "Erin Example public key.asc"; its menu (a right click on it, the Mac's control click) has Import Key... (`Import Key...`), which a file that is not a key does not have (the test checks the menu of `harbour.png` in `secure-previews.eml`) (`keys-16-attached-key`); chosen, it says "One key was imported." and My Keys lists Erin Example, erin@example.org, Contact, Valid, her Properties "From a message"
- the Address Book list, with cards for Alice Example (alice@example.org, added by the test), Bob (from 19h, his key removed there) and Grace: Alice's row has the verified key mark (its tooltip and accessible name "Has a verified encryption key"), Grace's the key mark ("Has an encryption key"), drawn differently, and Bob's none (`keys-17-book-marks`); each app draws the marks its own way, and the test tells them by the tooltip or accessible name of each row's mark
- `autocrypt-frank-1.eml` opened (selected in the list, the reading pane showing it): Frank's key is learned from its header, without a question; My Keys lists Frank Example, frank@example.org, Contact, Valid, his Properties "From a message's Autocrypt header"; a card for Frank Example, frank@example.org (added by the test) shows his row in his Properties: "Key not verified" and the last four groups of his key's fingerprint (`keys-18-learned`); the test notes that fingerprint
- `autocrypt-frank-2.eml` opened: nothing is asked in the reading pane; Frank's Properties show the fingerprint noted (its last four groups on his row), still in use, and under it "A different key for frank@example.org was found on <today's date>." with Use the New Key (`Use the &New Key`) and Keep the Current One (`&Keep the Current One`) (`keys-19-changed-key`); Keep the Current One takes the note and its buttons away, and his key is still the one noted (opened again, his Properties show the same)
- a new message to Heidi Example <heidi@example.net>, with `heidi.asc` put on the harness with `address: "heidi@example.net"` (the key server only): Encrypt on turns Heidi's lock grey, "Looking for a key...", with the line grey, "Looking for the keys of Heidi Example...", until the harness answers; then her lock is blue, "Key not verified", and the line blue, "Will be encrypted and signed for you and Heidi Example." with the lock (`write-36-found-on-encrypt`); the lookups after Encrypt are `{ kind: "wkd", value: "heidi@example.net", found: false }` then `{ kind: "email", value: "heidi@example.net", found: true }`; Send sends it at once (no Recipients' Keys), and `POST /pgp/check` with `heidi.asc` in `recipients` says `encrypted`, `signed`, `valid`, `to: [true]`; My Keys lists Heidi Example, Contact, Valid, her Properties "From keys.openpgp.org"

## 20. Send/Recv

Screenshots: `main-2-new-mail`, `main-3-sent-items`

- the new mail is in the list
- Sent Items has what was sent
- Sent Items names whom each message went to, in a To column

## 21. Finding

Screenshots: `find-1-results`, `find-3-no-results`, `find-2-every-folder`

- there is a Find box, in a search field
- a click at $
- a folder has no Folder column
- typing in it narrows the list to what has it (the subject)
- it searches every folder: the list has a Folder column
- the search bar says what was found for what
- the title says where
- and so does the title
- the sender address is found too
- and nothing when nothing has it
- the search bar says there are no results
- clearing it shows the folder again, without the Folder column
- and without the search bar
- an empty Find box has no clear button
- with text in it, it has
- which empties it and shows the folder
- words of the text are found
- Gmail operators work: from:
- in:inbox: the title and the search bar say the Inbox
- the messages of other folders are found too
- is:unread lists the unread messages
- a result is shown in the reading pane
- Clear search on the search bar ends the search
- Esc ends the search: the folder again, without the Folder column

## 21a. Words without spaces

Screenshot: `find-4-cjk`

A Japanese, a Chinese and a Korean message, in a folder of their own (CJK), deleted at the end:

- a Japanese word inside the subject finds its message (会議)
- a Chinese word inside the subject finds its message (会议)
- a Korean word with its ending left off finds its message (회의 in 회의에서)
- one character alone finds it too (議)
- while an input method composes, its unconfirmed text is not searched; the folder stays as it is (the Mac, its
  marked text set as an input method does; Windows' edit control gets only confirmed text, GTK's search entry no
  composition)

## 22. Saving and importing a message as a file

- Save As asks where, with the subject as the name
- and saves the message as it came
- Import Messages asks for files
- and puts the message in the folder, on the server

## 23. Flagging, deleting and moving

Screenshots: `organize-1-flagged`, `organize-2-move`, `organize-3-after`, `organize-4-for-good`

- a plain text message does not offer Download pictures
- Flag Message flags it on the server
- Delete puts it in Deleted Items
- and takes it out of the Inbox
- the list has one less
- Move to Folder asks where
- the selected message is in Archive
- and out of the list
- deleting for good asks first
- and then it is gone from the server

## 24. Unsubscribing

Screenshots: `read-8-unsubscribe`, `read-9-unsubscribe-ask`, `read-9b-unsubscribe-asked`, `read-9c-two-bars`

- a message of a mailing list has the mailing-list bar over its text
- it names the list by its domain and offers Unsubscribe...
- the header has no Unsubscribe link
- Message > Unsubscribe from List is on for it
- and on its right-click menu
- it asks first, naming where it goes (Unsubscribe and Cancel on the Mac and Linux, Yes and No on Windows)
- Cancel asks the list nothing
- Unsubscribe posts List-Unsubscribe=One-Click to the list
- and the status bar says it is done
- the bar then says when the list was asked, without a button
- and Unsubscribe from List is off
- a list message with pictures blocked shows both bars
- the pictures bar above the mailing-list bar
- a message that came more than two days after the request (its arrival set three days ahead) offers Unsubscribe Again...

## 25. A calendar invitation

Screenshots: `read-10-invitation`

- a message with an invitation shows the event in a card above the text (the frame of the bounce and code cards): its
  title, when, where, the organizer, and Open in Calendar

## 26. A brand logo (BIMI)

Screenshots: `read-11-logo`

- a sender whose logo the server passed has it beside the header

## 27. The folder list of one account

Screenshot: `folders-6-one-account`

- the Inbox is the first row of the tree, Flagged the second, then the account's other folders (Sent Items, Drafts, Archive and the rest)
- there is no row for the account: no heading, nothing to collapse at the top
- the Inbox holds no folders of its own: a folder the server keeps in the Inbox is listed a level up, after Flagged
- right-clicking the Inbox gives the folder's menu, ending with Account Properties (there is no heading to offer them); no other account commands; File > Accounts and the Tools menu have the account's
- New Folder with Flagged selected makes the folder at the top of the list
- Flagged has no right-click menu: its messages are of every folder

## 27a. A folder of many pages (Linux)

Screenshot: `many-1-pages`

A folder Many of 950 messages, more pages than the list keeps; three of its oldest flagged. GTK reads every row of a list drawn again, which once pushed its first page out for good (a blank list whose rows opened nothing).

- from Flagged, with a message of it read, back to Many: as many rows as the core lists, the first ones filled
- its top row selected opens its message
- folders clicked in a row before their lists come, then Many: the same
- after a sync reads the list again: the same
- row 930, scrolled to, gets its page and opens its message
- Many is deleted again

## 28. An AI agent

Screenshots: `agents-1-before`, `agents-2-connect`, `agents-3-after`, `agents-4-send`, `agents-5-outbox`, `agents-6-window`, `agents-7-unsubscribe`, `agents-8-draft`, `agents-9-reads`, `agents-10-terminal`, `agents-11-bulk`, `agents-12-undo-since`, `agents-13-invitation`

The test's agent is `scripts/ui-e2e/agent.mjs`, run from a copy of Node.js named "My AI agent": it starts the app's `--mcp` relay as an agent host would, and runs one conversation through it. Two new unread messages are added first.

- a program whose agent connects for the first time is asked about
- the question names the program
- reading and organizing are offered, sending is not
- allowed, the agent connects
- with the tools of what it may do
- it reads a message as text, told it is the sender's, without marking it read
- it marks two messages read
- on the server
- and in the window at once
- a message the agent wants to send is shown to the user first
- every recipient by address, the new ones marked
- with a warning about the new address
- Send waits a moment before it can be pressed
- the agent learns the user said yes
- it waits in the Outbox, where it can still be deleted
- Tools > AI Agents opens
- it lists the program and what it may do
- and what its agent did, newest first: the flag's colour and the watched conversation among it
- what it read is one row of its program for the hour ("Read 1 message and looked at message lists once"), with no Undo
- opened (selected on Windows, a disclosure triangle on the Mac, an expander row on Linux), it lists each subject it read and each list it looked
  at, never what a message says
- Undo takes the message back
- and the Outbox is empty
- Clear asks first and empties the log (Windows: at the end of the pseudo-language's step, after the rows were checked in
  German and in the pseudo-language)
- the cleared send still counts against what the agent may send (the store's log keeps it, hidden)
- the agent writes a draft in Markdown
- opened, it says which agent wrote it and asks to check the recipients and the text
- its Markdown is formatted
- the agent asks to unsubscribe from two mailing lists: one question lists both senders and where the requests go
- each list shows its sender's address first and whole, the name apart, so a name can not hide it
- Don't Unsubscribe is the default
- the agent learns the user said no, and no list was asked
- an agent started from a terminal (a program called Terminal starting the relay; on Windows a copy of Node.js called
  WindowsTerminal) is asked about as "Programs started
  from Terminal" (the Mac) or "Programs started from a terminal (Terminal)", which share what is allowed, and told
  that `--name` gives one an access of its own
- the list of programs names it so
- the test adds two unread "Club newsletter" messages and an invitation "Invitation: Roadmap review", then lets the
  agent go on (the file `OUT.bulk`)
- the agent answers the invitation: the Send question shows the line of what it answers, above the text
- and has no Edit First; Don't Send is the default
- answered Send, the agent learns it was sent, and the invitation's status is unchanged until the answer has gone
- the agent's dry run counts the two newsletters and changes nothing; with its token it marks both read, on the server
- the agent takes its change back (undo_my_change): both are unread again
- its second change of the two is one row of the log ("Marked 2 messages read (search: ...)") with one Undo
- Undo Since, with the program selected, asks "Take back what this program did:" with the spans, In the last 15
  minutes first
- a span picked, it asks with the count of the changes it would take back; Cancel is the default
- Take Back takes them back and says what it did, and what it left, in a message box
- the log shows the change taken back, and the newsletters are unread again

## 29. Marking all read

Screenshots: `organize-5-all-read`

- the Inbox has unread messages
- Edit > Mark All Read: none unread in the folder
- and none on the server

## 30. Dragging a message onto a folder

- a message dragged onto Archive is moved there
- and out of the Inbox
- and out of the list
- with Ctrl it is copied there
- and stays in the Inbox
- dropped on its own folder, it stays

## 31. Several messages

Screenshots: `select-1-several`, `select-2-undo`

- Ctrl+click (Command+click on the Mac) adds two more messages: three are selected
- the reading pane says 3 messages are selected, and how many of them are unread
- the status bar says 3 selected
- Reply is off for several, Mark as Read is on
- Mark as Read marks the three read on the server
- Move to Folder moves the three to Archive
- and out of the list
- the status bar says they were moved to Archive
- Edit > Undo Move brings them back to the Inbox
- and on the server
- Select All selects every message of the list
- one message selected again is shown in the reading pane

## 31a. Many messages at once

Screenshots: `many-1-refused`

In a folder of its own, Bulk, with a few messages made on the server, and a folder Gone that another client deletes (through ImapKit's REST API) before the app hears of it.

- a folder click on a big list highlights its row at once, the old list dimmed until the new one is drawn
- Reply opens the compose window with the reply, made off the window thread
- a move to Gone comes back: a bar over the list says so in the core's words, "The server did not move N messages to Gone, so they are back in Bulk: " and the server's reason
- the status bar no longer says they moved
- the messages are back in the list
- and selected again, all of them (by subject), in sight
- the bar's close button hides it
- Select All then Delete empties the list
- the status bar says how many moved to Deleted Items
- and the server has them there, each once

## 32. Messages as files

Screenshots: `files-4-drag-out`, `files-5-forward`, `files-6-drop-in`

The system's drag and file panels run outside the app: each test gives the drop and the panels their answer through the platform's own drag data (what Explorer, Finder or the file manager would read from it).

- three messages dragged out of the list become three .eml files where they are dropped, named after their subjects
- with what each message is, byte for byte
- one not downloaded yet is downloaded for it
- Save As with three selected asks for a folder and saves the three there, never over a file that is there
- Forward with three selected writes one new message with the three attached as .eml files
- its subject is the first one's, with Fw:
- .eml files dropped onto Archive in the folder tree are put in it, on the server
- a file that is not a message is turned away

## 33. Flag colours

Screenshots: `flags-1-colors`

- Message > Flag has the seven colours of Apple Mail and Clear Flag
- Orange flags the message orange: `\Flagged` and `$MailFlagBit0` on the server
- the flag column shows it in orange
- Blue on two selected messages flags both blue: `$MailFlagBit2`
- a message flagged purple by another program (Apple Mail) shows a purple flag
- Clear Flag takes the flag and its colour away on the server

## 34. Junk and not junk

Screenshots: `organize-7-junk`

- the toolbar has Junk in the Inbox
- Junk moves the message to Junk E-mail
- and out of the Inbox
- in Junk E-mail the toolbar has Not Junk in its place
- the search field is still drawn over the toolbar (edge $edgePixel, inside $insidePixel)
- Not Junk moves it back to the Inbox

## 34a. Archive

Screenshots: `organize-8-archive`

- Archive is on for a message of the Inbox
- Archive moves the message to Archive on the server
- and out of the Inbox
- the status bar says it was archived
- Undo puts it back in the Inbox

## 34b. Empty Folder

Screenshots: `organize-9-empty`

- a message is put into Junk on the server
- Empty Folder asks first, saying how many go
- Junk E-mail is empty on the server
- and in the list

## 34c. A message in a window of its own

Screenshots: `read-16-window`

- Enter on a message of the Inbox opens it in a window of its own, titled with its subject
- the window shows the message, and it is marked read on the server
- Next shows the message after it in the list, and the title follows
- Previous goes back
- Reply in the window opens a reply to that message
- closing the window leaves the main window as it was

## 34d. Reading with the keyboard

Screenshots: `read-17-find`, `read-18-go-to`

- Next Message selects the message below in the list, Previous Message the one above
- (Windows) three hundred messages shown one after the other this way leave the app's USER and GDI objects as they were (each process has 10,000 of each)
- Next Unread Message selects the next unread message
- with none left in the folder it asks to go on to the next folder with unread mail, and Yes goes there
- Go to Folder shows the folders of every account, and typing narrows them
- choosing Sent Items there shows Sent Items
- Find in This Message finds a word of the message shown, and says when it is not there

## 34e. Conversations

Screenshots: `threads-1-collapsed`, `threads-6-conversation-line`, `threads-2-one-row`, `threads-3-options-off`

- three messages of one conversation (replies naming the first in References) are put into the Inbox on the server, the first read
- the Inbox lists the conversation once, with the count of its messages and of the new ones ("(3, 2 new)"), bold while one is unread
- the row shows the sender of its oldest unread message
- selecting it shows the whole conversation in the reading pane at that message, as a stack of the platform's own controls: over it the subject, how many messages and who wrote; the unread ones open, each a frame of its own as tall as its message with its sender, recipients and date, the read one folded to its row; the oldest unread one selected
- each frame shows its own message
- after a moment on screen, the unread messages it showed open are read on the server
- a click on the read message's row opens it and selects it (`threads-6-conversation-line`)
- a click on an open message selects it and folds nothing; its arrow folds a message, the selection staying (or moving to the nearest open one when it was the selected one)
- a frame's own Reply selects its message and opens the reply to it
- File > Print Conversation prints all three messages
- the row never expands: its + box (Windows) or chevron (the Mac, Linux) is a mark, not a control (the Mac and Linux check it takes no click of its own), and Right (and Left on the Mac and Linux) leave it one row, selected (`threads-2-one-row`); the reading pane shows every message of the conversation
- a reply of it shown from elsewhere (Next Unread on Windows, Show Message on the Mac and Linux, as a notification or the bounce link does) selects the conversation's row, and that reply in the reading pane's stack
- Mark Read on the conversation's row marks all three read on the server
- with Group messages by conversation (Options, Reading page) turned off, the list has the three messages each on a row of its own
- turned on again, the conversation is one row again

## 34e2. A long conversation

Screenshot: `threads-7-long`

- twenty messages of one conversation (dated in 2025, the last one unread) are put into the Inbox on the server
- selecting it shows the first message, one row for the sixteen read ones in the middle ("16 more messages"), the last two read ones and the unread last one open
- a click on that row lists every message
- View > Open All Messages opens every message at once (within five seconds), and only the bodies near what is seen are made
- View > Previous Message in Conversation selects the one before, Next Message in Conversation the one after
- View > Fold All Messages folds every message but the selected one
- the messages are taken away from the server again

## 34e3. A message's details

Screenshots: `read-header-details-folded`, `read-header-details`, `read-header-details-conversation`

- a message "Everyone at the shop" to eight people with long names, a Received line of the provider (`by mx.inboxclassic.test with ESMTPS`, TLS 1.3) and its verdict that `shop.example` signed it, is put into the Inbox on the server
- opened, the line under its sender (to whom and when) is cut short
- a click on the line opens the details in the header: everyone it is to in full (the last recipient's address shown), Delivery "Encrypted in transit (TLS 1.3)" and Signed by `shop.example`; the line says Hide Details
- clicked again, the details fold back into the line
- a reply comes into its conversation; with every message open, the line of the frame that is not selected opens its details too
- the messages are taken away from the server again (Windows)

## 34f. A message that bounced

Screenshots: `bounce-1-failed`, `bounce-2-delayed`, `bounce-3-list`

- a message is put into Sent Items on the server, and a delivery report saying it could not be delivered to one recipient (the mailbox does not exist) into the Inbox
- the report's row in the Inbox has the undelivered mark in the attachment column's place
- opening it shows the card above the message: not delivered, the recipient, why and what to do
- the card's Details show the server's own words
- Show the message that bounced selects the message in Sent Items
- a notice that delivery is delayed shows the amber card, saying it is still being tried
- searching for `is:bounce` finds the two notices and nothing else

## 34f1. Emoji reactions

Screenshots: `reactions-1-list`, `reactions-2-header`, `reactions-3-menu`

- a message "Furniture" from Kate Kalda, then her Gmail reaction (👍, with the provider's verdict for her domain) as a reply to it
- the reaction email is not in the Inbox list and is read on the server
- the original's row shows the 👍 badge after its subject
- selected, its header has Reactions: with "👍 Kate Kalda"
- the chip's menu has Open Reaction Email and Show as Email; Show as Email lists the reply again and the chip goes

## 34f2. A one-time code

Screenshots: `otp-1-card`

- three read messages are put into the Inbox, dated hours ago: one with a code in its text, from a domain the provider's
  Authentication-Results say signed it (`dkim=pass`); one with an `OTP-Token` header for a domain that signed it; one
  with a code in its text and no verdict
- opening the first shows a card above it: "Code from" the sender's domain, the code, where to enter it, and that it has
  probably expired (it is older than an hour)
- Copy on the card puts the code on the clipboard, and the status bar says so; a sync in the background (the timer's)
  leaves those words, as a sync replaces only its own ("Checking", "Done")
- the second's card has the header's code and the domain of its origin
- the third has no card
- Options (Settings on the Mac, Preferences on Linux), General page, has Show sign-in codes in new mail notifications,
  off at first, under Notify me when new mail arrives; turned on, the core is told (the core's own test checks that the
  notification then names the code of fresh, signed mail and not of unsigned mail)
- with Notify me when new mail arrives turned off, the codes control is disabled (insensitive on Linux) and keeps its
  value; turned on again, it is enabled

## 34g. Watch and Ignore Conversation

Screenshots: `threads-4-watch`, `threads-5-ignore`

- the list has no Watch or Size column, and Subject is its widest column
- Message > Watch Conversation on the conversation of 34e checks the menu item, in the Message menu and in the message's
  right-click menu
- a new reply to it is put into the Inbox on the server, and it is announced (the notification says the conversation is
  watched)
- Watch Conversation again takes the check marks away
- Message > Ignore Conversation (K in the list) on another conversation turns its row grey, checks the menu item in both
  menus, and marks its messages read on the server
- a new reply to it is put into the Inbox on the server: it arrives read on the server, without a notification
- View > Hide Ignored Conversations leaves the ignored conversation out of the list; turned off again, it is back

## 34g2. Pictures from trusted senders

Screenshots: `pictures-2-trusted`, `pictures-2-unconfirmed` (Mac, Linux), `pictures-3-options`

Two HTML messages with a picture on the internet from news@shop.example: one whose Authentication-Results (from the
account's provider) say DKIM and DMARC passed for shop.example, one whose say they failed:

- the confirmed one's pictures bar offers Always from news@shop.example and from everyone at shop.example; the other's
  menu says, greyed, that the sender could not be verified, and its bar has no second line
- Always from everyone at shop.example: the confirmed one shows its pictures without the bar, the forged one still has it
- Options (Reading page), Trusted Senders, lists the trusted sender; Remove takes it out
- on Windows, Cancel in Options brings the removed sender back (Cancel undoes everything, trusted senders included);
  removed again and OK, it stays removed
- "Download pictures in all messages" (Reading page) on: the forged one's pictures load; off again

## 34g2a. Messages downloaded ahead

Screenshot: `download-1-options` (the Downloading page)

The test turns downloading ahead off at its start (Only when opened, before the first account), so the
steps that open messages see them downloaded then; the core's own tests check what is downloaded ahead.

- Options (Settings on the Mac, Preferences on Linux), Downloading page, has Download messages in advance, at Only when
  opened, and Storage limit per account, at 1 GB, with what they mean under them
- Recent messages up to 1 MB chosen is still chosen when Options opens again; Only when opened is chosen again after

## 34g3. Unread only

Screenshot: `list-unread-only`

- View > Hide Read Messages (or the toolbar's filter button) in a folder with read and unread mail: only the unread
- a message opened, and so read, stays in the list; another folder and back: it is gone
- turned off, every message is back

## 34g4. The folder list hidden

Screenshot: `layout-3-folders-hidden`

- the folder list starts beside the messages, View > Folder List checked
- View > Folder List (F9) hides it, and that is kept for the next start; the messages and the reading pane take the
  width
- a folder is still chosen while it is hidden: the folder button's popover on Linux, Go to Folder on Windows and the
  Mac
- the toolbar's sidebar button (Folders on Windows) or View > Folder List brings it back

## 34g5. The column layout

Screenshots: `layout-1-columns`, `layout-4-sort`, `layout-5-conversation`, `layout-2-automatic`

The test pins View > Layout > Classic at its start, so every other step's screenshot is of the classic layout.

- View > Layout > Columns: the message list stands beside the reading pane; its rows have three lines (who and when,
  the subject and its marks, the first words of the message), and a message whose text is known shows its first words
- View > Sort By > Subject: the Sorted by button above the list says Subject and the order changes; Date again
- a conversation in the column layout stays one row: Right opens nothing, and a click anywhere on the row (its start,
  middle and end) only selects it
- View > Layout > Automatic: a window 1500 wide shows the column layout, 1100 wide the classic one; the status bar
  says the column layout note once
- View > Layout > Classic: back as before

## 34g6. Senders' pictures in the column layout

Screenshot: `pictures-4-list`

- in the column layout, a message whose provider confirmed the brand's logo (BIMI and DMARC pass) shows the logo in
  its row; a message without one shows the sender's initials on a quiet fill
- the logo is downloaded once, when a row first shows it
- "Show senders’ pictures in the message list" (Options, Reading page) off: the rows have no pictures; on again

## 35. Folders

Screenshots: `folders-2-tree`, `folders-3-delete`, `folders-4-inbox`

- $title asks for a name
- New Folder makes Archive/Projects on the server
- and it is in the tree
- Rename renames it on the server
- deleting a folder asks first
- and Yes deletes it on the server
- renaming the Inbox is refused with the reason

## 36. Closing a message that was written

Screenshots: `write-6-close`

- closing asks before throwing the text away
- No closes it
- without saving it

## 37. An e-mail link

Screenshots: `write-18-mailto`

- a second start with a mailto: link hands it over and ends
- the running app opens a new message from it

## 38. Completing an address

Screenshots: `write-17-complete`

- typing in To lists the people it may be
- with someone heard from
- while an input method composes, Enter and the arrows are its own and take no address (Linux, its composition as GTK
  says it; Windows' edit control sees no key of a composition, AppKit gives them to the input method first)
- Enter takes the first, with a comma for the next
- and closes the list

## 39. A signature

Screenshots: `signature-1-editor`, `signature-2-new`, `signature-3-reply-left`

- File > Accounts opens the accounts
- Signature opens the signature editor of the account
- titled with the account
- the signature editor takes typing
- OK saves it and closes the editor
- a new message takes typing above the signature
- the message went with the signature
- a reply takes typing
- a reply has the signature above the quote

## 39a. The Address Book

Screenshots: `contacts-1-book`, `contacts-2-person`, `contacts-3-group`, `contacts-4-pick`, `contacts-7-sender-added`, `contacts-5-import`

- Tools > Address Book (Ctrl+Shift+B) opens the Address Book, empty, with New Contact, New Group, Properties, Delete and Write To
- New Contact opens Contact Properties, with no encryption keys section until the contact has an address
- with Mary Smith's first and last name and two addresses, mary@example.com and mary.smith@work.example, the first the default
- OK saves the contact and the book lists it: Mary Smith, mary@example.com
- the find box finds her by "smi" and lists no one for "zed"
- New Group opens Group Properties
- named Team, with Mary Smith from Select Members and dave@example.com typed
- OK saves the group, and it is listed on the left with its two members
- in a new message, To opens Select Recipients
- it lists the group and the contact
- the group and the contact picked with To -> go to the message's recipients
- OK puts them in To: Mary Smith <mary@example.com>, dave@example.com, each address once
- typing "tea" in Cc offers the group by its name
- taking it puts its members in Cc
- the message is closed without saving
- Add Sender to Address Book (Tools, and the message list's right-click menu) on a message adds its sender to the book, the status bar says so, and the new contact opens at once: its name shown is the sender's name whole (first and last name empty), its address the sender's (`contacts-7-sender-added`); Cancel closes it and the contact stays in the book
- and again says the sender is in the Address Book already, without a second card, and opens that contact
- File > Import Address Book reads a vCard file of two contacts, Mary Smith (mary@example.com) and John Doe (john@example.org)
- it says it added 1 and skipped 1 already in the Address Book
- and the book lists John Doe beside Mary Smith and Sender
- File > Export Address Book writes a vCard file
- with Mary Smith, John Doe and Sender in it
- Delete in the Address Book asks first, then removes the selected contact

## 39b. A contact's picture

Screenshots: `contacts-6-picture`, `pictures-5-contact`

- Contact Properties has a picture well with Choose; a PNG chosen shows in it, and Remove appears
- a message from that contact's address, which the provider confirms comes from its domain, shows the contact's picture
  in its row of the column layout and in the reading pane
- a forged message from the same address (the provider's check failed) shows the initials, not the picture
- Remove takes the picture away again

## 40. A Gmail address

Screenshots: `account-5-app-password`, `account-6-gmail`

- without it, Gmail wants an app password, and that is said
- with Google turned off, a Gmail address goes to the app password way
- its servers were found

## 41. A wrong password

Screenshots: `trouble-1-password`

The second account is on a second ImapKit server (`second` in the harness configuration), as ImapKit's users share one mailbox.

- a refused password is asked for again
- the status bar says why
- with the right password typed, the account syncs

## 42. All Inboxes

Screenshots: `all-inboxes-1-list`, `all-inboxes-2-menu` (not yet on the Mac: the test checks the menu's items there without a picture of it)

- All Inboxes is at the top of the tree, then Flagged, then each account's heading
- the Inbox of each account is under All Inboxes only: an account's heading lists its other folders, without Sent Items and Drafts (step 42d)
- it lists the mail of both accounts' Inboxes
- newest first, the two accounts' messages among each other
- the Account column names the account of each
- the status bar counts both Inboxes
- its right-click menu has Mark All Read alone
- a reply goes from the account of the message
- the Mac and Linux: an e-mail link handed over with a message's account (a message window's Unsubscribe by mail) goes from that account, not from the account of the message shown; Windows' message window passes its message's account the same way
- Mark All Read marks both Inboxes read on the servers

## 42a. All Inboxes by account, account names, the account's menu

Screenshots: `all-inboxes-3-accounts`, `account-menu`, `folders-5-collapsed`

- the first account kept the account name Add Mail Account offered from its address ("inboxclassic.test"); the second was named "Work" there
- All Inboxes has a row for each account under it, in the accounts' order, named as the account is
- each row shows its Inbox's unread count
- the second account's row lists that account's Inbox alone (the first account's message is not in it)
- the title names the Inbox and the account ("Inbox - " and the account's name)
- All Inboxes again lists both accounts' Inboxes
- the second account's row under All Inboxes has Account Properties at the end of its right-click menu; it opens that account's Properties, whose Account name field is filled with its name; set to "Second", the account's heading, its row under All Inboxes and the title ("Inbox - Second") say "Second"
- the first account's right-click menu has Send and Receive, Mark All Read, New Folder and Properties
- its Mark All Read marks every folder of the first account read on the server, the second account's mail stays unread
- its Properties opens that account's Properties
- the Mac and Linux: the account is a heading over its folders, which can not be selected (the arrow keys pass it by); Windows keeps Outlook Express's tree, where the account is an item that can be selected (it lists nothing)
- an account collapsed (a click on the heading on the Mac and Linux, the tree's button on Windows) shows the unread messages of the folders it hides (`folders-5-collapsed`); expanded again, the count goes back to the folders

## 42b. Omarchy's title bar (Linux)

Screenshot: `omarchy-1-floating`

A Hyprland of the test's own (its two sockets, the main window in its list of windows):

- with the main window tagged as Omarchy tags a window on a floating workspace, whose title bar has its own close, maximize and minimize buttons, the header bar shows no window buttons of its own
- told the window was tiled again (an event, then a list without the tag), the header bar has its buttons back

## 42b1. The Omarchy theme (Linux)

Screenshots: `omarchy-1-theme`, `omarchy-2-theme-switched`

A theme file of the test's own in place of Omarchy's `~/.local/state/omarchy/current/theme/colors.toml`, with
Appearance at System default:

- Catppuccin (dark): the windows are dark in its colours, and a written message shown dark takes its background, text
  and link colours (`omarchy-1-theme`)
- the file switched to Catppuccin Latte while the app runs: within moments the windows are light in its colours
  (`omarchy-2-theme-switched`)
- Dark in Preferences: Adwaita's dark, the theme let go; System default again: the theme again
- the file gone: the windows are the system's and the messages the core's own colours again

## 42b2. Omarchy's mail keys (Linux)

Screenshots: `omarchy-3-mail-keys`, `omarchy-4-mail-keys-question`

A key bindings file of the test's own in place of `~/.config/hypr/bindings.lua`, with one binding of the user's:

- Preferences > General has the switch "Open Inbox Classic with Super+Shift+E", off
- on: the file ends in the marked block (Super+Shift+E opens Inbox Classic, Super+Shift+Alt+E a new message), the
  user's own line kept, and the file as it was is kept beside it (`omarchy-3-mail-keys`)
- off: the file is byte for byte as it was
- with the keys free, the question asked once Inbox Classic is the default mail app ("Open Inbox Classic with
  Super+Shift+E?", Not Now or Use the Keys; `omarchy-4-mail-keys-question`): Use the Keys gives them to Inbox Classic
- with a line of the user's own that binds Super+Shift+E, the switch is greyed and says the user's own key bindings
  use the keys
- off Omarchy (no bindings file), there is no such switch

## 42c. The accounts' order

Screenshot: `all-inboxes-4-reorder`

With the two accounts of 42a:

- the second account dragged above the first (or Move Up on its menu): All Inboxes lists its row first, and its heading comes first in the tree
- Move Down on its menu puts it back: the first account first again in both places
- Move Up is greyed for the first account, Move Down for the last

## 42d. All Sent and All Drafts

Screenshots: `all-sent-1-list`, `all-drafts-1-list`, `all-drafts-2-open`

A message is in each account's Sent Items and a draft in the first account's Drafts.

- All Sent and All Drafts follow All Inboxes, before Flagged, closed at first; opened, each has a row per account named as the account is
- the account headings list neither Sent Items nor Drafts
- All Sent lists both accounts' sent messages, newest first, with the To column and the Account column
- the row of one account under All Sent lists that account's Sent Items alone, and the title says "Sent Items - " and the account's name
- All Drafts lists the draft, and opening it opens the compose window from the first account, with the draft's text
- All Sent and All Drafts have no right-click menu; the rows under them have the folder's menu
- a folder chosen while the row above it is closed (Go to Folder picks the first account's Sent Items with All Sent closed) is shown: All Sent opens and the row is selected
- with one account there is no All Sent or All Drafts: Sent Items and Drafts are the account's own folders

## 42e. A large new account

Screenshots: `new-account-1-folders`, `new-account-2-downloading`, `new-account-3-done`

A third account on an ImapKit of its own (`node harness.mjs` with `{"fill":{"INBOX":1500},"script":[...]}`): 1,500 messages in its Inbox, the first summary FETCH (`UID FETCH` with `ENVELOPE`) held 15 seconds at the server and each later one 5 seconds, so its first download takes a while. Added as the other accounts are:

- the account's folders are in the tree, and its Inbox under All Inboxes, before any of its messages is downloaded
- only the folder downloading now and the account's heading carry the quiet downloading mark (a sync glyph on Windows, a small spinner on the Mac and Linux, `PeTreeRow` `download_running`), the row under All Inboxes following its Inbox; folders waiting their turn show no mark, their tooltip saying they wait (`download_tooltip`)
- its Inbox chosen while it is still empty says "Downloading messages…" in the middle of the list with the note that messages appear newest first, the core's words (`pe_list_download` `title` and `note`) (`new-account-1-folders`)
- once the first batch is in, the list shows the newest 500 ("Message 1500" first), the bar over the list says "Downloading messages: 500 of 1,500" with a progress bar at a third, and the status bar says the account's progress (`pe_download_status_text`) (`new-account-2-downloading`)
- once every folder is downloaded the bar, the marks and the status bar's progress are gone, and the list has all 1,500 (`new-account-3-done`)
- the account is removed again: the tree is as it was before the step

## 43. Moving between accounts

Screenshots: `move-1-dialog`, `move-2-accounts`

With the second account still there:

- Move to Folder shows the folders of both accounts in a tree, with a filter box
- the folder the message is in is shown but can not be chosen
- the button says Move
- typing in the filter narrows the tree to the folders that match
- a message of the first account moved to the second account's Archive leaves the list at once
- the status bar says how far the move is
- it is in the second account's Archive on its server, with its flags
- and gone from the first account's server
- Edit > Undo Move brings it back to the first account
- Copy to Folder copies a message to the second account's Archive and keeps it in the Inbox
- the next Move to Folder offers Archive of the second account under Recent
- a message dragged onto a folder of the second account is moved there

## 43a. Messages in dark mode

Screenshots: `dark-0-appearance` (the Mac and Linux), `dark-1-plain`, `dark-2-written`, `dark-3-newsletter`, `dark-4-cards`, `dark-5-compose`, `dark-6-switch-off`, `dark-7-light`, and on Windows `dark-7-windows` (Windows takes `dark-1-plain`, `dark-2-written`, `dark-3-newsletter`, `dark-4-cards`, `dark-5-compose`, `dark-6-switch-off` and `secure-13-dark` in its dark pass below)

Three messages added to the Inbox (read, dated before the others): a plain one, one written in a mail program (a text color too dark for a dark background, a red one, a link, a quote) and a receipt with backgrounds of its own. Settings' "Show messages on a dark background in dark mode" is on at first. On the Mac and Linux, Settings > General > Appearance offers System default, Light and Dark, the system's chosen, the switch for dark messages under it; Dark is chosen there (`dark-0-appearance`) and draws the app dark:

- the plain message is shown on a dark background, its document carrying both looks (`color-scheme: light dark`), so a change of the system's appearance needs no reload
- the written message is dark too: its two too dark text colors are marked (`data-pe-dark`) and lightened, the red one is not, and its quote is folded under the dark "..." button
- the receipt stays light, as it was designed (`color-scheme: light`, a white background)
- the newsletter of step 4 in the dark window: its banner drawn by Inbox Classic in its place (Linux, `dark-3b-pictures`)
- the delivery report of 34f shows its card dark, Details open
- a reply to the written message is written in a dark editor, and what is written carries no colors
- the switch turned off in Settings, General pane: the written message shown is made again, light on white in the dark window, its colors as sent
- Light chosen: the app light whatever the system uses, the switch for dark messages disabled (`dark-7-light`); System default again follows the system
- the switch on again and the system's appearance back, for the steps after this one

On Windows a dark pass at the end of the run (`DarkPass` in `ui-e2e.ps1`; `-Only dark-mode` runs only the account, the
first sync and it): the app mode of whoever runs the test is kept, set to dark with `reg.exe` (`AppsUseLightTheme` 0) and put
back at the end, also after a run stopped midway. The app started again in dark mode, the passwords asked for again
(`dark-win-logon`, dark), a conversation of two, a newsletter with backgrounds of its own, a plain message, the written
message and the sign-in code of the steps above, and a signed message (`secure-signed.eml`) added.
Each check samples the screen's pixels: a dark surface has a median brightness under 70, its words a pixel over 170.

- the main window with the conversation's cards (`dark-7-windows`): the title bar, the menu bar, the command bar, the
  folder tree, the message list and its header, the status bar and the cards dark, their words light
- the plain message's body dark (`dark-1-plain`), the newsletter's light (`dark-3-newsletter`), Enter opens the message
  in a dark window of its own (`dark-win-message-window`), the folder tree's menu is dark (`dark-win-menu`)
- writing: the To and Subject fields and the editor dark (`dark-5-compose`)
- Options' General page dark, its tabs and a check box too, the appearance the system's, "Show messages on a dark background" on
  (`dark-win-options`); Add Mail Account (`dark-win-account`), the Address Book (`dark-win-address-book`), Encryption
  Keys (`dark-win-keys`) and the help, its contents and its topic (`dark-win-help`) dark
- dark messages turned off in Options: the message's body light, the windows still dark (`dark-6-switch-off`); on again
- the app mode back to light while the app runs: the list light at once (`dark-win-light-again`); dark again
- Options > General > Appearance: Light while Windows is dark draws the app light, the list too, the switch for dark
  messages disabled (`dark-7-light`, `dark-7-light-main`); System default follows Windows' dark app mode again

## 44. Accounts

Screenshots: `accounts-1-list`, `accounts-2-properties`, `accounts-unexpected`, `accounts-3-after`

- File > Accounts lists the accounts
- both accounts are listed
- Properties shows the settings
- with the IMAP port as it was saved
- OK closes Properties
- the new name is saved
- Remove (or Delete) asks first
- and removes it
- the account leaves the tree
- All Inboxes goes with the second account, and the tree is the one account's again: the Inbox first, then Flagged, no heading

## 44a. An account that is not signed in

Screenshots: `status-1-sign-in`, `status-2-cancelled`, `status-3-oauth`, `status-3b-properties` (not yet on Windows), `status-4-admin`, `status-5-other-address`, `status-6-cannot-connect`, `status-7-fixed`, `status-8-compose`, `status-9-outbox`, `status-10-not-connected`, `status-11-properties`

- ImapKit refuses the account's password: Send/Recv asks once for the password; Cancel leaves a warning mark on the account's row (its Inbox when it is the only account) with the reason as its tooltip, a bar over its list (the account is not signed in, its mail may be out of date) with Enter Password, and the status bar saying the account needs a sign-in, not Done
- the next Send/Recv asks nothing more, and the mark, the bar and the status bar stay
- Compose from the account notes under From that it is not signed in; Send keeps the message in the Outbox, which gives the same reason
- Enter Password with the new password signs it in: the mark and the bar go, the status bar says Done (nothing on Windows, whose idle status bar is empty)
- the OAuth account's refresh token revoked: the bar offers Sign In Again, which signs in through the browser (the test's sign-in page) and takes the mark away
- the token endpoint answers 503: no mark (not a refused sign-in)
- ImapKit answers the OAuth account's sign-in with Microsoft's "User is authenticated but not connected": no dialog and no mark after one sync (not IMAP turned off); after two the quiet gray mark, whose tooltip ends with the last error ("Last error (time): ... User is authenticated but not connected."), the bar with Try Again and the last error under its words, Sign In Again on (Tools, and the account's Properties, which show the last error too); the rule taken away, the account connects again
- while the OAuth account needs a sign-in, its Properties (the Mac: File > Accounts) offer Sign In Again, on, and show the last error
- the token endpoint answers AADSTS65001: the bar says the administrator must allow Inbox Classic, with Copy Link for Administrator, and no Sign In button
- the browser signs in as another address: the bar names it and offers Try Again, which asks for the provider's account picker
- the server closes every connection: after two failed syncs a quiet gray mark and a bar with Try Again; the server back, Try Again takes them away
- the tray (the Dock on the Mac) shows the warning while an account needs a sign-in

## 45. Sign-in apps

Screenshots: `signin-1-apps`, `signin-2-google-preset`, `signin-3-check` (not yet on the Mac, not yet on Linux), `signin-4-editor` (not yet on Linux), `signin-5-apps-added`, `signin-6-first-page` (not yet on the Mac, not yet on Linux), `signin-7-why` (not yet on the Mac, not yet on Linux), `signin-8-more` (not yet on the Mac, not yet on Linux), `signin-9-waiting`, `signin-10-added` (not yet on the Mac, not yet on Linux), `signin-11-in-use` (not yet on the Mac, not yet on Linux), `signin-12-toggled`, `signin-13-properties` (not yet on the Mac, not yet on Linux), `account-5b-browser-sign-in` (not yet on the Mac, not yet on Linux)

- File > Accounts > Sign-in Apps opens the sign-in apps
- the built-in Microsoft and Google clients are listed
- Microsoft is on and Google off out of the box
- a built-in client can not be edited or removed
- a built-in client says what it is
- Add opens the sign-in app editor
- Fill in for Google fills in its issuer
- its servers, and the redirect URI to register
- the redirect URI follows the issuer
- OK saves the sign-in app
- it is listed, turned on
- Sign in with Google is shown turned off
- Sign in with Microsoft works
- the reason is under it, without hovering
- Why? says why it is off
- More sign-in options opens a menu
- with the sign-in app, a separator and Add a sign-in app
- the provider sends the browser back to the app, which says it is signed in
- the account signed in to is added, and its folders sync with the token
- a sign-in app an account uses is not removed, naming the account
- Google turned on, the sign-in app off
- Sign in with Google works once turned on
- a sign-in app turned off is left out of More sign-in options
- a Gmail address is offered Sign in with Google

## 45a. Settings and accounts to another computer

Screenshots: `setup-1-export`, `setup-2-passphrase`, `setup-3-import-choose`, `setup-4-imported`, `setup-5-first-run` (taken in step 1, before the first account is added)

- before the first account, Add Mail Account offers to import settings and accounts from another computer (opened and cancelled)
- File > Export Settings and Accounts lists the parts, all chosen, with the passphrase off and the words of what a passphrase adds
- a passphrase shorter than 8 characters, or typed differently the second time, is refused with words
- with a passphrase the file is written encrypted (an OpenPGP message), and the window says what it holds
- File > Import Settings and Accounts on that file asks for the passphrase; a wrong one is refused with words
- the right one shows what the file holds: the accounts (both marked as already here), the contacts, the rules and the other parts, with when and by which version it was saved
- a contact deleted before importing Contacts alone comes back; the accounts are left as they are, and the summary says what was added and skipped

## 45b. Settings sync

Screenshots: `sync-1-off`, `sync-2-where`, `sync-3-start`, `sync-4-on`, `sync-5-computers`, `sync-6-history`

- while sync is off, the Sync page of the settings says what sync is for and offers Set Up Sync, nothing else
- Set Up Sync asks where to keep the vault (a folder, or S3-compatible storage), Next off until a folder is chosen
- an empty folder asks for a new sync passphrase twice, the name of this computer and what to sync (everything on)
- Turn On Sync closes the dialog; the first sync writes the vault (`vault.json` and this computer's folder) into the folder
- while on, the page shows where it syncs through and as what computer, how the last sync went, Sync Now, Computers, History, Turn Off Sync and what to sync
- a second computer (another core sharing the folder) is refused with a wrong passphrase, joins with the right one and gets the account
- a contact added on the second computer arrives on Sync Now
- Computers lists both; History says no change was replaced
- Turn Off Sync asks first, then the page offers Set Up Sync again

## 46. Options and the language

Screenshots: `options-1-language` (the General page), `options-2-reading` (the Reading page), `options-4-encryption` (the Reading page's Encryption group, both switches), `lang-1-german`, `lang-1b-german-form`, `lang-1c-french-form`, `lang-2-pseudo-main`, `lang-3-pseudo-form`; for long words, not features: `lang-4-pseudo-options`, `lang-4b-pseudo-options-reading`, `lang-4c-pseudo-options-downloading` (Windows, the Mac), `tour-<language>-5-preferences`, `tour-<language>-5b-preferences-reading`, `tour-<language>-5c-preferences-downloading` (Linux)

- Tools > Options (Settings on the Mac, Preferences on Linux) has three pages in this order, General, Reading and
  Downloading, the settings of `core/settings.toml` on each in its order (Windows: tabs with group boxes and OK,
  Cancel, Apply; the Mac: a toolbar of panes; Linux: a preferences dialog with a view switcher and titled groups)
- General has Language, Notify me when new mail arrives, Show sign-in codes in new mail notifications, Delay before
  sending, Make Default Mail App and Open .eml Files with Inbox Classic (and on the Mac Check for updates
  automatically); Reading has Layout, Group messages by conversation, Show senders’ pictures in the message list,
  Show messages on a dark background (the Mac, Linux), Download pictures in all messages and Trusted Senders,
  then under Encryption Search in encrypted messages and Look up keys on keys.openpgp.org (both on at first), each
  with its note; Downloading has Download messages in advance and Storage limit per account
- Search in encrypted messages: its note says the index on this computer is not encrypted and that AI agents never
  search it; turned off (Windows: and Apply), the words of encrypted messages opened before are no longer found
  (21, 19i); on again, it stays on after the window is opened again (`options-4-encryption`)
- Look up keys on keys.openpgp.org: its note says only the address looked up is sent, only when encrypting or looking
  for a key; turned off, kept off when the window opens again, and on again
- Windows: Ctrl+Tab goes to the next page; every control of a page has an access key of its own; Apply is disabled
  until something changes, applies without closing (the main window follows at once: Group messages by conversation
  turned off there regroups the list), and is disabled again; Cancel after a change leaves the setting as it was
- the Mac: the window is titled by its pane (General, Reading, Downloading); closed on Reading and opened again, it
  opens on Reading
- Linux: each page is reached by its name (`set_visible_page_name`), its groups titled
- Language lists System default, with the language it is now, and every language of `pe_i18n::LANGUAGES` by its own name (English, Deutsch, Eesti, Español, Français...)
- a language chosen says the app starts again to change it, with Restart Now and Later
- started in German, the menus, the toolbar and the status bar are in German
- and the special folders, Archive among them (Posteingang, Archiv)
- Add Mail Account in German (and French on the Mac): the Google and Microsoft sign-in buttons say it in the language, the form as wide as they are
- started in the pseudo-language, nothing in the main window, the compose window and the account form is left in English
- and nothing is cut off
- the AI Agents log, written in English, shows its rows in German, and the question for programs started from a
  terminal is in German and in the pseudo-language with nothing cut off (`agents-10b-terminal-german`,
  `agents-10c-terminal-pseudo`, not features)
- in each language of `pe_i18n::LANGUAGES` but English, the main window, a new message, Add Mail Account, the accounts and each page of Preferences, nothing cut off in them: `tour-<language>-<n>-<view>` (Linux)
- in Japanese, Simplified and Traditional Chinese, Korean, Indonesian and Vietnamese, the main window, a new message, Add Mail Account and each page of Options or Settings, nothing cut off in them: `tour-<language>-1-main`, `-2-compose`, `-3-account`, `-4-options`, `-4b-options-reading`, `-4c-options-downloading` (Windows, the Mac); on Windows a message box's buttons are in the language too (はい, いいえ), not in Windows' own, and the windows' words of Japanese, Chinese and Korean are in Yu Gothic UI, Microsoft YaHei UI, Microsoft JhengHei UI and Malgun Gothic, of Indonesian and Vietnamese in the default font; on the Mac no menu item shows a bracketed access key
- started in the pseudo-language, each page of Options (Windows) and Settings (the Mac) fits its longer words: long
  check box labels wrap, the window does not grow wider than its fixed content width

## 47. About

Screenshots: `help-1-about`

- About shows the version

### Check for Updates (Windows)

Screenshots: `help-1b-update`

The test's server plays GitHub's latest release (`--update-server`); the Mac updates with Sparkle, Linux with its
package managers.

- Help > Check for Updates shows a newer version with Download, which opens its release's page
- with the newest version already, it says so

## 48. Help

Screenshots: `help-2-contents`, `help-3-search` (Windows, Linux), `help-4-topic`

- F1 (Command-? on the Mac) opens the help at the main window's topic; a dialog's F1 or help button opens its own
- the contents list the sections and their topics (Windows, Linux: in the help window; the Mac: the Help Book's first page, whose bundle has every language's pages and search index)
- a search for "junk" lists the topics with that word (Windows, Linux)
- a link to another topic opens it, and Back returns to the one before

## 49. Printing

Screenshots: `files-3-print-missing`, `files-3-print`

- Print opens the print preview in a window over the app
- as wide as the app
- and closing it prints nothing

## 49a. Opening a message file

Screenshot: `files-4-open-eml`

- a second start with the path of an .eml file (as Finder, File Explorer or the file manager starts the app) hands it
  to the running app, which opens it in a message window with its subject
- the file's attachment is listed in that window, as a folder's message's is, and Save All writes it as it was sent
- Reply in that window opens a reply to it

## 49b. A message downloaded ahead

Screenshot: `open-1-from-store`

Near the end, as everything recent is downloaded from then on:

- with Download messages ahead at Recent messages up to 1 MB, a new message is downloaded before it is opened
- opened, it shows from the store, without a download (the core's record of the open says so)

## 50. The tray

Screenshots: `tray-1-notification`, `tray-2-taskbar` (not yet on the Mac, not yet on Linux)

- the app has its icon in the notification area
- closing the window hides it in the tray
- and the app keeps running
- a click on the icon shows the window again
- with the new message in the list, which came without a sync
- the taskbar button shows the unread count as a badge (Windows: a red rounded square filling the overlay, its corners
  and the number smooth, partly covered pixels on its edges)

## 51. Closing

Screenshots: `write-12-close-app`

- closing the app asks about a message with changes
- Cancel keeps the app and the message open
- No closes the message without saving, and the app
