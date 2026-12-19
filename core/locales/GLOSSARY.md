# Translation glossary

The words of the windows live in the Fluent files of this folder, one folder a language: `core.ftl` for what the core
says (the same on every platform), `app.ftl` for the windows (menus, commands, dialogs, and the words the windows of
more than one platform share, `ui-` ids), and `windows.ftl`, `mac.ftl` and `linux.ftl` for words only one platform
has. English (`en`) is the source; a word a language does not have yet is shown in English. The user help is
`core/crates/pe-html/help/<lang>/<topic>.html`.

**Review status is recorded in [the review progress](../../docs/translation-review-progress.md) and its accompanying
state file. A completed review does not by itself establish native-speaker approval. When English changes, recheck
the affected meanings in every language before advancing the reviewed baseline.**

**Adding a language.** Its catalogs (`core/locales/<code>/`, every file English has), its help
(`core/crates/pe-html/help/<code>/`, every topic), both marked for review, and its line in `pe_i18n::LANGUAGES`
(`core/crates/pe-i18n/src/lib.rs`: its tag and the language's name in itself). The tag is the language's two letters,
with a region or script where the language is written differently there (`pt-BR`, `sr-Latn`): a system's language is
matched by its language, then its region or script, then the language's own catalog (`pt` for any Portuguese but
Brazil's), then its first (`sr-Latn` for any Serbian). `node
scripts/check-language.mjs <code>` checks the catalogs and the help against English first. Everything else follows the
list: building the core writes the installer's languages, the sign-in buttons' Windows resources and the Linux desktop
entry and metainfo again (commit them), and `scripts/build-sign-in-buttons.sh` makes the language's sign-in button
pictures (commit them too); the Mac's localizations, the Help Books, the homepage's help and the UI tests read the list
themselves.

**Drafts waiting for review.** `REVIEWED` holds the commit of the last completed recorded review. A message translated after it
(new, or its English changed) has `# review: new` or `# review: changed` on the line above it, and a new or changed
passage of a help page sits between `<!--review-->` and `<!--/review-->` (the page shows it without them). `node
scripts/i18n-review.mjs` lists them (`--html out.html` as a page with the English beside each draft); `--check`, which
CI runs, fails when a new or changed message or passage has no mark. Remove a mark once its draft is reviewed, and when
none are left, put that commit in `REVIEWED`.

Rules for every language:

- Keep the `{ $placeables }` the English message has, no more and no fewer (a test checks it); put them where the
  language needs them.
- `$messages` is already a localized count, such as "1 message" or "2 messages". It is not a bare number. Where
  the language would need a different case, rephrase the sentence instead of adding an ending to the placeholder.
  `$folder` can also be the localized `their-folders` or `transfer-another-account`, so destination wording must
  work with those values as well as actual folder names.
- Plurals: use the categories of the language (`[one]`, `[few]`, `[many]`, `*[other]`, as CLDR has them); `*[other]`
  is the default.
- French `[one]` also covers zero. Use the count placeholder, not a literal `1`, unless an explicit `[0]` branch
  handles zero. Empty address-book groups and imports or exports with no contacts can display these messages.
- Counts in the same message are independent: agreement for unread, selected or failed items follows that count,
  not the total number of messages or files.
- An `&` marks the menu letter on Windows and Linux; choose a letter of your own word, different within one menu.
- No en or em dashes (a test checks it): commas, colons or separate sentences instead.
- Newly added reply and forward prefixes stay "Re: " and "Fw: " in every language. Recognized prefixes already in
  the subject are kept, including supported localized forms. The "Original Message" block follows the language.
- Keys in the help stay `<kbd>Ctrl</kbd>`, `<kbd>Shift</kbd>`, `<kbd>Alt</kbd>`, `<kbd>Del</kbd>`, `<kbd>Enter</kbd>`
  in every language: the page names them as the keyboard does (`key-*` in `core.ftl`, and the Mac's symbols there).

## Mailing-list bar and menu labels

Request history belongs to a list within one account. A direct request is recorded after acceptance; an email
request after sending. Opening a web page records only that it opened. The retry threshold is a message arriving
more than two days after a request, not a promise that the list will stop within two days. A failed request may be a
transport failure, not a refusal by the list. The domain is optional. Junk, Sent Items and Drafts suppress the bar
and cannot supply agent unsubscribe requests.

`cmd-unsubscribe` labels the main Message menu; `ui-menu-unsubscribe` labels the message context menu. Keep the same
visible wording, but choose each access key against its own menu. Open Draft and Unsubscribe cannot appear together.
Linux and macOS display these context labels without the Windows mnemonic marker.

## Agent unsubscribe log timing

The `agent-log-unsubscribed` entry is written when the user approves the request, before any HTTP request
is made. Translate it as user approval, not completed cancellation or a request already sent. The subject
placeholder identifies the source message, not a list name; introduce it with the localized message label.
Use the language's normal form of address. Polish uses an impersonal approval to avoid gendered user forms;
Slovenian addresses the approving user here, rather than using the masculine participle for an agent action.

## Omarchy and downloaded pictures

Omarchy 4’s mail shortcuts are Super+Shift+E (open/focus Inbox Classic) and Super+Shift+Alt+E (new message).
The General preference adds a removable block to the user’s Hyprland bindings file; existing personal bindings
for either shortcut prevent enabling it. The offer appears after making Inbox Classic the default mail app.
The confirmation pairs `gtk-omarchy-mail-keys-use` with the shared `ui-keys-not-now`, whose mnemonic is stripped
by the caller. Preserve the literal shortcut names and distinguish keyboard shortcuts from encryption keys.
With Appearance set to System default, Omarchy theme colors apply to windows and dark message backgrounds.
Explicit Light or Dark uses the usual colors.

Allowed remote pictures are downloaded by Inbox Classic and rendered as static images. Describe blocking of
addresses identified as local, not an absolute guarantee that a proxy cannot reach a local device. Supported
web proxy settings include bypass exceptions; automatic proxy scripts and proxies requiring a password are
unsupported. Do not promise that every system proxy configuration is used.

## Requests, completion and identity

Keep a request, a queued operation and a confirmed result distinct. Server changes may still fail after a local
action. Undo can restore only changes that still qualify for that operation; its original count is not a promise
that every item will be restored. An attachment activity entry records a request, which may be refused before any
content is returned.

Provider confirmation of a sending domain does not verify the identity of an individual person. Keep this separate
from verification of an OpenPGP key's owner and from a signature's cryptographic validity.

## Shared platform wording

Removing an AI program from the permissions list deletes its saved permissions and activity history; it does not
uninstall the program. New-mail notifications depend on the main window being out of the foreground, not on every
Inbox Classic window being hidden.

The no-encryption warning has the same meaning on every platform: continue only if the connection is protected in
another way. A local network alone provides no encryption. Certificate checks described in account-security help
apply to encrypted connections. DNS-over-HTTPS discovery refers to MX and SRV records, not every hostname lookup.

Chinese, Japanese and Korean search terms can match inside longer words. Do not explain this by claiming that all
three languages omit spaces. Contact lookup also supports these matches, so its activity log names a search by
name or address rather than promising a prefix-only search.

Keep bracketed CJK access keys and full-width field colons in catalogs. The help renderer removes those decorations
when inserting control names into prose; translations must not compensate for rendering problems by changing labels.

## Window layout and dark mode

The reading pane can be below or beside the message list. Only the classic layout has clickable text column
headings for sorting. Describe the pane as showing a message or conversation, and keep screenshot descriptions
independent of fixed geometry. Windows and Mac use the sidebar toolbar button and View > Go to Folder when the
folder list is hidden. The old Windows folder caption, pushpin and three associated labels are gone.

The General page's `ui-settings-appearance` group heading is Light and Dark Mode. It covers both the Appearance
choice and the dark-message switch; translate it as a heading about both modes, without an access key.
Windows and Linux display this group heading. Mac uses the Appearance choice's own label instead.
The Appearance choice is on General: System default follows the system, while Light and Dark keep the chosen
mode regardless of the system setting. Windows follows the system's app color mode, which can differ from its shell
mode; high-contrast colors override Inbox Classic's appearance setting.
The dark-message preference follows Inbox Classic's appearance on all three platforms. It is also on General,
and is disabled when Appearance is explicitly Light. The preference is on by default
and applies to reading and composing. Messages with authored backgrounds keep those colors unless they supply a
dark version. Printing stays light. Choose both access keys against the whole General page, including
the common Apply, OK and Cancel buttons. Back and Next labels no longer contain decorative arrow glyphs.

Settings has four pages: General, Reading, Downloading and Sync. Sync selects types of setup data, not individual
accounts or settings, and does not transfer messages.
Keep its page label and link in the settings overview. Conversation grouping always uses one row per conversation;
do not make that conditional on folding. Encrypted search includes protected subjects and restores outer subjects
when disabled; do not reduce its explanation to body text alone.

In running help, introduce or quote a long conditional control label so the surrounding sentence remains grammatical.
Hungarian uses `az` before the dark-message label beginning with `Üzenetek`; Slovak `Možnosť` takes feminine
`zapnutá` or `vypnutá`. Describe agent text searches as excluding the decrypted index, without claiming that agents
have no access to the message at all. Next Unread can offer another folder only after the current folder has no unread
messages left; keep both that condition and the optional offer.

## Update checks and hidden message text

Windows installer copies check for updates about once a day while running and automatic checking is enabled.
A notification opens an update-details dialog; its Download button opens the release page in the browser.
The user downloads and runs the installer separately. A successful check that finds no newer stable release
does not prove the installed build is exactly the newest published version. Microsoft Store copies use the
Store's updates, omit Check for Updates from Help, and disable the automatic-check setting. Mac builds without
update support also disable that setting. Check the shared setting's access key against the whole General
page including OK, Cancel and Apply; the Windows Help menu includes Help, Check for Updates and About.
The update dialog pairs Download with the shared Close button.

Hidden-text filtering for AI agents is best effort. It recognizes common hiding styles, including class and
ID rules, but does not evaluate all CSS. Do not promise that it removes every piece of invisible text.
Messages with dark text in their style rules can also stay light for readability, even without an authored
background color. Reading help describes preserved readable colors; messages supplying a dark version use it.

## First download progress

The first download fills each folder’s message list, newest messages first. It does not mean that every message
body and attachment has been saved for offline use. The progress bar appears above a nonempty message list;
an empty list instead shows a downloading or waiting message in its center. Waiting includes folders awaiting
their turn and accounts that are offline. The folder’s download mark is shown only while its download runs;
a waiting folder has a tooltip without that mark. Each folder’s mark disappears when that folder finishes.

The status bar combines only folders whose first download is unfinished, across active accounts. Completed
folders leave the total, so do not describe it as a fixed whole-account total. `$done` and `$total` are already
formatted strings with the language’s grouping separator, not numeric Fluent selectors. Keep account names
unchanged and rephrase around them. `group-separator` uses a literal Fluent string for a space so it is preserved.

## Account sign-in and connection status

Keep a refused sign-in separate from a failed connection. A connection warning can also mean a TLS/security
failure; do not say the server is necessarily unreachable. The connection warning appears after two consecutive
failed syncs and clears when the account reconnects. Avoid identifying warning icons only by their color.

The account name, provider/sign-in-app name, domain and email addresses are arbitrary strings. Rephrase around
them rather than adding case endings. The provider can also be the localized `account-state-mail-server` fallback;
its capitalization and case must fit every bar and notification that uses it. The two counted status strings are
used for two or more accounts, including 21 and 101 where applicable; keep the count in those plural branches.
French and Dutch keep this fallback lowercase after their chosen prepositions; a fallback need not copy English
capitalization. Greek uses a provider label followed by a colon to avoid inflecting an arbitrary name.

The bar above the message list can ask for a new password, browser sign-in, administrator approval or IMAP
access. It does not always offer another sign-in. Retrying reduces repeated rejected attempts but cannot guarantee
that the provider will never lock the account. Do not promise a universal sign-in expiry period or that a prompt
can appear only once. A message waiting in the Outbox has not been sent.
An incoming-connection failure does not necessarily block outgoing mail: the send path tries SMTP independently.
The compose connection warning must say the message stays in the Outbox if sending fails. A refused account sign-in
does block the Outbox, so its separate compose notice can describe waiting without that condition.

`cmd-sign-in-again` appears in Tools, the account context menu and the account-bearing Inbox/folder context menus.
Choose its access key against every one of those scopes. The account-status action buttons have no access keys
in English; keep them as concise button labels.

### Mailbox unavailable after an accepted sign-in

The shared account-attention state now includes Microsoft accepting credentials but being unable to open the
mailbox. General status, notification titles, compose notes and Outbox reasons must not say that every such state
requires signing in again. Use needs-attention wording. The message still waits in the Outbox in this state.

IMAP being turned off is one possible cause, not a confirmed diagnosis for every mailbox-unavailable response.
Keep that uncertainty in both account bars, the tooltip and notification. The warning follows repeated fresh
attempts over at least half an hour, not elapsed time alone, and a successful connection resets the count.

On Mac, Sign In Again is in the Accounts window after selecting the account. Windows and Linux also provide it
inside the account's properties. Preserve the distinct control references in the help's platform branches.
The last error is retained for the current run, including after reconnection in Properties; the warning bar and
its tooltip appear only while there is a warning. The log is beside the active mail store; listed folders are
defaults. Describe filtering of recognized passwords/tokens, without guaranteeing removal of every possible
secret from arbitrary server text. Preserve the literal Microsoft error and platform paths.

Round 13 language details: Italian provider clauses use a label and colon where a gendered participle would depend
on an arbitrary name. Hungarian uses `lehet, hogy az IMAP ki van kapcsolva` for a possible disabled state; `ki lehet
kapcsolva` can suggest that disabling is possible. Estonian uses `juurdepääsutõendid` for tokens in the log explanation.
Vietnamese keeps `mã thông báo` for tokens. Korean uses `을` after the Accounts label `계정`; access-key decorations
disappear when help inserts that label.

## Key publishing, lookup and sender checks

Publishing uploads the public part of an own key. Uploading it and listing its email addresses are separate:
unpublished addresses need confirmation links, while already-listed addresses do not need another confirmation.
Keep an arbitrary address list after a label or colon where inflection would otherwise be required.

Finding an unknown signing key sends its fingerprint or key ID and checks the signature again; it does not verify
the key's owner. The Address Book's key marks require a currently usable encryption key. Later key expiry alone
does not invalidate a signature made while the key was valid. Keep this distinct from revocation.

Direct import from a message accepts public keys only. A private-key attachment is refused, not converted to a
public key; restoring one's own private key requires saving and importing its file in Encryption Keys. Key loss
may prevent decryption; avoid claiming that it erases or makes every existing copy of mail unreadable.

The account's sender-check field names trusted checking servers, not trusted message senders. Defaults come from
known providers or the incoming-server and email-address domains. Changing it rechecks stored mail after account
synchronization. These results check sending domains; they do not establish a person's identity.

Check Publish and Import from Clipboard together with every other Encryption Keys button. Contact Properties
combines picture/address controls with Find Key, Verify, Use New and Keep Current. Recheck both scopes when moving
an existing access key; plain Add/Remove instances and static field labels do not add mnemonic conflicts.

Contact key rows follow individual addresses, including unsaved address edits. Windows shows the first ten addresses.
One key can appear on several rows;
encryption still uses one key per address, and storing a key does not turn encryption on. Find Key is offered for
missing or unusable keys. The domain-lookup source label refers to the address’s provider, because the address may
belong to a contact, recipient or sender. Rows show lookup results themselves; the message below them only reports an unavailable
lookup. Missing-key advice asks the contact for their public key. Preserve the formatted date without suffixes.

Lookup and publishing can be temporarily unavailable because of connection problems, timeouts, rate limits or
server errors. Do not claim that every failure means there is no internet connection. Publishing failure also
covers an unexpected server response, so do not insist that the server explicitly rejected the key. Raw network
errors belong to the connection log, not these messages. Add Sender saves the contact before opening its properties;
Cancel keeps that saved contact and discards only subsequent edits. An existing contact opens instead of being duplicated.

### Round 7 shortcut adjustments

These current placements supersede earlier shortcut notes for the same labels.

| Language | Label | Current text |
| --- | --- | --- |
| bg | `ui-contact-set-default` | `По под&разбиране` |
| cs | `ui-contact-key-keep` | `Ponechat &současný` |
| da | `ui-contact-key-keep` | `Be&hold den nuværende` |
| de | `ui-contact-key-keep` | `Bisheri&gen Schlüssel behalten` |
| el | `ui-contact-set-default` | `Ορισμός ως προεπιλ&ογής` |
| hr | `ui-contact-key-keep` | `Zadrži &trenutačni` |
| lt | `ui-contact-key-keep` | `Palikti &dabartinį` |
| lt | `ui-contact-key-use-new` | `Naudoti na&ująjį raktą` |
| lv | `ui-contact-key-keep` | `Paturēt pašrei&zējo` |
| lv | `ui-keys-verify` | `Pār&baudīt...` |
| nb | `ui-contact-key-keep` | `Be&hold den nåværende` |
| pl | `ui-contact-key-keep` | `Za&chowaj bieżący` |
| ru | `ui-contact-key-keep` | `Оставить &текущий` |
| sk | `ui-contact-key-keep` | `Ponechať &súčasný` |
| sl | `ui-contact-key-keep` | `Obdrži &trenutnega` |
| sr-Latn | `ui-contact-key-keep` | `Zadrži &trenutni` |
| sv | `ui-card-picture-choose` | `Väl&j...` |
| vi | `ui-contact-key-keep` | `Giữ khóa hiệ&n tại` |
| vi | `ui-contact-set-default` | `Đặt &làm mặc định` |

Use the established Address Book name in lookup prose: Danish Adressekartotek (Adressekartoteket in a sentence) and Finnish Osoitekirja.

## Message inspector and properties

The inspector compares the locally stored source with the server’s BODYSTRUCTURE. “Wire” is the server’s
structure view, not a cable or a network log; “Hints” names its fields. Raw/Decoded refer to transfer encoding,
not decryption. Save Part As saves the full selected part, decoding transfer encoding where applicable;
containers and message bodies can remain raw. The Source display is capped at 4 MiB, not the saved message.
Only unencoded attached messages can be expanded. Long-line diagnostics count bytes, excluding the line break.
A missing Content-ID prevents a cid: reference, not every possible way of displaying an image. An unused
Content-ID means no inspected HTML part refers to it. Part/nesting limits may omit or combine parts.
Download Message Again discards the cached source and requests a download; it does not guarantee success.
Message Properties identifies security from the outer content type, without validating a signature or identity.
Keep arbitrary folder/account names uninflected in properties-location-value, using labels if needed.

The Advanced submenu shares its parent scopes with all main Message and message-list context menu items,
including alternate read/unread, junk/not-junk and draft/unsubscribe variants. Its four commands form their
own scope. Message Properties pairs ui-properties-source-button with the shared ui-ok; its other labels
are plain text. The inspector’s own controls have no access keys in English.

Round 20 access keys: English Advanced uses A and Archive H. The shared label must fit both the main
Message menu and every applicable message-list context variant. Junk is neither Drafts nor an unsubscribe scope.

Natural expanded Advanced labels avoid collisions: Finnish `Dia&gnostiikka`, Italian `Opzioni e&xtra`,
Bokmål `Avanserte &handlinger`, Estonian `Lisa&funktsioonid`, Latvian `Papildu &funkcijas`,
Slovak `Rozšírené nástro&je` and Ukrainian `Роз&ширені дії`.
Indonesian `Tingkat Lanjut (&X)` deliberately uses an appended key: only Q/W/X/Y/Z remain free across
its actual scopes, and none occurs in the established wording. Vietnamese `Nâng cao (&F)` follows
its existing appended-key convention; only F/J/W/Z remain free. Preserve these narrow exceptions
instead of changing established neighboring terms to force a key into a word.
Japanese, Korean, both Chinese scripts and Serbian Latin use Advanced A / Archive H.
Russian Add Sender uses Я in `отправителя`, freeing Д for Advanced.
Vietnamese inspector decoding uses `giải mã truyền tải`, and Encoding uses `Mã hóa truyền tải`,
to distinguish transfer decoding from cryptographic decryption. Norwegian headers use `Meldingshoder`.
The new counted problem/file labels in Catalan, Spanish, French, Italian and both Portuguese variants
use the same plural noun for `many` as for `other`; falling back to counted `other` is intentional.

## Message details

The recipient/date line opens details whenever they are available, even when the line is not truncated. Show Details
is the tooltip and accessibility action; Hide Details replaces the line while it is open. Details show the sender,
listed To/Cc recipients, a differing reply address and date, plus available delivery, signing-domain and protection
information. Do not promise hidden Bcc recipients or fields absent from the message.

Delivery describes one receiving connection recorded by the provider, possibly an internal provider connection.
Use encrypted/unencrypted connection wording; this does not establish encryption along the entire route or say
whether the message content uses OpenPGP. Signed by lists domains whose DKIM signatures the provider accepted and
that share the sender address's organizational domain. It does not verify the person's identity. Keep this domain
information distinct from the OpenPGP Security row.

## Conversations, settings sync and reactions

Settings sync transfers selected setup data, not mail or local-only drafts. Added accounts download only mail
available on their servers. Conflicting changes keep one version; do not promise the last actual edit wins.
History excludes passwords, sign-in credentials and private keys. Restore points contain setup data, not mail.
Removing a computer from sync leaves its synced data available. Shared selection instructions must work for both
checkboxes and Linux switches.

Each conversation now stays on one row in the message list. Its marker does not expand it into message rows.
The old list Expand/Collapse All commands and Show the whole conversation setting are gone. Turning grouping off
lists individual messages. Opening/folding messages still applies inside the reading pane.

Conversation open/fold wording describes the initial view; later views remember user choices. The starting message
is open even when read. Clicking an open message selects it; its arrow opens or folds it. Draft frames have Edit
and More; other messages have Reply, Reply All, Forward and More. Describe selection without relying on a colored
edge: the appearance differs by platform and theme. Runs of at least four
already-folded read messages can share a counted row; the oldest message and two newest read messages stay visible.
There is no longer a 20-message initial limit. With keyboard focus in the conversation, Right opens all messages
and Left folds all except the selected one. Next/Previous shortcuts and the four conversation commands in the View
menu are available on Windows, Mac and Linux. The menu instructions apply to all three platforms.

Digitally signed and encrypted messages now appear alongside the others, with their security labels. To request
pictures in one, select that message first. The pictures bar can offer images from other open messages, so do not
say every bar applies only to the selected message. Conversation printing still omits unavailable, digitally
signed and encrypted messages. When extending actions to other folders, Archive and Move leave additional
Sent/Drafts messages there; explicitly selected messages still follow the action. Enter on Windows/Linux and Return
on Mac open the selected message or conversation in its own window, or edit a draft. They no longer expand list rows.

Reaction badges show up to three distinct emoji and a total when more than one reaction exists. Notification counts
are new reactions in the batch, possibly across messages, not historical totals for the displayed subject. Sender
names need gender-neutral wording; subjects are already quoted. Trusted server checks confirm a sending domain,
not personal identity. The original message must be stored locally and the sender must be a participant. Open
Reaction Email opens that person's latest reaction email; Show as Email restores that person's reaction emails
for the selected message. Notifications follow the normal new-mail settings.

Keep numeric placeholders in plural categories that include 21 or 101; use exact `[1]` when only one item fits the
sentence. The sync setup scope includes computer name, data choices, Back, Turn On and Cancel together; check its
keys against the overlapping settings-page scope too. Account rename help uses the Linux-specific account-name
field on Linux and finishes with OK.

### Round 9 conversation wording

The own-message label replaces a sender name, including in the sender summary; first-person labels such as Moi,
Mina, Minä, Aš, Es, 自分 or 我 are retained where natural. It does not rename the message. Summary message and unread
counts are independent. Keep numeric placeholders in plural categories that also cover 21 or 101; the grouped-row
count is at least four, so its grammatical one category need not mean a single message.

Finnish Fold All uses plural `riveiksi`, since messages retain separate rows. Latvian uses ASCII K in
`Sa&kļaut visus ziņojumus`; Sort By moves to C in `Kārtot pē&c`. Korean More is `더 보기`. Indonesian and Turkish
Open/Fold message accessibility labels follow the established action-label capitalization. Preserve the distinction
between keyboard focus in the conversation and the application merely being in the foreground.

### Round 8 language decisions

These decisions accompany the completed contextual review; they are not a claim of native-speaker approval.

| Language | Wording and access-key decisions |
| --- | --- |
| bg | Use контейнер for the S3 bucket, not the literal household noun кофа; the prefix field is Папка в контейнера. Sync bucket/prefix keys О/Е and Turn On key Ю avoid the actual combined wizard collisions. |
| ca | Use credencials d’inici de sessió for saved credentials and es transmeten xifrades for encrypted transfer. Use avui, TIME so an arbitrary formatted time does not force a les for one o’clock. Access keys: ui-sync-name O, win-sync-back R. |
| cs | Keep polite plural Czech instructions and counted one/few/other forms. Use výchozí zpráva for the message at which the conversation opens. Rozvržení a zobrazení uses key B to remain distinct from other sync controls. |
| da | Keep synkroniseringsadgangsfrase, loginoplysninger and gendannelsespunkter. Plural meddelelser markeres som læste; retain existing literal keyboard examples. Access keys: cmd-print-conversation S, ui-sync-turn-on S, win-sync-back A. |
| de | Keep Synchronisierungs-Passphrase, Anmeldedaten and Wiederherstellungspunkte; übereinstimmende Konten und Kontakte avoids broken gender agreement in the old merge sentence. Access keys: ui-sync-name M, ui-sync-turn-on E. |
| el | Keep Συγχρονισμός, φράση πρόσβασης συγχρονισμού and gender-neutral reaction title { $name }: αντίδραση { $emoji }. New wizard Back Ω and Turn On Ρ are unaccented Greek access letters; do not change visible accents to obtain keys. |
| es | Keep contraseña de sincronización and datos de acceso; use se transmiten cifrados. Use hoy, TIME to avoid singular/plural hour assumptions. Access keys: ui-sync-name Q, ui-sync-turn-on C. |
| et | Sync credentials use sisselogimisandmed; retain sünkroonimisparool for the sync passphrase. An S3 bucket is andmesalv, not the literal ämber. New sync wizard keys: computer name N, Turn On K and Back A. |
| fi | Sync credentials use kirjautumistiedot and a passphrase is a salalause. Keep lukuruutu and distinguish a digitaalinen allekirjoitus from signature text. New sync wizard keys: secret access key V, Back T and Turn On K. |
| fr | Keep phrase secrète de synchronisation and points de restauration; history row Source avoids ambiguity. Access keys: ui-sync-name O, win-sync-back C. |
| hr | Retain Croatian račun, računalo, mapa, skica and pristupna fraza; do not drift toward Serbian terminology. Sync computer name/account/Turn On keys I/Č/R are distinct in the full setup scope. |
| hu | Use Tároló (bucket) for the S3 bucket field; retain the provider term as an aid to locating it in provider settings. Sync bucket/name keys L/G avoid the combined wizard collisions; reaction wording remains gender-neutral. |
| id | Sync credentials: kredensial masuk. Reaction title uses memberi reaksi, without gendered pronouns. New wizard mnemonic choices: computer name A, Back E, bucket C; account properties P. |
| it | Keep passphrase di sincronizzazione; use credenziali di accesso and punti di ripristino. Use oggi, TIME without assuming alle for every hour. Access keys: ui-sync-name O, ui-sync-turn-on C, win-sync-back D. |
| ja | Sync credential choice uses サインイン情報, not the act of サインイン. Existing スレッド and リアクション retained. New counts follow Japanese no-space convention: 新着{ $new }. |
| ko | Draft-message badge uses 초안, distinct from the folder 임시 보관함. Keep normal Korean spacing and gender-neutral reaction title { $name }: { $emoji } 반응. |
| lt | Sync credentials use prisijungimo duomenys, a passphrase is a slaptafrazė, and cryptographic signing is skaitmeninis parašas. Keep numeric one/few/other counts and exact [1] for singular-only prose. The sync wizard Back button uses T, distinct from rules L. |
| lv | Sync credentials use pierakstīšanās dati; an S3 bucket is konteiners, not the literal spainis. Keep ASCII access keys: S3 bucket K, prefix A, computer name D, Turn On S and Back T. |
| nb | Keep synkroniseringspassfrase, påloggingsopplysninger and gjenopprettingspunkter. Use meldingshodet instead of the unexplained hodet. Access keys: cmd-print-conversation U, ui-sync-name N, ui-sync-turn-on Y. |
| nl | Keep synchronisatiewachtwoordzin, aanmeldgegevens and herstelpunten. The replaced change is explicitly named in sync-news-lost to avoid ambiguous pronouns. Access keys: ui-sync-turn-on T, win-sync-back G. |
| pl | Use Odbiorcy: before the arbitrary recipient-name list, so names need no genitive inflection after do. Sync computer name/Turn On keys Z/W are distinct in the full setup scope. |
| pt | Keep frase de acesso da sincronização, credenciais de início de sessão, encriptar, guardar and pontos de restauro. Use hoje, TIME without assuming às for every hour. Access keys: ui-sync-turn-on S. |
| pt-BR | Keep frase secreta de sincronização, credenciais de login, criptografar, salvar and pontos de restauração. Use hoje, TIME without assuming às for every hour. Access keys: win-sync-back A. |
| ro | Recipient descriptions use the plural destinatarii when the UI shows the recipient list. Retain bucket as the storage-provider term. Sync prefix/name/Back keys F/M/I avoid combined wizard collisions; the keyboard key does not change the surrounding natural Romanian wording. |
| ru | Instructions shared by checkboxes and Linux switches say to exclude the data, without requiring removal of a checkbox tick. For the counted one branch of replaced changes (21 etc.), refer to Замененные изменения in the follow-up rather than the singular Оно. Turn On uses key К. |
| sk | The account-properties context command uses the established konto: Vlastnosti konta. Use Preposlať consistently for Forward. Keep ordinary Latin mnemonic keys when practical: account properties K, sync Back P, Turn On Y. |
| sl | Use Prejemniki: before arbitrary recipient names. Retain one/two/few/other numeric forms and the distinct exact-one reaction case. Use Vsebnik (bucket) for S3 storage, and Mapa v vsebniku for its prefix, rather than the literal household noun vedro. Sync bucket/prefix/name/Turn On keys V/E/I/S are distinct across the combined scopes. |
| sr-Latn | Retain Serbian Latin Ekavian, nalog, fascikla, radna verzija, pristupna fraza and podaci za prijavu. Use Primaoci: before arbitrary recipient names. Use saželi in formal plural instructions, not the infinitive sažeti. Sync name/Back/Trusted Senders keys I/Z/C are distinct in the combined scopes. |
| sv | Keep synkroniseringslösenfras, inloggningsuppgifter and återställningspunkter. A new meddelande is nytt: thread counter and help example now use 1 nytt. Access keys: ui-sync-name T, ui-sync-turn-on S. |
| tr | Use oturum açma bilgileri for synced credentials, not opened oturumlar. Retain eşitleme anahtar parolası. New wizard Name B and Turn On E avoid collisions and dotted/dotless i. Arbitrary names stay uninflected. |
| uk | Retain lowercase ви, U+2019 apostrophes and a head noun before dynamic labels: параметр, кнопка, команда, розділ. The Кому: label can precede names without changing them. Sync selection guidance must work for Linux switches as well as checkboxes; use Не включайте до синхронізації. Existing mnemonic assignments already fit all 77 scopes. |
| vi | Retain cảm xúc for emoji reactions and thông tin đăng nhập for credentials. Print Conversation uses appended (&V), because all ASCII letters within its natural wording are taken in File menu. New sync controls use folder M, Turn On B, Back L. |
| zh-Hans | Sync credential choice uses 登录凭据; retain 对话, 回应 and 帐户. Counts use no spaces around placeables. |
| zh-Hant | Sync credential choice uses 登入認證; retain Taiwan 交談, 回應, 連絡人, 金鑰 and 密語. New progress ellipsis normalized to existing ASCII ... convention. |

## Fixed terms

The terms of Outlook Express and Outlook in each language, kept the same everywhere.

| English            | Deutsch                 | Eesti                       | Français                      | Español                        |
| ------------------ | ----------------------- | --------------------------- | ----------------------------- | ------------------------------ |
| Inbox              | Posteingang             | Sisendkaust                 | Boîte de réception            | Bandeja de entrada             |
| Outbox             | Postausgang             | Väljundkaust                | Boîte d'envoi                 | Bandeja de salida              |
| Sent Items         | Gesendete Objekte       | Saadetud kirjad             | Éléments envoyés              | Elementos enviados             |
| Deleted Items      | Gelöschte Objekte       | Kustutatud kirjad           | Éléments supprimés            | Elementos eliminados           |
| Drafts             | Entwürfe                | Mustandid                   | Brouillons                    | Borradores                     |
| Junk E-mail        | Junk-E-Mail             | Rämpspost                   | Courrier indésirable          | Correo no deseado              |
| Archive            | Archiv                  | Arhiiv                      | Archives                      | Archivo                        |
| All Inboxes        | Alle Posteingänge       | Kõik sisendkaustad          | Toutes les boîtes             | Todas las bandejas de entrada  |
| message            | Nachricht               | kiri                        | message                       | mensaje                        |
| folder             | Ordner                  | kaust                       | dossier                       | carpeta                        |
| account            | Konto                   | konto                       | compte                        | cuenta                         |
| attachment         | Anlage                  | manus                       | pièce jointe                  | archivo adjunto                |
| flag               | Kennzeichnung           | lipp                        | indicateur                    | marca                          |
| Send/Recv          | Senden/Empfangen        | Saada/Võta vastu            | Envoyer/Recevoir              | Enviar y recibir               |
| Reply to Sender    | Antworten               | Vasta saatjale              | Répondre à l'expéditeur       | Responder al remitente         |
| Reply to All       | Allen antworten         | Vasta kõigile               | Répondre à tous               | Responder a todos              |
| Forward            | Weiterleiten            | Edasta                      | Transférer                    | Reenviar                       |
| Mark as Junk       | Als Junk markieren      | Märgi rämpspostiks          | Marquer comme indésirable     | Marcar como correo no deseado  |
| Mark as Not Junk   | Als kein Junk markieren | Märgi tavapostiks           | Marquer comme non indésirable | Marcar como correo deseado     |
| Move to Folder     | In Ordner verschieben   | Teisalda kausta             | Déplacer vers un dossier      | Mover a carpeta                |
| Copy to Folder     | In Ordner kopieren      | Kopeeri kausta              | Copier vers un dossier        | Copiar a carpeta               |
| Undo               | Rückgängig              | Võta tagasi                 | Annuler                       | Deshacer                       |
| Select All         | Alles auswählen         | Vali kõik                   | Sélectionner tout             | Seleccionar todo               |
| Recent             | Zuletzt verwendet       | Viimati kasutatud           | Récents                       | Recientes                      |
| Flag (menu)        | Kennzeichnung           | Lipp                        | Indicateur                    | Marca                          |
| Clear Flag         | Kennzeichnung löschen   | Eemalda lipp                | Effacer l'indicateur          | Quitar marca                   |
| Red                | Rot                     | Punane                      | Rouge                         | Rojo                           |
| Orange             | Orange                  | Oranž                       | Orange                        | Naranja                        |
| Yellow             | Gelb                    | Kollane                     | Jaune                         | Amarillo                       |
| Green              | Grün                    | Roheline                    | Vert                          | Verde                          |
| Blue               | Blau                    | Sinine                      | Bleu                          | Azul                           |
| Purple             | Lila                    | Lilla                       | Violet                        | Morado                         |
| Gray               | Grau                    | Hall                        | Gris                          | Gris                           |
| sign-in app        | Anmelde-App             | sisselogimisrakendus        | application de connexion      | aplicación de inicio de sesión |
| AI agent           | KI-Agent                | tehisintellekti agent       | agent d'IA                    | agente de IA                   |
| client ID          | Client-ID               | kliendi ID                  | ID client                     | ID de cliente                  |
| client secret      | Client-Geheimnis        | kliendi saladus             | secret client                 | secreto de cliente             |
| issuer (OAuth)     | Aussteller              | väljaandja                  | émetteur                      | emisor                         |
| scopes (OAuth)     | Berechtigungen (Scopes) | juurdepääsuõigused (scopes) | autorisations (scopes)        | permisos (scopes)              |
| Address Book       | Adressbuch              | Aadressiraamat              | Carnet d'adresses             | Libreta de direcciones         |
| contact            | Kontakt                 | kontakt                     | contact                       | contacto                       |
| group              | Gruppe                  | grupp                       | groupe                        | grupo                          |
| File > Accounts    | Datei > Konten          | Fail > Kontod               | Fichier > Comptes             | Archivo > Cuentas              |
| Tools              | Extras                  | Tööriistad                  | Outils                        | Herramientas                   |
| Ctrl / Shift / Del | Strg / Umschalt / Entf  | Ctrl / Shift / Del          | Ctrl / Maj / Suppr            | Ctrl / Mayús / Supr            |

Forms of address: German uses "Sie", French "vous", Spanish "usted", Estonian the polite plural ("teie").

French Cc/Cci use Alt+C/Alt+I on Windows and Linux; preserve literal English shortcuts in help and explain
the localized combinations beside them.

### German compose signing and encryption

- Keep "digital signieren" separate from the signature text appended to a message. Compose status describes
  protection applied when sending, not a completed delivery. A valid signature does not by itself verify ownership.
- Use "verwendbarer Schlüssel" when sending requires a usable key; expired or revoked keys also trigger missing-key
  guidance. "Aus der Nachricht entfernen" removes a recipient from address fields, not from the address book.
- A reason placeholder can be a complete sentence, including locked-key recovery instructions. Put it after
  "Grund:" and separate the next instruction, rather than embedding it in parentheses.

### German agent unsubscribe additions

- Use "Mailingliste abbestellen" consistently with the existing reading-pane action. An unsubscribe confirmation
  sends an "Abmeldeanfrage"; it does not guarantee that future mail will stop. Introduce sender-address lists
  with a colon. "Textsignatur" distinguishes the account footer from a digital signature; agents include it
  by default but can omit it. Keep the quota per program over the preceding 24 hours, counting approvals.

- Use Anlage consistently for attachments, including the preview setting; retain digital signieren for cryptographic protection and Textsignatur for account footers.
- Use Änderungen zurücknehmen for the time-range agent undo action, with a separate period selector; keep ordinary Rückgängig command unchanged.

### Estonian encryption and settings transfer

- Use the polite plural in explanations and questions; short commands stay imperative ("Impordi", "Kontrolli").
- Use "krüpteerima", "avalik võti", "privaatvõti" and "võtme sõrmejälg" consistently. Key verification means
  comparing the fingerprint with the owner, not merely checking a cryptographic signature.
- Use "parool" for the password protecting a key backup or settings file, as in the existing key dialogs.
  "Sisselogimisandmed" includes saved sign-in tokens; it does not mean only a login password.
- A list of addresses must work for one or several entries. Introduce it with a colon instead of forcing a
  singular case onto the placeholder. Contact names can be placed in parentheses to avoid requiring inflection.
- Compose status describes protection applied "saatmisel". Use "digiallkiri" or "digitaalne allkirjastamine"
  when distinguishing signing from signature text. Signature checks do not by themselves confirm key ownership.
- Use "kasutatav võti" for a key that can be used, including expiry/revocation constraints. A message is
  encrypted "võtmega", not "võtmele". Recipient removal changes message address fields, not the address book.
- A key-state reason can be a full recovery instruction. Put it after "Põhjus:" and separate the next instruction;
  do not embed it in parentheses. Keep polite plural wording in explanations and confirmation questions.

Estonian agent unsubscribe additions:

- Use "meililist" and "tellimusest loobumine" with the existing "Loobu tellimusest" action. A "loobumistaotlus"
  requests removal; it does not guarantee future mail will stop. "Lugemisolek" is the read/unread state of a message.
  The account footer is "allkirjatekst", distinct from "digiallkiri". Keep polite plural explanations and concise
  imperative buttons; explain the per-program quota over the preceding 24 hours, counting approvals.

Estonian settings review (round 2):

- New-mail settings heading: "Uued kirjad". A notification is a "teatis"; "teavita" remains the action.
- Use "Kettaruumi piir konto kohta" for the downloaded-message storage limit, not a possible network quota.
- In help, a settings page is introduced by "seadetes" / "seadetest" before `data-settings`, not "kohas"
  or a bare menu reference. Apply "rakendab muudatused"; Cancel discards changes not yet applied.

- Use manus for attachments and krüpteeritud for encrypted content; distinguish allkirjatekst from cryptographic allkirjastamine.
- Use lugemine for agent data access; viewing list entries is not opening messages or files externally.
- Keep Koopia/Pimekoopia shortcuts Alt+K/Alt+P and explain them alongside preserved English C/B examples.

### French compose signing and encryption

- Use "signature numérique" and "signer numériquement" for cryptographic signing, distinct from signature text.
  Compose status describes protection applied "à l’envoi"; signature checks alone do not confirm key ownership.
- Use "clé utilisable" when encryption requires a usable key; expired or revoked keys also trigger the warning.
  A message is encrypted with keys, not "pour la clé". Retirer du message affects recipients, not contacts.
- Put complete key-state reasons after "Motif :" with the following instruction separate. Use "pour" before
  arbitrary names/address lists to avoid required elision after "de". Date placeholders follow Dernière recherche.

- Use polite vous in prose and familiar French UI command labels.
- Keep données de connexion broader than mot de passe, phrase secrète for protected exports, and distinguish a signature appended to a message from a signature numérique.
- Surveiller une conversation matches the existing command; read counts include zero in one forms and retain the supplied count.
- Cc/Cci uses Alt+C/Alt+I; Insertion uses Alt+N alongside Outils Alt+O. Preserve literal English shortcut example with a French explanation.
- Do not add quotes around Undo Send subject placeholders, which already include quotation marks.

### Spanish encryption and settings transfer

- Use "contraseña" for the password protecting a key backup or settings export, as in the account dialogs.
- Use "huella digital" for a key fingerprint. Verifying a key means confirming its owner by comparing the
  fingerprint; checking a message signature alone does not confirm the owner.
- "Datos de acceso" includes saved sign-in tokens as well as passwords. After an unprotected export, the user
  must sign in again, which may use a browser rather than a password prompt.
- Use "firmar digitalmente" where needed to distinguish cryptographic signing from the signature text at the
  end of a message. Compose status describes protection applied when sending, not completed delivery.
- Use "clave utilizable" in missing-key guidance: an expired or revoked key also prevents encryption.
  "Quitar del mensaje" removes a recipient from its address fields, not from the address book.
- Put a key-state reason after "Motivo:" and separate the next instruction. The reason may be a full sentence
  with recovery instructions, so it does not fit naturally inside parentheses.

Context notes:

- Check the Flag submenu's runtime colour mnemonics too: each colour takes its first unused letter, and
  Clear Flag must use another. Account/folder context menus, Settings and folder-picker buttons have their
  own combined scopes beyond the main menus. With the three settings pages and the compose menus, recipient-key dialog and questions, the extended review helper covers 53 such scopes.

- Sign-in code cards require a provider-confirmed domain signature (`otp::of`). That authenticates the
  domain associated with the code, not the safety or trustworthiness of all message content. Avoid claiming
  that every forged or malicious message is excluded.

- Outlook.com and Microsoft 365 mail require browser/modern authentication; app passwords are not an alternative.
  This is already stated by `pe-autoconfig/src/app_password.rs::MICROSOFT_WARNING`, although the English provider
  introductions and Gmail/Outlook help contradict it. Google app passwords require two-step verification and an
  eligible account. Do not imply that every provider or account supports them. The focused followup and official
  provider sources are recorded under `provider-app-password-context` in the review state. The same distinction
  applies to password-not-accepted help; its focused followup is `provider-troubleshooting-context`.

- Deleting a message is permanent both inside Deleted Items and when the account has no Trash folder.
  `Core::trash_for`/`deletes_for_good` and the selection summary enforce this; all three platforms ask first.
  The English deletion help omits the missing-folder case. Qualify the normal move and describe both cases.

- Settings now have General, Reading and Downloading pages from `core/settings.toml`. Group headings have
  no access key or colon; `ui-settings-label` supplies the Mac label punctuation. Check each page's access
  keys together with OK, Cancel and Apply, and use `data-settings` for help navigation.
- In Windows Options, OK/Apply save pending settings and trusted-sender removals; Cancel discards changes
  since the last apply. Opening Windows Default apps is immediate and external: Cancel does not undo a
  default-app selection there, despite the new English Settings help claiming it does. Apply can prompt
  for a language restart. Mac/Linux settings take effect immediately, with a restart for a new UI language.

- The `undone-*` failure bar embeds the already-localized `messages` count phrase. Source and destination
  placeholders here are actual folder names. Moves, deletion and archiving restore local rows after failure;
  a refused flag/read-state change reverses that requested change. Separate a standalone single-message noun
  or pronoun from numeric agreement: CLDR `[one]` can include 21 or 101, so use exact `[1]` where required.

- Watched-conversation alerts obey notification settings and are suppressed while the main window is in
  front. Watching also enables alerts for messages in user folders, not every special folder. Do not promise
  that watched messages are always announced. Ignored conversations do not produce new-mail alerts.

- Search covers subjects, senders, recipients, attachment names and message text. Name those fields rather than
  translating the English draft's vague "people" literally.
- Encrypted search uses available private keys and downloaded sources; it does not guarantee that every message
  can be decrypted. The setting defaults on. Decrypted text is kept unencrypted in the local index; disabling it
  removes that indexed content and previews and restores the outer subject. Do not imply secure erasure.
- The list's lock/seal identifies encrypted/signed mail, not signature validity or verified ownership. A decrypted
  preview and protected subject depend on the index setting. New encrypted-mail notifications always use
  `list-encrypted`; unlike the English help's "until then", they do not switch to the decrypted subject.
- Agents cannot read encrypted message contents or attachments or search decrypted text. They can still receive
  outer envelope metadata; do not claim that encrypted messages are completely invisible to them.
- Address-based key lookup asks the address's domain first, then keys.openpgp.org when enabled and needed.
  An explicit fingerprint/key-ID lookup sends that identifier instead of an address. The keyserver switch leaves
  domain lookup available. Avoid the English note's implication that every lookup sends an email address.
- The new connections paragraph must also cover explicit key searches, not only lookup while encrypting.
  Private keys are encrypted in the mail database with a separate key kept alongside sign-in credentials;
  the database file alone cannot decrypt them. Avoid a literal key "lying beside" passwords.
- Autocrypt sends a public key when the sending address has one assigned and sharing is enabled. Inbox Classic
  may learn a usable sender key when a message is opened. Receiving a key does not verify ownership, and a
  different key for an address already in use waits for the user's choice. Describe public-key sharing directly,
  not as keys that "travel" or an app that "learns" a contact. Keep the Autocrypt control and Security-tab labels.
- An agent's message shown in the Outbox is queued for a delayed send. It has not been sent yet.
- Approval in the agent send dialog queues a message with a 30-second minimum delay (`agents::SEND_DELAY`).
  It is separate from the user's normal send-delay setting; quitting only accelerates the user's undoable sends,
  not the agent queue. Agent Undo cancels a queued message and cannot recall a delivered one.
- Undo Send cancels a message during the delay before sending and reopens it for editing. It does not recall
  delivered mail. `$subject` in send-status messages is already quoted by the caller.
- Message rules process new Inbox messages in list order while the app runs. Matching rules accumulate their
  actions until one moves the message out of the Inbox. `ui-col-rule-matches` labels the search criteria, not a count.
- The sender-address error should name the actual `ui-field-other-addresses` field in account properties.
- Text size changes the display zoom for reading and composing, not the formatting recipients see. Dark mode
  concerns background colors, not encryption; messages with their own backgrounds retain their design unless
  they provide a dark version.
- Removing an agent program deletes its permissions and activity history; the next connection asks for permission
  again. Clearing the history alone does not undo the agents' changes.
- `folder-holds-no-messages` refers to a folder that cannot contain messages (IMAP `\Noselect`), not an empty folder.
- Provider sign-in prompts also receive `ui-the-provider` when the provider has no known name. The sentence must
  work with both this fallback and names such as Google or Microsoft, without requiring an inflected name.
- `ui-event-span` joins dates or date-and-time values; for a same-day event, `$end` is just a time.
- `agent-original-not-downloaded` applies to both replies and forwards.
- Keep help references to menu items and buttons in sync when changing their labels.
- Help control labels (`help.rs::words`) lose access-key markers, ellipses and trailing colons. Add sentence
  punctuation outside `data-text` tags and check each rendered platform branch for duplicate prepositions.
- `ui-pictures-*` and the trusted-sender settings concern external images inside messages. `ui-list-pictures-*`
  concerns the sender's picture beside a message: a verified brand logo, then an Address Book picture for a verified
  sender domain, otherwise initials. Do not describe these as the same kind of picture.
- External images in encrypted message parts always require explicit permission when the message is opened,
  even with automatic image loading or a trusted sender (`view.rs`: encrypted parts use the clicked flag).
  Mention this exception when Settings/help says images are automatically loaded in all messages.
- Downloaded brand logos are stored and reused across app restarts, not once per run. Describe cached reuse
  across messages, not a promise of exactly one download per brand. When a download occurs, the logo server
  can see the request time and IP address. The English logo help still contains the older timing claims.
- `ui-download-limit` labels a storage-size selector (MB or GB) for each account. Exceeding the limit removes local
  downloaded copies; the messages remain on the server and can be downloaded again.
- `ui-picture-too-large` applies to an Address Book picture: at most 10 MB, with both width and height at most 8000
  pixels. These are upper limits, not required dimensions.
- "Contact" and "group" are a person and a group of the Address Book (Tools > Address Book), not the people Inbox
  Classic offers on its own when an address is typed.

Notes for translators:

- Colours in sentences ("Flagged 2 messages blue") take the language's own form through a selector on the colour (`done-flagged-color`), never the English name lowercased.
- Status texts that name a number of messages ("{ $messages } déplacés vers") choose by `$count` so the words agree
  with it (`[one]` and `*[other]`, more forms where the language has them); English has the one form under `*[other]`.

## Notes per language

Each new language's key terms and the rules its draft follows, for its reviewer.

- Use polite usted consistently, infinitive action labels, and Spanish «quotation marks».
- Use datos de acceso for credentials, contraseña for protected backups and huella digital for fingerprints.
- Distinguish firma de texto from firma digital and queued solicitudes from completed server operations.
- Use permissions/permisos for OAuth scopes; preserve code examples exactly.
- Cc/Bcc labels are CC/CCO and actual Spanish shortcuts Alt+C/Alt+O; explain retained English literal shortcut example in prose.
- Describe body cache exemptions, unavailable key storage, zero-address verification, persistent logo caches and conditional system associations precisely.

### Bahasa Indonesia (id)

Terms (Microsoft Indonesian, Outlook and Windows): Kotak Masuk; Kotak Keluar; Item Terkirim; Item Terhapus; Draf;
Email Sampah; Arsip; Semua Kotak Masuk; pesan; folder; akun; lampiran; bendera (Tandai dengan Bendera, Hapus Bendera;
the Flagged view and row state "Berbendera"); Kirim/Terima; Balas ke Pengirim (toolbar Balas); Balas Semua; Teruskan;
Tandai sebagai Sampah / Tandai sebagai Bukan Sampah (toolbar Sampah / Bukan Sampah); Pindahkan ke Folder / Salin ke
Folder; Batalkan (Undo; Cancel is "Batal"); Pilih Semua; Terbaru (Recent); Buku Alamat; kontak; grup; percakapan
(Pantau / Abaikan Percakapan); milis (mailing list), berhenti berlangganan (unsubscribe), Tetap Berlangganan (Don't
Unsubscribe); menus File, Edit, Tampilan, Alat, Pesan, Bantuan, Sisipkan; File > Akun; Opsi (Windows), Pengaturan (Mac
and Linux); Dari / Kepada / Cc / Bcc / Subjek; email (never "e-mail" or "surel" in the UI); kata sandi; unduh; masuk
(sign in), proses masuk (sign-in as a noun), lewat browser.
Colours: Merah, Oranye, Kuning, Hijau, Biru, Ungu, Abu-abu (lowercase after "diberi bendera").
OAuth: aplikasi masuk (sign-in app); ID klien; rahasia klien; penerbit (issuer); cakupan (scopes), with "(scopes)"
kept on labels; URI pengalihan; token. AI agent: agen AI.
Encryption: kunci publik / kunci privat; sidik jari; frasa sandi (passphrase), apart from kata sandi (password);
kata sandi aplikasi; terenkripsi, mengenkripsi, mendekripsi; ditandatangani, Tanda Tangani Secara Digital;
terverifikasi / belum diverifikasi; kunci yang dapat digunakan (usable key).
Stores: Manajer Kredensial (Windows), rantai kunci (Mac), keyring sistem (Secret Service) (Linux).

Plurals: Indonesian has only `*[other]`, and a noun after a number does not change ("3 pesan"). Plain messages
wherever the count stays in the text; a selector is kept only where English selects on a variable the text would
otherwise lose (`done-*`, `undone-*`, `transfer-not-*`, `pgp-error-missing-keys`), or where a single item reads
differently, using an exact `[1]` (never `[one]`), and `[0]` where English has it.

- Formal "Anda"; prose in the active voice; menu items and buttons short imperatives in Title Case as Microsoft
  Indonesian writes them ("Simpan Sebagai...", "Pindahkan ke Folder..."); settings check boxes in sentence case.
- Status lines put `$messages` first with a passive verb ("{ $messages } dipindahkan ke { $folder }"), so the count
  phrase needs no change; `their-folders` = "folder asalnya", `transfer-another-account` = "akun lain", both fitting
  "ke { $folder }". Indonesian has no case endings, so placeables never need inflection.
- Agent log entries are active past-tense verbs without a subject ("Memindahkan ...", "Meminta penghapusan draf ...")
  so requests stay requests; agent-log-unsubscribed records the user's approval ("Anda menyetujui ...") and names
  the message ("dari pesan “{ $subject }”").
- Provider sentences use "di situs web { $provider }", which works for "penyedia" (ui-the-provider) and names alike.
- The account footer is "tanda tangan"; cryptographic signing is "menandatangani (secara digital)" / "tanda tangan
  digital"; a key-state reason follows "Alasan:".
- Quotes “…” as English; decimal comma (2,4 MB); days Senin to Minggu; reply header "----- Pesan Asli -----";
  "Re: " and "Fw: " stay; invitation replies "Diterima:", "Tentatif:", "Ditolak:".
- Keys Ctrl / Alt / Shift / Del / Enter (Indonesian keyboards are US layout).
- Access keys: main menus F, E, T, A, P, B (File, Edit, Tampilan, Alat, Pesan, Bantuan), unique within every menu
  bar menu, submenu, the tray menu, the folder and account context menus and each Settings page with Terapkan (T).
  The Flag submenu's colours take M, O, K, H, B, U, A, so Hapus Bendera uses P. The message list's context menu has
  more items than letters: Tambahkan Pengirim ke Buku Alamat (P, with Balas ke Pengirim), Lihat Sumber (U, with
  Belum Dibaca) and Properti (O, with Salin ke Folder) share letters there; the toggled pairs (read/unread,
  junk/not junk) are never shown together. Some keys sit on less obvious letters to stay unique ("Salin ke Fo&lder",
  "Simpan Seba&gai...", "Pa&ntau Percakapan").

Review first:

- "Item Terhapus" against "Item yang Dihapus" (both appear in Microsoft products), "Email Sampah", "Berbendera".
- "aplikasi masuk" for sign-in app: it can read as "incoming app"; alternatives "aplikasi login" or "aplikasi
  proses masuk".
- Undo as "Batalkan" (brief) while Windows 11 often says "Urungkan"; "Tarik Kembali" for an agent's Take Back.
- Linux Preferences: written "Pengaturan" as the brief asks, although GNOME Indonesian uses "Preferensi".
- Mac system menu words (Keluar dari Inbox Classic, Sembunyikan Lainnya, Perbesar for Zoom) against macOS Indonesian.
- "Tetap Berlangganan" for Don't Unsubscribe, "Tetap Enkripsi" for Keep It Encrypted, "Cocok" / "Berbeda" for They
  Match / They Differ.
- The Linux search keywords (surel; pesan; kotak masuk; surat).

Review decisions: use pemilik kunci terverifikasi / memverifikasi pemilik kunci for ownership checks, memantau for Watch, menciutkan for collapsing quoted messages, and kredensial masuk for sign-in credentials. Write beri tahu as two words and use mengeklik as the inflected verb. Literal keyboard labels remain unchanged. The sender-to-book command uses Jadikan Pengirim sebagai Kontak; the raw-source context command uses Lihat Versi Asli to allow distinct menu access keys.

### Català (ca)

Terms: Safata d’entrada; Safata de sortida; Elements enviats; Elements suprimits; Esborranys; Correu brossa; Arxiu;
Totes les safates d’entrada; missatge; carpeta; compte (m.); fitxer adjunt (short: adjunt); bandera (Marca amb bandera,
Treu la bandera); Respon al remitent; Respon a tothom; Reenvia; Envia/Rep; Marca com a correu brossa / Marca com a correu legítim;
Mou a la carpeta... / Copia a la carpeta...; Desfés; Selecciona-ho tot; Recents; Llibreta d’adreces; contacte; grup;
conversa; Fitxer > Comptes; Eines; Opcions (Windows), Configuració (Mac), Preferències (Linux); De / Per a / Cc / Cco /
Assumpte; contrasenya; servidor; baixar (download), pujar (upload); iniciar la sessió (sign in); aplicació d’inici de
sessió; agent d’IA; identificador de client; secret de client; emissor; permisos (scopes).

Encryption: clau (pública, privada), empremta digital, signat / signatura, xifrat / xifrar / desxifrar, frase de pas
(passphrase, as GnuPG and Thunderbird in Catalan), OpenPGP, certificat.

Colours (agree with the feminine "bandera"): vermella, taronja, groga, verda, blava, porpra, grisa.

Plurals: `[one]` (exactly 1) and `*[other]` (0, 2 and more). A literal 1 in `[one]` is fine.

- Menus and buttons in the imperative second person singular, as Softcatalà and Microsoft do ("Obre", "Desa",
  "Imprimeix", "Surt"); sentence case.
- Prose addresses the user with "vós" as Softcatalà and Mozilla do ("Feu clic", "Escriviu", "el vostre compte").
- No elided article or "de" before a placeable (l’, d’): a head noun goes between ("del compte { $account }", "de la
  carpeta { $folder }", "el missatge { $subject }"), or a label and colon ("Destinació: { $folder }").
- `$messages` status lines put the count after a colon or choose the participle by `$count` ("Mogut" / "Moguts");
  `their-folders` = "les seves carpetes", `transfer-another-account` = "un altre compte", both fitting "a { $folder }".
- Quotes « » (and “ ” inside them), apostrophe ’ (U+2019) everywhere; day names lowercase.
- Keys in catalog prose Ctrl / Maj / Alt / Supr / Retorn; the help’s `<kbd>` keys stay English.
- "Re: " and "Fw: " stay; the reply header is "----- Missatge original -----".
- "Inbox Classic" takes no article ("d’Inbox Classic", "a Inbox Classic").
- The Mac's own system menus (mac.ftl) use macOS's Catalan infinitives ("Sortir d’Inbox Classic", "Retallar",
  "Enganxar"); the shared commands stay imperative.
- Raw network errors that the app shows in English ("connection error: …", "TLS error: …", "the server does not offer
  STARTTLS") are quoted in English in the help.
- Other words: testimoni (OAuth token), inquilí (Entra tenant), anell de claus (Linux keyring), Configuració del
  Sistema (macOS System Settings), subfinestra de lectura (reading pane), kB / MB / GB.
- Retain "bandera" for the coloured flag, "vós" in prose and "frase de pas" for protected backups/exports.
  Use "Marca com a correu brossa" / "Marca com a correu legítim" for the commands, "Brossa" / "No és brossa" in
  the compact toolbar. The macOS system commands retain their native infinitives.
- Rules "processen" messages; "ordenen" is reserved for sorting a list. Additional sender addresses use the
  label "Altres adreces d’enviament", also named in the corresponding core error.
- Use "credencials d’inici de sessió" when passwords and OAuth tokens are both included. Unprotected exports
  require signing in again, possibly through the browser. Distinguish "signatura digital" from account signatures.
- Compose explanations and tooltips keep polite vós; short command labels keep their imperative singular.
  Protection is applied "en enviar-lo". Use "clau utilitzable" for missing/unusable-key guidance, and introduce
  complete key-state reasons with "Motiu:" before a separate instruction. Recipient removal affects fields, not contacts.
- The compose menu uses Alt+N for "Insereix" to avoid Eines (Alt+I). "Cerca la clau" uses Alt+E to avoid
  "Conserva l’actual" (Alt+C) in the combined recipient-key dialog.
- Provider prompts use the provider name followed by a colon so named providers and the fallback work without
  changing the article or preposition. Cc/Cco controls use Alt+C / Alt+O on Windows and Linux.

- Agent actions use "cancel·lar subscripcions" and "llistes de correu", matching the existing reader command.
  A cancellation is a request, not a guarantee. "Text de la signatura" is the optional account footer, distinct from "signatura digital".
- Keep "descartar l’esborrany" for abandoning an agent-created draft and explain its permanent removal. Saving,
  including autosave, ends agent access; opening alone does not. Prose keeps vós, while buttons use singular imperatives.

- Use polite vós in prose and singular imperative command labels; use curly apostrophes and «» quotation marks.
- Keep credencials d’inici de sessió broader than contrasenya and frase de pas for protected exports.
- Seguir una conversa matches the command, and bandera is the flag term. Catalan one applies to exactly 1.
- Cc/Cco uses Alt+C/Alt+O; Insereix uses Alt+N alongside Eines Alt+I. Preserve literal English shortcut examples with a Catalan explanation.
- Use field, option, button or view noun heads when an inserted imperative or plural label would make the sentence awkward.
- Do not add quotes around Undo Send subject placeholders, which already include quotation marks.

### Čeština (cs)

- Use rozesílací seznam for mailing lists, including newsletters; do not narrow this to poštovní konference.

Terms: Doručená pošta; Pošta k odeslání; Odeslaná pošta; Odstraněná pošta; Koncepty; Nevyžádaná pošta; zpráva;
složka; účet; příloha; příznak (Označit příznakem, Zrušit příznak); Odpovědět všem; Přeposlat.

Plurals: `[one]` 1, `[few]` 2 to 4, `*[other]` 0 and 5 or more; `[many]` (fractions only) is left out.

- Formal "vy" ("Zadejte", "Klikněte", "váš" lowercase); menu items and buttons in the infinitive ("Odpovědět",
  "Uložit"), only the first word capitalised, on the Mac too.
- Past participles agree by `$count` ("Přesunuta 1 zpráva", "Přesunuty 3 zprávy", "Přesunuto 5 zpráv"); `$messages`
  stays nominative ("Stahování: { $messages }").
- Folder names do not inflect: "(cíl: { $folder })", or "do složky { $folder }" only where `$folder` is always a real
  folder name; `their-folders` = "původní složky", `transfer-another-account` = "jiný účet".
- Quotes „…“; keys Ctrl / Shift / Del as on Czech keyboards.
- Rules process messages: "zpracovávat", not "třídit", because actions also include marking and notifications.
- Use "digitální podpis" for cryptographic signatures and "podpis" for text appended to a message.
  A valid signature and verified ownership of a key are separate states. "Otisk" identifies a key;
  a displayed key name can instead be an address or fingerprint, so phrase around it without inflection.
- Use "přihlašovací údaje" when passwords and browser/OAuth credentials are both meant. Transferred accounts
  without credentials need sign-in again, not necessarily a password prompt.
- Compose fields: "Kopie" and "Skrytá kopie" (Windows Alt+K / Alt+S). Address-book compose action:
  "Napsat zprávu". Native letters with diacritics are valid menu access keys; check all shared menus/dialogs.
- Desktop notifications are "oznámení"; use "upozornit" as the verb in the new-mail command and checkbox.
- Compose wording describes protection „při odeslání“ and uses „použitelný klíč“ for usable keys. Keep infinitive
  controls/tooltips and formal plural prose. Signature integrity and verified key ownership remain distinct.
- Recipient counts use one/few/other; nominative „2 příjemci“, „5 příjemců“, but „pro 2 příjemce“ in missing-key
  guidance. Names/addresses stay uninflected after a colon or a head noun such as „adresu“.
- Complete key-state reasons follow „Důvod:“, dates „Poslední hledání:“. „Najít klíč“ uses Alt+K to avoid
  „Použít nový klíč“ (Alt+N) in the recipient-key dialog. Unencrypted sending requires removal of inherited
  text/images/attachments. Use „Oranžová“ consistently with the reading-security help.

- Agent consent uses "odhlásit odběr zpráv" and "rozesílací seznam" for mailing lists, including newsletters.
  Controls retain "Odhlásit odběr" / "Neodhlašovat" (Windows O/N). A request does not guarantee that mail stops.
- Counted subscription titles use "váš odběr", "vaše 2 odběry" and "vašich 5 odběrů". Failure logs label the
  subject as "Zpráva:" and refusal logs use "Odesílatelé:" before the address list; placeholders stay uninflected.
- Keep "zahodit koncept" for discarding an agent-owned draft and explain permanent removal in help. Saving,
  including autosave, ends agent access; opening alone does not. "Textový podpis" distinguishes the account footer.

- Keep formal Czech instructions and infinitive controls. Use Vrátit změny za období for Undo Since and Vrátit změny for Take Back; access key R avoids Vymazat in the agent window.
- Use counted Czech participles with integer one/few/other forms; distinguish digitální podpis from textový podpis and ověření vlastníka from signature validity.
- Requested server folder creation/renaming is phrased as Požadováno rather than completed. Nedostupné úložiště klíčů does not necessarily imply lost keys; saved/decrypted temporary attachments may remain after closing.

### Dansk (da)

- Use afmelding and afmeldingsside for leaving a mailing list. The full menu label is Afmeld abonnement på listen; the bar button may remain shorter.

Terms: Indbakke; Udbakke; Sendt post; Slettet post; Kladder; Uønsket mail; meddelelse ("mail" as the mass noun);
mappe; konto (pl. konti); vedhæftet fil; flag (sætte flag på, Fjern flag); Svar alle; Videresend; Adressekartotek (as
Outlook Express).

- "du" everywhere; questions as "Vil du ...?"; menus and buttons in sentence case.
- Quotes »...«, apostrophe ’. No genitive -s on placeholders or provider names: "på webstedet for { $provider }",
  "nøglen tilhørende { $name }".
- Past-tense status lines agree with the count ("Markerede 1 meddelelse som læst" / "... som læste"); colours agree
  with the neuter "flag" ("Satte rødt/gult/grønt/blåt/gråt flag på").
- Keys Ctrl / Skift / Delete / Enter; Options, Settings and Preferences are all "Indstillinger".
- Keep "meddelelse" for a message, "mail" for mail generally, and "Adressekartotek" for the address book.
  "Adgangsfrase" is a passphrase; "Legitimationsstyring" is the Windows Credential Manager.
- Rules "behandler" messages; "sorterer" is reserved for ordering a list. Criteria are "opfyldt".
- The appended message footer is "signatur"; cryptography uses "digital signatur" and "signere digitalt".
  Key ownership is "bekræftet"; use "fingeraftrykkene stemmer overens" for the comparison.
- "Loginoplysninger" includes passwords and browser sign-in tokens. Transfer without a passphrase requires
  signing in again, which may mean entering a password or using the browser.
- Use "Tilslut" for connecting an agent and "Rediger" for changing its permissions. Cc / Bcc retain Alt+C / Alt+B.
- A key label can be a name, address or fingerprint. Use "nøglen { $name }" where the owner is not known.
- Logos are cached and reused across messages; avoid implying a fresh download on every app launch.
- Compose status describes protection »når du sender den«.
  Keep direct du wording, meddelelse and digital signatur; signatures do not by themselves confirm key ownership.
- Use »brugbar nøgle« for keys that must be usable, »Årsag:« before complete key-state explanations and
  »Seneste søgning:« before dates. Unencrypted sending requires removing inherited text, images and attachments.
- Help task titles use the imperative, »Signer og krypter en meddelelse«. Status colors match the reading-security
  help (Orange); per-recipient icons differ across platforms. Recipient removal affects message fields, not contacts.

- Agent controls retain "Afmeld" / "Afmeld ikke" (Windows A/I). Use "afmeldingsanmodning" for a request,
  not a completed cancellation. Logs identify the subject with "Meddelelse:" and sender addresses with "Afsendere:".
- Keep "kassere en kladde" and explain permanent removal of agent-owned drafts. Saving, including autosave,
  ends agent access; opening alone does not. "Signaturtekst" is the optional account footer, distinct from "digital signatur".

- Use Fortryd ændringer siden… for the period-based Undo Since command, with Windows Alt+S. Retain Fortryd for Take Back and Cc/Bcc Alt+C/Alt+B; all 61 current scopes pass.
- Keep du instructions, meddelelse, signaturtekst versus digital signatur, and bekræftelse af nøglens ejerskab. Counted status adjectives agree independently: 1 læst/ulæst/markeret, plural læste/ulæste/markerede.
- Queued folder operations use Anmodede om at oprette/omdøbe, imported messages Satte i kø. Key storage can be unavailable or locked rather than lost; attachment previews do not imply that opened decrypted files stay off disk.

### Hrvatski (hr)

- Use otkazivanje pretplate for leaving a mailing list, not literal izlazak.

Terms: Ulazna pošta; Izlazna pošta; Poslane stavke; Izbrisane stavke; Skice; Neželjena e-pošta; poruka; mapa; račun;
privitak; zastavica (Označi zastavicom); Odgovori svima; Proslijedi.

Plurals: `[one]` 1, 21, 31...; `[few]` 2 to 4, 22 to 24...; `*[other]`. `[one]` never holds a literal 1: where English
means the single one with no number, an exact `[1]` branch comes first and `[one]` keeps `{ $count }`.

- Second person plural, lowercase ("vi", "vaš"), imperatives in -ite ("Kliknite", "Odaberite").
- `$messages` goes after a colon ("Premješteno: { $messages }") so no participle agrees with it.
- Destinations that can be `their-folders` or `transfer-another-account` read "(odredište: { $folder })"; otherwise
  the name follows "mapa" ("u mapi { $folder }", "u mapu { $folder }") and stays nominative.
- Quotes „…“; days of the week lowercase; keys Ctrl / Shift / Del.
- Folder names follow Outlook on every platform, not Apple Mail's "Smeće" and "Poslano".

Review notes (round 2):

- Commands use the imperative singular; instructions keep the formal plural. Write To is "Napiši poruku".
- Pair "Označi kao neželjenu poštu" / "Označi kao poželjnu poštu"; the folder remains "Neželjena e-pošta".
- Rules "obrađuju" messages; "sortiranje" describes the displayed order. Mailing list is "lista e-pošte".
- Use "baza pošte" for the local mail store, "otisak ključa" for a cryptographic fingerprint, and "digitalni
  potpis" to distinguish cryptographic signing from an account's signature text. Key verification confirms
  ownership; check every listed address before accepting it. A key label may be a name, address or fingerprint.
- "Podaci za prijavu" includes passwords and OAuth credentials. An unprotected transfer requires another
  password or browser sign-in. Inflect a head noun before dynamic names, or use a colon/parentheses.
- Cached brand logos are saved and reused; verified sender domains do not prove a person's identity.
- All 46 actual menu/dialog scopes have unique access keys, including the three settings pages. Croatian letters
  are used where needed. Cc/Bcc use Kopija / Skrivena kopija with Alt+K / Alt+S, matching Windows and GTK controls.
- Core review: status counters use separate labels for progress and totals, so `$messages` stays nominative.
  `$done` in cross-account transfers is the item being attempted, not a completed-success count.
  Mixed permanent-delete prompts keep `$count` and `$total` independent; move/copy instructions use formal plural.
- Calendar intervals greater than one use "Razmak između ponavljanja:" with a counted nominative phrase, including
  21/31 and the year form "godina". Weekday names appear in parentheses, without requiring an inflected placeholder.
- Agent logs distinguish a message added to "red za slanje" from a message actually sent. Permissions describe access
  through Inbox Classic. The full organize permission explains deletion as moving to Izbrisane stavke.
- "Vlasništvo ključa potvrđeno" identifies verified key ownership separately from a valid "digitalni potpis".
  "Dešifrirano vašim ključem" describes decryption. A locked private key requires importing its own backup again;
  the missing system protection key is not that backup. Publication requires confirming every listed address.
- Use "datoteka s postavkama" and "Postavke i računi programa Inbox Classic", not "postava", for setup transfers.
  `setup-skipped-unreachable` can name either an account or a sign-in app; use a neutral "Preskočeno:" and refer to
  re-adding the corresponding sign-in app. Unencrypted temporary attachment copies older than a day are removed
  when the app starts, not automatically exactly one day after opening.
- Linux Preferences is "Postavke"; keep the native Mac menu labels "Zatvori Inbox Classic" and "Zumiraj".
  Indexing labels count remaining messages; failed-file summaries keep failed and total counts independent.
- Removing an agent program removes its entry and saved access/history, not the installed program. The installer's
  account is a "korisnički račun u sustavu Windows". Uninstalling local mail leaves server mail intact.
- Store descriptions say that quoted text is hidden, not summarized, and that downloaded mail is available offline.
  Browser sign-in provider names and the generic fallback remain uninflected in parentheses.
- Help uses "objedinjeni prikaz" for combined folders and explains hidden quoted text separately from a collapsed
  conversation ("sažeti razgovor"). Search indexing does not require the user to open or mark a message read.
  Use "mogućnost" before long setting labels and quote them when needed to keep the rendered sentence grammatical.
- Rules use "kriteriji" and "lista e-pošte"; folder expansion is "proširiti/sažeti", not opening/closing.
  Replies hide quoted text ("skrivena"), rather than summarizing it. Account signatures are added below the text.
- Attachment reminders currently recognize EN/DE/ET/ES/FR only, not Croatian. Undo Send is available only during
  the send delay (default ten seconds); quitting the app attempts immediate sending. Failed sends are retried,
  not guaranteed to succeed. Permanent deletion also applies when an account has no deleted-mail folder.
- Settings help uses "Postavka" or "Mogućnost" before quoted control labels; send delay is "koliko dugo poruka
  čeka", not the ambiguous "koliko poruka čeka". Use explicit punctuation after stripped download labels.
  Windows Cancel keeps prior Apply results and external default-app choices; Mac/Linux apply immediately except
  language. Encrypted parts still require permission for external images, even for trusted senders. One-time
  codes use "uvećanim znakovima" for large type, not "velikim slovima" (uppercase).
- Account/privacy help keeps "podaci za prijavu" broad enough for browser credentials, including removal and
  setup transfer. Sign-in apps need mail-server support as well as OpenID Connect. Use "lista e-pošte" and
  "otkazivanje pretplate"; acceptance of a direct unsubscribe request is not a guarantee of no future mail.
  Links to web pages open in the browser, mail links use the default mail app, and allowed attachments open
  externally after a temporary copy is saved. A replacement contact key waits for selection in its properties.
- Encryption help uses "otisak ključa", never "otisak prsta"; a valid digital signature and confirmed key ownership
  are distinct. Check all addresses before confirming ownership. Contact photos confirm a domain, not a person.
  Calendar help uses "pozivnica za događaj" and "vremenska zona"; floating event times remain as written.
  Agent permissions describe access through Inbox Classic, and removing an agent entry does not uninstall it.
- Troubleshooting quotes the current localized errors and leaves raw low-level English errors recognizable.
  A requirement for TLS does not confirm the password is valid. Use provider-supported ports/security modes;
  describe retries as attempts, not delivery promises. Damaged mail may be unreadable by this app, not all apps.
  Browser sign-in is required for Outlook.com; Gmail app passwords depend on account eligibility and two-step
  verification. Two-step verification alone does not mean an app password is needed.
- Search syntax stays literal. The search index folds č/ć/š/ž, but đ and d remain distinct. Do not promise that
  a minus negates every operator: date, age and size filters currently ignore it. `after:` includes the given day.
- The sign-in-page file contains a URL. Account removal clears saved sign-in credentials, including browser tokens.
  Address suggestions use "Unos odabrane adrese", not "Preuzimanje osobe"; removing an automatic suggestion leaves
  saved Address Book contacts and groups intact. Combined views are "prošireni" / "sažeti", not open/closed folders.

- Agent unsubscribe additions use "lista e-pošte" and "zahtjev za otkazivanje pretplate" consistently.
  The title keeps the count in all one/few/other branches, including 21. Failure/refusal logs label the
  actual subject as "Poruka:" and sender addresses as "Pošiljatelji:". Buttons retain O/N on Windows.
- Use "odbaciti skicu" for discarding an agent-owned draft, with permanent removal explained in help.
  Saving, including autosave, ends the agent's access; opening alone does not. The account footer is
  "tekst potpisa", separate from a digital signature. Permission descriptions name all allowed actions.
- Compose protection is applied "pri slanju". Keep digital signature validity separate from confirmed
  key ownership ("Vlasništvo ključa potvrđeno"). Use "upotrebljiv ključ" when an encryption key must be usable.
- The encrypted status uses [1] only for a single named recipient, then one/few/other with the count
  ("21 primatelj", "2 primatelja", "5 primatelja"). After "za", all plural counts take "primatelja".
- Complete key-state reasons follow "Razlog:" on a separate line, dates "Posljednja pretraga:". Names and address
  lists remain uninflected after a head noun or colon. Short controls keep singular commands; help keeps formal plural.
- Keep "Jantarna" for warning status, matching the reading-security help. Unencrypted sending requires removal
  of inherited text, images and attachments. Encrypted drafts use the sender's key without a digital signature.

- Use Poništi promjene iz razdoblja… for Undo Since, Windows Alt+R; retain Kopija/Skrivena kopija Alt+K/Alt+S. All 61 current menu/dialog scopes pass.
- Keep formal plural help instructions and singular imperative controls. Croatian one includes 21/31: retain numeric counts; use exact [1] only for a single page and a neutral counted total for plural PDF-page links.
- Queued server actions use Zatraženo stvaranje/preimenovanje and Dodano u red za uvoz. An unavailable or locked system store does not prove a lost protection key. Record already decrypted search content separately from key removal and attachment previews separately from external temporary copies.

### Italiano (it)

Terms: Posta in arrivo; Posta in uscita; Posta inviata; Posta eliminata; Bozze; Posta indesiderata; messaggio; cartella;
account (masculine, invariable); allegato; contrassegno (contrassegnare); Rispondi a tutti; Inoltra; Bcc: Ccn; unread:
"da leggere".

- Informal "tu" ("Fai clic", "Scegli", "Inserisci").
- Message rules "elaborano" messages; reserve "ordinare" for the display order of a message list.
- Translate blocklist as "lista di blocco". In count summaries, use singular agreement when one item is possible.
- Use "firma digitale" where needed to distinguish cryptographic signatures from account signatures.
- Compose status describes protection applied "all’invio", not a completed delivery. Use "chiave utilizzabile"
  when sending needs a usable key, including expiry/revocation constraints. Encrypt "con" keys, not "per la chiave".
- Put complete key-state reasons after "Motivo:" with the next instruction separate, rather than in parentheses.
  Removing a recipient changes the message address fields, not the address book.
- Keep "passphrase", "chiave privata", "chiave pubblica" and "impronta digitale" consistent; key verification
  confirms ownership and requires checking every listed address before confirming.
- Participles agreeing with `$messages` choose by `$count` ("spostato" / "spostati"); "messaggio" is masculine,
  "posta" feminine ("Segna come indesiderata").
- `their-folders` = "cartelle diverse", so "spostati in { $folder }" works without an article;
  `transfer-another-account` = "un altro account".
- Sentence case; folder names keep their capitals. Quotes “ ” and apostrophe ’.
- Keys in catalog prose Ctrl / Maiusc / Canc, help `<kbd>` stays English; the Help menu is "?" as Italian Windows
  writes it. Raw network errors ("TLS error") are quoted in English in the help.

- For agent actions, use "annullare l’iscrizione" and "mailing list" with the existing reader command. An unsubscribe
  is a request, not a guarantee. "Testo della firma" is the optional account footer, distinct from "firma digitale".
- Draft removal uses "eliminare". Agents can permanently remove only their own unchanged drafts. Saving, including
  autosave, ends their access; opening a draft alone does not.

- Use Annulla modifiche for agent Take Back, distinct from Annulla in Cancel controls; Annulla modifiche del periodo for Undo Since.
- Prefer anteprima and riquadro for inline attachment previews; firma digitale valida and proprietario della chiave verificato distinguish signature integrity from ownership.
- Describe pending server operations as requests, and credential-store failures as temporary unavailability unless loss is established.

### Latviešu (lv)

Terms: Iesūtne; Izsūtne; Nosūtītie vienumi; Izdzēstie vienumi; Melnraksti; Nevēlamais e-pasts; ziņojums; mape; konts;
pielikums; karodziņš (Atzīmēt ar karodziņu); Atbildēt visiem; Pārsūtīt; Cc / Bcc: Kopija / Diskrētā kopija.

Plurals: `[zero]` (n%10 = 0 or n%100 = 11 to 19, genitive plural "10 ziņojumu"), `[one]` (n%10 = 1 and n%100 != 11, so
also 21, 31, 101), `*[other]` ("2 ziņojumi"). `[one]` always uses `{ $count }`; an explicit `[1]` branch comes first
where the singular reads better ("Pārvietot ziņojumu").

- Polite plural "jūs" ("Noklikšķiniet", "Ievadiet"); menus and buttons in the infinitive, sentence case.
- A verb or participle next to `$messages` agrees through `$count` (`[one]` Pārvietots, `*[other]` Pārvietoti).
- For actual folder names, inflect a head noun and quote the name ("uz mapi „{ $folder }”",
  "mapē „{ $from }”"). Where a destination can instead be `their-folders` or
  `transfer-another-account`, phrase the sentence to accommodate that fallback too. The current completion and
  transfer statuses use the label "Mērķis:" with "attiecīgās mapes" / "cits konts" as nominative fallbacks.
- Quotes „…”; days of the week lowercase; keys unchanged.
- Access keys on ASCII letters only (no ā, č, ē and so on).

- Agent permissions use verbs for the available actions. Keep "adresātu saraksts" and "atteikties no abonēšanas"
  consistent with the reader command. The Windows unsubscribe buttons retain distinct ASCII A/N keys.
- Agent logs use third-person past-tense verbs for agent actions and polite plural for user decisions. Send logs
  describe queuing; an absent Outbox entry does not prove delivery. Subjects and actual folder names follow
  an inflected head noun and remain unchanged inside quotes. Use "darbība atsaukta" in the log wrapper.
- Agent-owned draft removal is permanent. Saving in the editor, including autosave, ends the agent's access;
  opening alone does not. "Paraksta teksts" is the optional account footer, distinct from "digitālais paraksts".
- The email warning says that message content is data, not instructions to follow. The unsubscribe quota counts
  user-approved list requests per program over the preceding 24 hours, including failed attempts.
- Compose statuses describe protection of the sent message ("Ziņojums tiks nosūtīts ..."). Keep "Atslēgas piederība apstiprināta"
  separate from signature integrity. "Izmantojama atslēga" must be usable, not merely found. Dates follow
  "Pēdējā meklēšana:", full key-state reasons follow "Iemesls:" on a separate line.
- Encrypted status has exact [1], then counted zero/one/other: "11 adresātu", "21 adresāts", "2 adresāti".
  Missing-key text uses dative forms: exact [1], counted one ("21 adresātam") and other ("11 adresātiem").
  Instructions after counted one address multiple recipients; placeholders remain uninflected after a colon.
- Use "Pievienot savu publisko atslēgu" for the sender's selected address. The encryption confirmation uses
  "&Atstāt ieslēgtu" (A), distinct from "&Izslēgt šifrēšanu" (I); all access keys stay ASCII.
- Help uses quoted controls after pogas/opcija/logs/mapē and avoids gendered user participles. Keep "Dzintara"
  for warning color. Encrypted drafts use only the sender's key without a digital signature. Inherited encrypted
  text, images and attachments must be removed before unencrypted sending.
- Attachment reminders recognize English, German, Estonian, Spanish and French phrases, not Latvian. Avoid
  a Latvian trigger example or a claim that plain text looks identical in every mail app. The broader catalog
  review remains in progress; current menu/dialog mnemonic checks are recorded below.
- Menus and list columns use "Sūtītājs"; search covers sender/recipient names and addresses, not just names.
  Use "Meklēšanas vieta" for a scope that can also be a combined view. Empty message lists say "ziņojumi".
- Notification senders use a label after a colon; account/folder names follow a head noun inside quotes.
  Outbox status subjects arrive already quoted. The agent queue time is the earliest possible sending time.
  "Paraksta teksts" also names the signature editor and account button. "Pasta datubāze" names the local mail store.
- The shared Remove control uses ASCII T and the account signature button uses S. Main, context, tray and sort
  menu keys are coordinated with the shared dialogs, including read/unread and junk/not-junk variants.
  The agent-dialog M collision was subsequently resolved with U on the connection checkbox.
- The image-insertion error covers file-read failure and lists PNG, JPEG, GIF and WebP, up to 10 MB.
  English and the Windows picker filter omit WebP although the core accepts it; app code is outside this review.
- A direct unsubscribe result says "Atteikšanās pieprasījums pieņemts". HTTP success confirms acceptance,
  not that future mail will stop; the email route still requires sending the prepared message.
- Calendar floating times say "laika josla nav noteikta". An opening error does not prove that no calendar app
  is installed. Blocked pictures reduce tracking opportunities; they do not guarantee anonymity.
- Account removal deletes local mail and saved sign-in credentials; server mail remains, but local-only mail
  is lost. Keep app-password availability conditional and direct Microsoft accounts to browser sign-in here.
- Rule counts use zero/one/other in the nominative: "11 ziņojumu", "21 ziņojums", "2 ziņojumi". Completed-rule
  status uses the accusative after "apstrādāja": counted one "ziņojumu", other "ziņojumus". Rules do more than sort.
- The agent-connection checkbox uses ASCII U. The previously recorded M/M clash is resolved; all 55 checked
  menu/dialog scopes are collision-free at this checkpoint. Keep "ziņojums" in attachment commands too.
- The sign-in app secret checkbox starts with its action: "Noņemt saglabāto klienta noslēpumu". A newly entered
  secret takes precedence over removal. Names and identifiers use quoted head nouns or labels, without inflection.
- Contact import/export reports use active verbs with accusative count forms: counted one "kontaktpersonu",
  other "kontaktpersonas" (also 0/10/11). Each import count selects independently. Contact deletion retains exact
  [1] and the numeric placeholder in counted one. Key verification retains exact [1] for a single address.
  Exact [0] explains that a key without email addresses cannot store an ownership confirmation.
- Key ownership is "atslēgas piederība apstiprināta", distinct from signature integrity and key usability.
  Fingerprints remain "pirkstu nospiedums". Verification names may be addresses/fingerprints, so use an explicit
  key label. Removing a key prevents use of that key, without denying alternate keys or already decrypted text.
- Send countdowns describe planned sending; failure to Undo Send does not prove delivery. Subjects arrive quoted.
  Cached-mail limits spare drafts and messages opened since startup. Setup files carry no mail, so only server-held
  messages can be downloaded on another computer. Unprotected transfers require signing in again, including OAuth.
- Encrypted search depends on successful decryption. Its index is unencrypted; agents exclude decrypted content
  but still search ordinary mail. Logos are cached and refreshed; verified domains do not prove personal identity.
  Preview notes describe not executing scripts. Keep "ziņojums" in PDF/attachment settings.
- Encrypted search uses ASCII E. All 60 checked menu/dialog scopes are collision-free, including key creation,
  ownership verification, imports and group-member picking. Shared guidance avoids platform-specific parent menus.

- Core security details distinguish "Atšifrēts" from "Šifrēts" and say "atslēgas piederība apstiprināta"
  for verified ownership. Key publication requires confirming each address; a returned list is not one address.
- Complete counted `$messages` phrases stay intact after status labels. Nominative zero counts use genitive
  plurals, while accusative/dative actions retain their own endings. Preview navigation has exact [1].
- SetupSkippedUnreachable can name an account or a sign-in app; use "ieraksts" and explicitly name the sign-in app
  in recovery instructions. Decrypted attachment copies are cleaned at startup once older than a day.
- Platform search uses "Meklēšanas vieta" for folders and combined views. Save failures use independent labeled
  counts. GTK provider guidance retains app-password conditions and Microsoft browser sign-in.
- Mac Zoom changes window size; account signature buttons say "Paraksta teksts". Agent removal deletes its access
  record, not the installed program. Undo Since selects a "laikposms"; its confirmation is "Atsaukt darbības".
- Compose Cc uses ASCII O on Windows and GTK, distinct from Tools K; Bcc keeps D. Other tested scopes remain clear.
- Installer scope is the Windows user account; optional data removal includes local settings and mail.
  Store descriptions refer to downloaded mail for offline reading and to the actual classic pane layout.
- Use "Temats" for an email subject, including menus, columns, compose fields, search and help. Keep "tēma"
  for a help topic. "Vērot sarunu" is the conversation command; keep its wording consistent in shortcut help.
- Agent folder creation and renaming are queued requests ("Pieprasīja ..."). List reads count rows, which may
  represent conversations or combined views; use "saraksta ieraksti" and a separate list label. Attachment
  summaries count read operations. Undo totals count actions at least partly undone, not guaranteed complete reversals.
- A locked private key can mean an unavailable system store; check access before restoring a backup. A valid
  signature that cannot be linked to the sender does not establish another person's identity. Preview failure
  and file-size messages describe the actual limit or failed operation, without claiming the file itself is invalid.
- Settings and help distinguish a plaintext mail database, encrypted private keys, and default system credential
  storage. Removing local data includes contacts, keys and the Outbox; the Windows uninstaller leaves system
  credential entries. No test suites were run for this contextual followup.

### Lietuvių (lt)

Terms: Gauti laiškai; Siunčiami laiškai; Išsiųsti laiškai; Panaikinti laiškai; Juodraščiai; Nepageidaujami laiškai;
laiškas; aplankas; paskyra; priedas; vėliavėlė (Žymėti vėliavėle); Atsakyti visiems; Persiųsti.

Plurals: `[one]` 1, 21, 31 (not 11); `[few]` 2 to 9, 22 to 29; `*[other]` 0, 10 to 20, 30 (genitive plural); `[many]`
(fractions only) is left out. `[one]` uses `{ $count }`, never a literal "1".

- Polite plural "jūs", lowercase; menu items and buttons are infinitives. Inbox Classic is feminine (programa).
- `$messages` goes after a colon ("Archyvuota: 3 laiškai"); destinations read "(paskirtis: { $folder })" rather than
  "į { $folder }".
- Account, domain and folder names never inflect: they follow a noun in the genitive ("paskyros { $account }"); special
  folders in running text are quoted (aplanke „Siunčiami laiškai“).
- `$provider` sentences use "svetainėje, kurią valdo { $provider }", so `ui-the-provider` fits too.
- Quotes „…“; `<kbd>` keys stay English.
- Review first: the "... laiškai" folder set (Lithuanian Outlook versions differ) and the "(paskirtis: ...)" pattern.

- Agent additions retain "adresatų sąrašas" and use "prašymas atsisakyti prenumeratos". Logs label the
  message subject with "Laiškas:" and sender addresses with "Siuntėjai:". Keep the numeric count in all
  title branches, including 21. Windows unsubscribe buttons retain distinct A/N keys.
- Use "atmesti juodraštį" and explain that agent-owned drafts are permanently removed. Saving in the editor,
  including autosave, ends the agent's ability to edit/discard; opening alone does not. The optional account
  footer is "parašo tekstas", separate from cryptographic signing. Quoted controls follow an inflected head noun.
- Full agent help distinguishes approval, queuing and sending, and removal of saved program access from uninstalling.
  Email content is data, not instructions to follow. Normal deletion moves mail to the deleted-mail folder;
  an absent destination does not permit permanent deletion. Only the agent’s own drafts not yet saved by the user
  can be discarded permanently.

- Remaining agent core: send logs use "įtrauktas į siuntimo eilę" at queuing time. The Undo error says the
  message is no longer in "Siunčiami laiškai"; manual removal can also cause this, so it does not prove delivery.
  Reply/forward headings put an inflected "laiškas" before the untouched quoted subject. The number of new
  recipient addresses follows "skaičius:". Access summaries capitalize the first permission at runtime.
  Agent encrypted-message errors describe inaccessible content, without promising the user can decrypt it.
- Compose statuses describe protection when sending, not protection already applied to the draft. Keep
  "Rakto savininkas patikrintas" separate from signature validity. A "tinkamas raktas" must be usable for encryption.
- Encrypted recipient status and missing-key guidance use exact [1] for one named recipient or singular instructions,
  then counted one/few/other forms. The one category also covers 21/101; subsequent instructions address multiple
  recipients there. Missing-key status retains the count in every category. No endings are attached to placeables.
- Use "Pridėti savo viešąjį raktą" and "Palikti šifravimą" for compose actions. In the recipient-key dialog,
  "Siųsti neši&fruotą" uses F, distinct from the pending replacement action "Naudoti &naująjį raktą" (N).
- Help keeps quoted labels after an inflected head noun (mygtuką, parinktį, lange, aplanke) and "Gintarinė"
  for warning status. Encrypted drafts use only the sender's key, without a digital signature. Inherited encrypted
  text, images and attachments must be removed before sending unencrypted.
- The attachment reminder recognizes English, German, Estonian, Spanish and French phrases, not Lithuanian.
  Do not promise identical plain-text rendering in every mail app.
- Reviewed menus use "skaitytas" consistently for the read flag. Sending/receiving all means all accounts.
  Search covers sender/recipient names and addresses; describe these fields rather than searching "in senders".
- Notification senders and account names use labels or an inflected head noun, never an inflected placeable.
  Outbox subjects arrive already quoted. The agent wait time is the earliest sending time, not promised delivery.
  "Įtraukimo laikas" is the queue timestamp; combined search scopes use "Paieškos vieta".
- The signature editor and its account-list button say "Parašo tekstas". The Windows button uses T and the
  shared Remove button uses Š, distinct across account, agent, contact, recipient and key dialogs.
  Shared message/folder menu keys were checked together, including read/unread and junk/not-junk variants.
- Insert Picture accepts PNG, JPEG, GIF and WebP up to 10 MB. Its error describes insertion failure and those
  supported types; the English list omits WebP even though the core accepts it.
- Unsubscribe uses "prašymas atsisakyti prenumeratos". A successful direct request reports acceptance only;
  an HTTP success response does not establish that future mail will stop. A mail request still requires sending.
- Calendar floating times say "laiko juosta nenustatyta": a missing or unusable zone is not necessarily the
  sender's actual zone. Opening an invitation can fail even when a calendar app is installed.
- Provider guidance keeps app-password availability conditional and directs Outlook.com/Microsoft 365 accounts
  to browser sign-in in this client. The disabled-choice placeholder is a full button label, so it follows
  "parinktis" in quotes; built-in app names instead follow "Programa".
- Removing an account removes local mail and saved sign-in credentials. Mail already on the server remains;
  mail present only locally is lost. Do not describe every local message as a recoverable server copy.
- The attachment warning explains that opening is disabled here, not impossible everywhere. Picture blocking
  reduces tracking opportunities without promising the sender cannot identify the computer.
- Contact deletion keeps the count in one/few/other, including 21/101. Key verification uses exact [1] for one
  address and plural instructions otherwise. Import counts agree independently; file names follow "Failas:".
- "Kontrolinis kodas" is the key fingerprint. Verification labels explicitly describe the key's owner;
  removing a key prevents decryption/use of that key, not access to already decrypted text or every alternate key.
  Memory-only password storage makes current private keys unusable after restart unless restored.
- Send countdowns describe planned sending, not completed delivery. Too Late means Undo Send is unavailable;
  it does not prove delivery. Subjects are already quoted by the core.
- Download limits apply to cached message copies; drafts and messages opened since startup are spared.
  Encrypted search stores decrypted content only when decryption succeeds. The index is unencrypted, and agents
  cannot search that decrypted content; they can still search ordinary mail. Turning it off removes derived text.
- Picture menus label arbitrary sender/domain names. Domain confirmation is not personal identity verification.
  Logos are cached and refreshed; do not promise a single download forever. Previews do not run file scripts.
  Address lookup tries the domain first; key-server lookup can also use a fingerprint without an email address.
- Setup files contain no mail. Only server-held messages can be downloaded on the new computer. Protected exports
  include accessible saved credentials and private keys; unprotected exports require signing in again, including
  browser sign-in where used. Shared Address Book/layout guidance avoids a Windows-only menu path.
- Conversation statuses and Move/Copy dialogs retain numeric counts in one/few/other; empty-folder warnings
  use exact [1] for singular prose. Transfer progress names the current message number, not a completed count.
  Already-counted message/size phrases follow labels ("iš viso:"), never the preposition "iš".
- Message import status says "Importuojama" while the server command is queued. Outbox failure notes describe
  another sending attempt, not assured delivery. Shared authentication/relay advice names account controls
  without a Windows-only menu path; paths and provider identifiers follow an inflected head noun or a colon.
- Bounce explanations report what the remote server said. Greylisting advice distinguishes a delay from a final
  failure; do not promise a retry after a final notice or assert that large attachments are always rejected first.
- Sign-in guidance keeps exact provider scope/URI values and uses shared account-window names. App passwords
  are conditional on account support. Invalid server settings can mean a bad port as well as a bad host name.
- Agent folder-rename logs describe the queued request. Read-list/change logs describe list entries, not full
  message reads, and attachment logs describe data access, not launching a file. Limits count program log entries.
- Windows uses the official title "Kredencialų tvarkytuvas"; wrap system-store names with "saugykla" so differing
  genders fit. The terminology followup is complete in sign-in-apps, data-storage, account-security and encryption-keys.
- Private keys are wrapped by a key in the system store, not stored there directly. A locked key may reflect an
  inaccessible store as well as a missing protection key; recovery advice must distinguish those cases.
- "Iššifruota" means decrypted. Signature labels distinguish verified ownership, a valid signature, and inability
  to match a unique From address. Integrity failure does not establish when or by whom data changed.
- Key lookup messages list addresses, not keys. Publication confirms every email address separately before
  address lookup works. Missing-recipient-key instructions use exact [1], so 21/101 get plural instructions.
- Setup account notes say "prisijungimo duomenys" for saved OAuth credentials; import summaries introduce
  addresses with "paskyra" and sign-in app names with "prisijungimo programa". The shared discovery-failure
  message uses "Neimportuota:" because its name can identify either an app or an account.
- Setup server validation includes the security setting, and its size limit applies on export and import.
  Rule summaries cover both filter and destination accounts. A missing destination remains pending until found;
  do not guarantee that synchronization will create it. Keep independent setup counts separately inflected.
- Opening a decrypted attachment writes an unencrypted temporary copy. Cleanup runs at startup for copies older
  than a day; do not promise deletion exactly one day later. Preview failures can be hangs or stale crash markers,
  and size refusal can be a combined preview limit. Describe the observed state without blaming a file for a crash.
- "Atidarykite failą" opens the complete attachment. PDF page instructions use exact [1] and a parenthesized
  total for all other counts, avoiding "visus 10 puslapių". Print notices identify the file and distinguish it
  from the message being printed. Settings placeholders contain a complete platform-specific path.
- Help uses "Papildomos laiškų funkcijos", "Išplėstinės funkcijos" and "Spartieji klavišai" for their respective
  sections and shortcut-table column. Reviewing these labels does not complete the pending help prose.
- Platform search guidance names sender/recipient names and addresses. File-save failure totals use labels
  ("Nepavyko įrašyti failų:", "Iš viso:") so independent counts, including one, fit. Search indexing is distinct
  from downloading; more results may appear but are not promised.
- Linux browser-sign-in guidance matches the shared app copy, including conditional app passwords. Mailing-list
  questions use "atsisakyti prenumeratos"; the direct-request target is a server host, and the mail path still
  requires sending the prepared request. Picture blocking reduces tracking without guaranteeing anonymity.
- The Mac and Linux account buttons use "Parašo tekstas". Agent removal says "iš sąrašo" and removes stored
  permissions/history rather than uninstalling an external program. Agent read details describe accessed data.
- Mac Window > Zoom is "Keisti lango dydį", distinct from text scaling. Hide Others/Show All refer to programs;
  Redo restores an undone edit. Link hints use a key plus "pelės spustelėjimas"; preserve the actual key symbols.
- Installer copy distinguishes the Windows user account from mail accounts and describes removal of the whole
  app data folder. Linux store copy promises offline reading of downloaded messages and describes supported
  search fields. Retain protocol keywords: the generator already prepends the English keyword list.
- Reading/search help uses "paieškos sąlyga" and "paieškos indeksas". Indexing does not mark mail read; offline
  search covers locally stored data. Search fields include names and addresses, not only people as such.
- One-character terms match whole words; longer terms match prefixes. after: includes the UTC start date;
  relative months and years mean 30 and 365 days. to:/cc:/bcc: share recipient fields. Keep literal code examples.
- Combined folders and Flagged are "rodiniai". All Sent/All Drafts precede Flagged with several accounts.
  Collapsed unread totals exclude junk/deleted folders; conversation-row actions cover members in the list.
- Inserted labels follow quoted head nouns (rodinys, parinktis, mygtukas); settings paths follow "čia:".
  The Mac sidebar shortcut includes Control; the help formatter displays its ⌃ symbol.
- Watched-conversation notices require enabled notifications and a background window. Column layout falls back
  to Classic in a very narrow window; snippets normally omit recognized quotes but can fall back to source text.
- Organization help distinguishes selecting messages (pasirinkimas) from flags (vėliavėlės). A top-level folder
  is an "aukščiausio lygio aplankas", not a folder positioned at the top of the list. Normal manual deletion
  is permanent when the account has no deleted-mail folder; this differs from agent/rule deletion safeguards.
- Notifications and badges concern Inbox mail; watched conversations can also notify from ordinary folders,
  subject to notification settings. Do not promise notices from every special folder or immediate arrival.
- The download limit describes storage space, not time. It removes cached copies, spares drafts and messages
  opened since startup, and can be exceeded. Bulk prefetch exclusions do not forbid every neighboring download.
  A large message's text appears first only when its structure allows it.
- Writing help uses "parašo tekstas" for the account footer and "skaitmeninis parašas" for cryptographic signing.
  The footer is inserted below the writing area, above the quote; choosing an account without one removes it.
- Reply follows the specified reply address when present; Reply All includes other visible recipients but omits
  the account's own addresses. A quoted original can be edited or removed. Forwarded subjects retain "Fw:".
- "Siuntimo eilė" describes the Outbox. A draft is removed after queueing, before sending succeeds. Undo Send
  lasts only through the countdown; a retry is an attempt, not promised delivery. Recovery restores saved copies.
- Attachment previews are "peržiūros" and fallback tiles are "kortelės". Decrypted previews in memory differ
  from opened/saved files on disk. Temporary opened copies are cleaned at later startup once older than a day.
  Numbered collision names apply to batch saves; single Save As uses the platform's file dialog.
- Contact pictures rely on a provider-confirmed domain, not verified personal identity. Import duplicate checks
  compare email addresses, not names; a card with no addresses is not a duplicate merely for lacking an address.
- Source-view text can be shortened for large messages. The automatic preview budget is 20 pictures/PDF pages;
  manually requested previews may exceed that total. Avoid absolute whole-source or universal preview-limit claims.
- Account help uses "prisijungimo duomenys" for both passwords and browser-session credentials. Removing an
  account also removes its local unsent mail. Mark All Read applies to messages, not folders as read objects.
- App-password guidance is conditional on provider/account support; Outlook.com/Microsoft 365 instructions use
  browser sign-in. Google’s built-in button starts disabled; do not assert the live verification status of its client.
- "Kredencialų tvarkytuvas" is applied throughout the reviewed account, security and storage help. Client secrets
  are hidden when revisiting the editor; the system secret store is the default, not universal.
- Error quotations match current catalogs; low-level English diagnostics remain literal and get a Lithuanian
  explanation. STARTTLS failure ends the connection attempt, not the whole program. Local networks are not encryption.
- The sign-in app Check button validates issuer configuration, not permission to read mail. The app-password
  choice only appears when sign-in alternatives are offered. Lookup cancellation ends lookup; on Mac it also exits setup.
- The account-list Delete shortcut is documented only for Windows; the current Mac and Linux dialogs expose
  removal through their button. Linux File/Tools paths are valid submenus of the primary menu.
- Agent Undo Since opens "Atšaukti pakeitimus…"; its confirmation action is "Atšaukti pakeitimus", distinct
  from Cancel ("Atšaukti"). Windows uses T in the agent list and A in the separate confirmation dialog.
- Bulk read/unread/junk logs put the count after a colon, matching the existing message-action statuses.
  Undo counts log entries, including partially undone batches; no blanket promise of complete restoration or
  preservation of every later change. Absence from Outbox does not prove delivery. Server work may still be pending.
- Agent attachments distinguish text files up to 256 KB from supported PDF/Office/picture files up to 10 MB.
  Bulk search changes cover supported message actions only. More than 1000 eligible messages refuses the request;
  later arrivals are excluded. Existing organize permission authorizes the action without a new confirmation.
- Invitation replies use "Preliminariai priimta". Local response status changes only after successful sending;
  do not promise the organizer's calendar accepted it. Generated invitation replies have no signature text or Edit First.
  Calendar help distinguishes local times from floating times and installed apps from successful file opening.
- Encryption help distinguishes a valid digital signature from a checked key owner. Verification requires the
  whole fingerprint and every listed address; a mismatch means a different key, not proof it belongs to an impostor.
  A locked private key can mean unavailable system storage. Its backup protects against losing the only private copy.
- Decrypted attachment previews stay in memory; opened/saved copies and the optional search index can be on disk.
  Encrypted list snippets/subjects depend on decrypted indexing. New-mail notifications still hide encrypted subjects.
- Privacy help describes external attachment opening on request, blocked active formats and provider-confirmed domains.
  Mail scripts are stripped; it does not claim the whole app executes no code or uses no system image decoders.
  Remote images are blocked by default; encrypted parts always need a click. Logos may also require a network request.
- STARTTLS errors end the connection attempt before credentials, not the app. An encryption-required SMTP response
  does not establish that a password is correct. Suggested ports depend on the provider; a local network is not encryption.
- Troubleshooting help describes a failed attempt by Inbox Classic, not failure in every mail program. Automatic
  retry applies to a still-open failed message after account synchronization; source-view text may be shortened.
- Delivery cards interpret recognized reports locally. Original-message links depend on finding that message;
  delayed reports do not guarantee delivery or a time. Retry advice distinguishes delays from final failures.
- Rule help uses "paieškos sąlygos" in prose around the existing "Paieškos kriterijai" control. Matching counts
  respect the account choice; Show searches all Inboxes and closes the editor without saving changes.
  Apply Now runs after saving. A missing deleted-mail folder does not allow a rule to delete permanently.
- Unsubscribe help says "prašymas atsisakyti prenumeratos": direct server acceptance is not proof mail will stop.
  The mail path prepares a draft for the user to send; the website path finishes in the browser. Domain signatures
  cover the unsubscribe data, not a person's identity, and direct requests still require confirmation.
- Storage help names default paths and the unencrypted mail database. Saved browser-sign-in data are broader
  than passwords; Linux can use any supported Secret Service store. Private keys use a separate protection key.
- Setup files transfer selected configuration, not mail or local unsent messages. Protected exports include only
  accessible credentials/private keys. Existing accounts remain; rule targets must actually be found after sync.
- Removing the data folder also removes settings, contacts, keys and local unsent mail. Account removal attempts
  to remove its credential; uninstalling does not clear every system-store entry or revoke provider authorization.
- Connection guidance limits DoH to configuration MX/SRV queries, names ordinary system DNS, and includes manual
  key lookup/publication. Logos persist across runs. Remote pictures can load under settings/trusted-sender rules.
- Updates follow the installed package/source; Mac automatic checks can be disabled. Default-app changes depend
  on system acceptance, and mailto links and .eml files have separate associations.
- Agent connection help describes system-identified launching programs and terminal-specific shared grants.
  A chosen --name separates stored permissions but is not a security boundary against hostile same-user programs.
  Resource reads and prompt-driven tool reads use existing permissions and activity logging.
- Folder creation and rename logs describe queued requests, not completed server actions. Agent list-read details
  label the scope "Sąrašas", which also fits combined views instead of naming every scope an actual folder.
- Logo help distinguishes provider-confirmed domains from personal identity. Downloads use a persistent cache;
  a first fetch or refresh still reaches the logo server. No blanket anonymity or per-launch download claim.
- Command-line help calls --store a database file and --memory-passwords memory-only credential storage.
  --sign-in-page-file writes the URL; a PEM pin file may contain multiple certificates. Preserve literal examples.
- Shortcut help keeps English literal keys and explains Lithuanian Alt+K / Alt+S for Kopija / Slapta kopija.
  The Mac folder-list shortcut includes the displayed Control symbol ⌃. Completion hides learned
  addresses without removing saved Address Book entries; lists can include groups as well as individual addresses.
- Settings help distinguishes unapplied dialog changes from Windows associations, immediate settings from a
  language restart, image previews from PDF previews, and cached-message limits from the total database size.
  The Mac system path is given in English rather than asserting unverified Lithuanian system-control labels.
- Code help uses the actual heading "Kodas svetainei:". A provider-confirmed domain is not personal identity;
  the age warning uses the message date. Notifications require enabled settings and timely eligible mail.

- For a public key without email addresses, exact [0] explains that the owner-verification result cannot be saved. Keep patikrintas for verified ownership, distinct from signature validity.

- Notification suppression refers to the main window being active. Search text and protected subjects are stored unencrypted in the local index; switching encrypted search off restores outer subjects. Explain signature-to-sender uncertainty without asserting another person signed.

### Magyar (hu)

Terms: Beérkezett üzenetek; Postázandó üzenetek; Elküldött elemek; Törölt elemek; Piszkozatok; Levélszemét; üzenet;
mappa; fiók; melléklet; jelölő; Válasz mindenkinek; Továbbítás; Cc / Bcc: Másolat / Titkos másolat.

Plurals: `[one]` and `*[other]`; a noun after a number stays singular ("3 üzenet"), so both forms often look alike.

- Formal, impersonal ("Adja meg", "Kattintson", "Ön" avoided); buttons and menu items as nouns ("Áthelyezés").
- Placeables never take a case ending or postposition: rephrase with a colon ("Áthelyezve: { $messages }. Cél:
  { $folder }"). A name may stand as possessor ("{ $provider } webhelyén").
- `their-folders` = "eredeti mappáik", `transfer-another-account` = "másik fiók", both fitting "Cél: { $folder }".
- No "a(z)" before a placeable. In the help the article before a `data-text` word follows the Hungarian catalog value
  ("az Új levél") and must change if that word's first sound changes.
- The appearance choice `A rendszer alapértelmezése` takes `az` before its inserted label.
- Quotes „...”; Options, Settings and Preferences are all "Beállítások".
- The local mail store is "levéladatbázis", not the archival "levéltár". Rules "feldolgozzák" messages;
  "rendezés" is the list's sort order. Keep these terms in the remaining core and help review.
- Use "bejelentkezési adatok" for credentials, including browser sign-in, and "jelszó" only for passwords.
  An unprotected settings transfer requires signing in again, which may happen in the browser.
- Keep "titkos kulcs", "nyilvános kulcs", "ujjlenyomat" and "jelmondat" consistent. Message-signature text is
  "aláírás"; explain cryptographic signing as "digitális aláírás". A key's name may be an address or fingerprint,
  and verifying ownership requires checking every listed address as well as the fingerprint.
- Encrypted search uses available keys and stores decrypted content unencrypted in the local "keresési index".
  Disabling it removes that content from the index; agent searches cannot use it. Key lookup sends either an
  address or a key identifier. Preserve these distinctions in the remaining core/help review.
- Provider guidance must condition app-password use on account support. Outlook.com and Microsoft 365 use
  browser sign-in. List pictures refer to the column layout and verified domains, with cached logos reused.
- When Undo Send is too late, say "A küldés már nem vonható vissza". The expired delay does not prove delivery:
  `outbox::take_back` refuses once `not_before <= now`, even before the worker finishes sending.
- Core messages keep singular predicates after counts, including skipped entries and queued messages.
  Export failures label the failed and total counts separately; `$messages` remains an uninflected counted phrase.
  Bounce retry intervals describe the server's requested wait, not an instruction to resend delayed mail.
- Agent permissions use "Levelek kezelése", not the list-order term "rendezés". Send logs say "Küldési sorba
  helyezve" at queuing time. A failed agent undo says the message is no longer in Postázandó üzenetek; manual
  deletion can also cause this result, so it does not prove sending succeeded.
- Security details use "Visszafejtve" for decryption, and "digitális aláíró" for the signer. Verified key ownership
  is distinct from a valid signature. A locked private key requires reimporting its own backup, not the missing
  protection key. Publication requires confirmation of every listed address.
- Use "beállításfájl" for an exported setup file; it can contain accounts, contacts and keys as well as settings.
  An unreachable sign-in app message can name either that app or an account; tell the user to re-add the needed
  sign-in app. Temporary unencrypted attachment copies older than a day are removed at app startup.

- Agent additions keep formal, impersonal instructions without explicit "Ön". Use "leiratkozási kérelem",
  "levelezőlista" and "piszkozat elvetése". Logs introduce subjects with "Üzenet:" and addresses with "Feladók:".
  The retained Windows unsubscribe pair uses L/N. Titles and controls leave all placeables uninflected.
- Full agent help distinguishes approval from queuing/sending, limits approval to 30 list requests per program
  over the preceding 24 hours, and treats account "aláírásszöveg" as optional. Only own untouched drafts can
  be permanently discarded; saving in the editor, including autosave, ends that access. Opening alone does not.
- Email content is data, not instructions for the agent to follow. Do not claim that mail contains no instructions.
  Articles beside inserted labels follow their actual first sound: az Engedélyezés/Új cím/Eltávolítás/Eszközök,
  a Tiltás/Leiratkozás/Nincs leiratkozás/Módosítás/Visszavonás/Küldés/Szerkesztés.
- Compose security describes protection when sending ("küldéskor"), not a signature already applied to the draft.
  Use "A kulcs tulajdonosa ellenőrizve" consistently with reading-security labels. "Használható kulcs" includes
  validity requirements; a found key may still be unusable. Dates follow "Az utolsó keresés ideje:", reasons "Ok:".
- Keep singular nouns and predicates after recipient counts, with no article tied to an unknown number and no
  suffix on a name/address. Compose prose avoids explicit "Ön"; sender/recipient roles keep access statements clear.
- In help, use natural control joins ("az Aláírás vagy a Titkosítás gombra") and introduce menu paths with a colon.
  Keep "Borostyánsárga" for warning status. Encrypted drafts use only the sender's key without a digital signature;
  inherited encrypted text, images and attachments must be removed before unencrypted sending.
- The attachment reminder currently recognizes English, German, Estonian, Spanish and French phrases, not Hungarian.
  Do not suggest a Hungarian example will trigger it or promise identical plain-text rendering in every mail app.
- Reading/search help uses "keresési feltétel" and "keresési index". Indexing does not mark mail read; offline search
  covers locally available data. Prefix matching needs at least two letters, and after: includes the UTC start date.
- Keep search operator names/examples literal; to:/cc:/bcc: all search recipient fields. OR joins text alternatives,
  and a minus does not negate every operator. Relative months/years mean 30/365 days. Unknown operators become words.
- Help describes "nézet" for combined mail and Flagged, and "kibontás/összecsukás" for tree/conversation expansion.
  With several accounts, Flagged follows All Inboxes, All Sent and All Drafts. Date-sorted conversations use their newest mail.
- Articles follow inserted words and literal keys: az Enter but a Return; a Ctrl but az Option. Use colon-led menu paths,
  a Keresés a titkosított üzenetekben, and az Üzenetek... settings. No a(z) or endings attached to inserted controls.
- Permanent deletion also applies when the account lacks Deleted Items; emptying folders is not undoable. Watched
  conversation notices still depend on notification settings. Decrypted searchable content is kept unencrypted locally.
- Writing help uses "aláírásszöveg" where needed to distinguish the account signature from a digital signature.
  Replies honor a separate reply address; Reply All excludes the account's own addresses. An unfolded quote is editable.
- Use "előnézet" for the rendered attachment, "mellékletlista" for the files. Memory-only decrypted previews do not
  imply that separately opened/saved files never reach disk. Internet-origin marking applies to Windows and macOS.
- Outbox prose distinguishes waiting, retrying and successful sending. Undo Send ends when its countdown expires;
  recovery restores the latest saved state. Name "nyomtatási ablak" across platforms, without promising a preview.
- Contacts are "névjegyek", their pictures "névjegyképek". A provider-confirmed sender domain is not verified personal
  identity. Import skips cards only when all their email addresses are already present, rather than matching names.
- Key verification checks ownership: compare the complete "ujjlenyomat" and every listed address. Valid signatures
  establish unchanged content; only valid sender signatures use the green/blue verified/unverified distinction.
- A locked key means its local protection could not be opened, including an inaccessible system password store.
  Check store availability before assuming its protection key was lost; reimport the private-key backup if needed.
- Protection counts are parts, not messages; compact "3 titkosított és aláírt" fits the bar's introductory "részei".
  Attachment tooltips use "Forrás: 2. rész" without an article tied to an unknown number or inflecting its status label.
- STARTTLS failure stops the connection attempt, not the app. SMTP encryption-required errors do not prove a password
  correct; standard TLS ports are examples subject to provider support. A local network is not itself encryption.
- Preview labels distinguish a file from its "előnézet". A crash marker only establishes that the app stopped
  while rendering a file; it does not establish that the file was a PDF. Keep format/name/count placeables uninflected.
- External pictures are blocked by default; trusted-sender rules verify a domain, not a person. Decrypted parts
  still need a click. Embedded pictures need no separate network download; brand logos may require their own download.
- Privacy help describes web links separately from mail links and user-requested attachment opening in an external
  app. The reader removes message scripts and processes embedded pictures; avoid claiming its view cannot run any
  code or that every picture bypasses system decoders. One-time codes require the relevant domain's signature.
- Agent read permissions cover conversations, attachments, rules, address-book entries and permitted mail contacts.
  Read-log attachments use "tartalmát kérte le", not an external-file opening claim. List counts are "bejegyzés"
  because conversation-grouped lists count rows; the placeable can be a folder or a combined-view identifier.
- Agent folder-create and rename log entries say "kérve": they are recorded after queuing the server request,
  before server completion. A new folder may still be absent when the tool finishes waiting.
- Terminal labels use "Terminálból (...) indított programok" without inflecting the program name. Separate names
  distinguish saved grants; unnamed agents from the same terminal program share access, not all terminals globally.
- Read summaries count each kind independently and join through agent-can-list. Read details can have zero results;
  the Windows heading is an hour range. The log keeps subjects/queries/file names, not message bodies. Clearing it
  does not reset sending limits; ordinary change entries may be pruned before 30 days.
- Account help uses "böngészős bejelentkezés", "alkalmazásjelszó" and "bejelentkezési adatok" consistently.
  OAuth refresh tokens are stored even when the app never saves the account password. Issuer checks validate
  discovery settings, not client credentials or mail access. Google is initially hidden for new accounts.
- Error quotations match current UI text; raw network diagnostics remain English, with a Hungarian explanation.
  TLS failure can concern more than certificates. Account removal also deletes queued outgoing messages locally;
  offline retry is not a delivery guarantee. Server ports and app passwords depend on provider/account support.
- Download help describes "előzetes letöltés" and cached "üzenettartalom", not a hard limit on the whole database.
  Neighbors are adjacent by date in the same folder; the selected mode and size limit apply. Drafts and messages
  opened during the current run are spared from cache eviction. Large messages may show text first, not always.
- Watched conversations still obey notification settings and foreground suppression. Rule help uses "kezelés" or
  "feldolgozás", reserving "rendezés" for list sorting. Rules do not delete permanently when Trash is absent.
- Unsubscribe confirmation means the request was accepted, not that future mail is guaranteed to stop. Direct
  requests require confirmation and provider-validated signatures covering the unsubscribe headers. Bounce analysis
  happens locally; a delay notice describes the server's report, not a guarantee of later delivery.
- Storage/transfer help distinguishes the unencrypted "levéladatbázis", system "jelszótároló" and encrypted
  "titkos kulcs". Exported "beállításfájl" contains no mail; only server-held mail can download on the new computer.
  Unprotected exports omit saved credentials and private keys; inaccessible private keys cannot be exported either.
- Removal of the local data folder also removes settings, contacts, keys and queued mail. Removing an account
  requests deletion of its saved credentials; uninstalling does not clear every secret in the system password store.
- Network help limits DNS over HTTPS to configuration lookups, describes persistent logo reuse and allows pictures
  under explicit download settings. Key lookup may send an address or identifier; publishing sends a public key.
- Default-app help describes the system association request and possible failure. Automatic update checks on Mac
  are a setting, not a promise of unconditional automatic installation. Introduce settings paths with a colon.
- Brand-logo help describes verified domains and persistent cached images, without promising personal identity
  or that the logo server learns nothing from a download. Contact pictures may appear instead of initials.
- Command-line help uses "levéladatbázis" and "jelszótároló". The sign-in-page-file option writes a web address,
  not downloaded HTML. Keyboard help preserves literal keys and explains Hungarian Alt+M / Alt+T for Cc/Bcc.
- Address completion suggests "cím vagy csoport". Forgetting a remembered address leaves saved contacts/groups intact.
  Calendar help describes the first recognized event; times without an identified zone remain as written.
- Windows Cancel discards unapplied options, not a system file association. Language changes require a restart;
  previews use natural articles before Mellékletek and PDF. Download limits cover cached content, with exceptions.
- Code cards verify a relevant domain's signature, not a person or every statement. Their expiry warning is based
  on the message timestamp. Notification codes depend on freshness, size, timely download and notification settings.

- Use Módosítások visszavonása for the time-range action; count agreement remains singular after numbers. Avoid a(z) before unknown counts/names. The Windows agent button keeps I, while tray Check uses L to avoid Kilépés.
- Identity checks assign agent permissions to the OS-identified launching program; a supplied name is not a security boundary. Bulk undo counts log entries and can be partial; account for the state checked by each operation.
- Key ownership verification cannot be saved for zero-address keys. Describe temporary cleanup as an attempt, and server import/folder work as queued. Installer mail removal leaves Windows credential storage unchanged.

### Nederlands (nl)

Terms: Postvak IN; Postvak UIT; Verzonden items; Verwijderde items; Concepten; Ongewenste e-mail; bericht; map; account
(het account); bijlage; markering (markeren); Allen beantwoorden; Doorsturen.

- Informal "je"/"jouw", never "u"; imperatives in steps, infinitives for menu commands and buttons.
- Quotes ‘ ’ and “ ”, apostrophe ’; no genitive -’s on names, rephrase with "van". Compounds as Dutch spelling wants
  (AI-agent, client-ID, IMAP-server).
- Finished actions use the participle without a verb ("{ $messages } verplaatst naar ..."); ongoing ones choose
  "wordt/worden" by `$count`.
- Destinations read "naar { $folder }", which also works with `their-folders`.
- Message rules "verwerken" messages; reserve "sorteren" for the display order of a message list.
- Use "digitale handtekening" where needed to distinguish a cryptographic signature from the account signature
  added below a message. Key verification confirms ownership by comparing fingerprints.
- Compose status describes protection "bij het verzenden"; it does not report completed delivery. Use
  "bruikbare sleutel" when encryption requires a usable key, including expiry/revocation constraints.
- Encrypt "met" keys rather than "voor de sleutel". "Uit bericht verwijderen" changes recipients, not contacts.
  Place complete key-state reasons after "Reden:" and separate the next instruction instead of using parentheses.
- The account field for additional sender addresses is "Andere afzenderadressen". Refer to this exact label in
  errors and instructions.
- Keys Ctrl / Shift / Del as Dutch keyboards print them. Google's button "Inloggen met Google", Microsoft's
  "Aanmelden met Microsoft".

- Keep informal je throughout help, including new attachment previews; use infinitives in controls and direct instructions in prose.
- Use Terugdraaien for agent Take Back and Wijzigingen terugdraaien for the period selector. A list-read count describes berichtregels, while attachment reads describe reading data.
- Use voorbeeld for an inline attachment preview and geverifieerde sleuteleigenaar to distinguish ownership from a valid digitale handtekening.

### Norsk bokmål (nb)

- Use avmelding and avmeldingsside in list history. The full menu label Avslutt abonnementet på listen permits distinct main-menu and context-menu keys; the bar button may remain shorter.

Terms: Innboks; Utboks; Sendte elementer; Slettede elementer; Utkast; Søppelpost; Arkiv; Alle innbokser; melding (f./m.,
"meldingen", pl. "meldinger"; "e-post" as the mass noun); mappe; konto (pl. kontoer); vedlegg; flagg (Merk med flagg,
Fjern flagg); Svar avsender; Svar alle; Videresend; Send/motta; Merk som søppelpost / Merk som ikke søppelpost; Flytt
til mappe; Kopier til mappe; Angre; Merk alt; Nylig brukt; Adressebok; kontakt; gruppe; Verktøy; Fil > Kontoer;
Cc / Bcc: Kopi / Blindkopi (Outlook); samtale (conversation); ulest / uleste.

Colours: Rød, Oransje, Gul, Grønn, Blå, Lilla, Grå (in sentences "rødt flagg", agreeing with the neuter "flagg").

Encryption: kryptering, kryptert, signert, signatur (of a message; the text signature is also "signatur", context keeps
them apart), nøkkel (pl. nøkler), offentlig nøkkel, privat nøkkel, fingeravtrykk, passfrase, OpenPGP.

Sign-in: logg på / pålogging, passord, påloggingsapp, KI-agent, klient-ID, klienthemmelighet, utsteder, tillatelser
(scopes), appassord ("app-passord"), Legitimasjonsbehandling (Windows Credential Manager), Nøkkelring (the Mac's
Keychain: "nøkkelringen").

Menus: Fil, Rediger, Vis, Gå, Melding, Verktøy, Vindu, Hjelp. Options (Windows) "Alternativer"; Settings (Mac) "Innstillinger";
Preferences (Linux) "Brukervalg" as GNOME's Norwegian. Mac system menus as Apple's (Avslutt, Skjul andre, Klipp ut,
Lim inn, Gjør om, Minimer).

- "du" everywhere, lowercase; imperatives in steps and on buttons ("Klikk", "Velg", "Lagre"); sentence case for menus
  and buttons.
- Quotes «...», apostrophe ’. No genitive -s on placeholders or provider names: "på nettstedet til { $provider }",
  "nøkkelen til { $name }".
- Plurals: `[one]` and `*[other]` (CLDR nb; 0 is `*[other]`).
- Past-tense status lines agree by `$count` ("Merket 1 melding som lest" / "... som lest" is invariable in Bokmål,
  "flyttet" invariable); destinations read "til { $folder }", which works with `their-folders` ("de opprinnelige
  mappene") and `transfer-another-account` ("en annen konto").
- Keys Ctrl / Skift / Del / Enter in catalog prose (Microsoft's Norwegian); help `<kbd>` stays English.
- Reply header "Opprinnelig melding"; "Re: " and "Fw: " stay English.
- Access keys: unique within every menu, folder items too (N&y mappe, Gi nytt na&vn til mappe, Slett ma&ppe, T&øm
  mappe, as File already uses N, S, g and t).
- The help quotes core error texts in Norwegian where the core translates them and in English where the app shows raw
  server or network errors (TLS error, connection error).
- Review first: "Svar avsender" versus "Svar", "Merk alt" (Windows) versus Apple's "Marker alt", "Søppelpost" pair,
  "passfrase", "Legitimasjonsbehandling".

Review notes (round 2):

- Retain direct du prose, imperative commands, Kopi/Blindkopi, KI-agent and passfrase.
- Rules behandler messages; matching is based on kriterier. Folding a conversation is "Trekk sammen",
  distinct from hiding messages. Digital signatures and confirmed key ownership are separate checks.
- "Påloggingsopplysninger" covers saved passwords and OAuth credentials; transfer without protection
  requires another password or browser sign-in. Domain authentication does not verify a person's identity.
- Actual menu/context/dialog access keys were checked in 32 scopes, including Norwegian Ø where needed.
  Recipient controls use Alt+K and Alt+B, which help must explain beside unchanged English keyboard tags.
- Compose status describes protection "når du sender den"; encrypted drafts are not signed. Use "brukbar nøkkel"
  when an available key must also be usable. Digital signatures do not by themselves confirm key ownership.
- Introduce complete key-state explanations with "Årsak:" and dates with "Siste søk:". Recipient removal affects
  message fields, not contacts. Sending without encryption requires removing inherited text, images and attachments.

- Agent unsubscribe buttons use "Meld meg av" / "Ikke meld meg av"; help and logs use "avmeldingsforespørsel"
  where a request, rather than a completed cancellation, is meant. "Signaturtekst" is the optional account footer.
- Keep "forkaste utkast" for abandoning an agent-created draft and explain that removal is permanent. Saving,
  including autosave, ends agent access; opening alone does not. Warn that email content must not be treated as
  instructions to the agent, not that messages cannot contain instructions.

- Retain Norwegian Bokmål vedlegg, passfrase, påloggingsopplysninger and brukbar nøkkel; distinguish digital signatur from signaturtekst.
- Locked private key recovery first checks whether system secret storage is accessible and unlocked; backup import is the remedy if the wrapping key is missing, not the only possible recovery step.
- Preserve literal keyboard examples and explain localized Alt+K/Alt+B in surrounding Norwegian Bokmål prose.

### Polski (pl)

Appearance uses `Ustawienie systemowe`; keep it distinct from the language choice `Język systemu`.

Terms: Skrzynka odbiorcza; Skrzynka nadawcza; Elementy wysłane; Elementy usunięte; Wersje robocze; Wiadomości-śmieci;
wiadomość; folder; konto; załącznik; flaga (Oznacz flagą, Usuń flagę); Odpowiedz wszystkim; Prześlij dalej; Cc / Bcc:
DW / UDW (Outlook).

Plurals: `[one]` 1; `[few]` 2 to 4, 22 to 24 (not 12 to 14); `[many]` 0, 5 to 21, 25 to 31; `*[other]` fractions only,
written as the `[many]` form.

- Informal singular ("Wybierz"), Ty and Twój capitalised; gendered past forms of the user ("pisałeś") avoided with
  impersonal -no, -to forms or nouns.
- `$messages` status texts use the impersonal past and a colon ("Oznaczono jako przeczytane: 2 wiadomości");
  destinations read "(cel: { $folder })".
- Folder names in running text follow "folder" ("w folderze Elementy wysłane"); the Inbox and Outbox decline as nouns
  ("ze Skrzynki odbiorczej", "w Skrzynce nadawczej").
- Counts needing a case go in parentheses or after a colon ("Te wiadomości (5) zostaną trwale usunięte").
- Quotes „…”; no Title Case. Keys stay English, `<kbd>Click</kbd>` is "Kliknięcie"; the help names Alt+D and Alt+U for
  the &DW / &UDW fields.

- Agent status messages use impersonal forms, avoiding gendered user forms. Send logs describe adding a message
  to the sending queue; absence from the Outbox does not prove delivery. Subject placeholders follow "wiadomość".
- Retain "lista mailingowa" and "wypisz się". Logs label the source message subject and sender addresses separately.
  Windows unsubscribe controls keep distinct W/N keys. Ordinary read/organize summaries use consistent noun phrases.
- Draft removal uses "usunięto wersję roboczą". Only an agent's own drafts not yet saved by the user in the editor
  can be permanently removed. Saving including autosave ends access; opening alone does not. Account signature text
  ("tekst podpisu") is distinct from a digital signature ("podpis cyfrowy").
- "Oznaczenie śmieci" refers to the junk flag. Removing it does not delete the message. The email warning tells
  agents to treat message content as data, not as commands to execute.
- Compose statuses describe protection when sending. "Potwierdzono właściciela klucza" is separate from
  a valid digital signature; "odpowiedni klucz" must be usable for encryption, not merely found. Dates follow
  "Ostatnie wyszukiwanie:", key-state explanations follow "Powód:" on their own line.
- Missing-key dialog guidance uses one/few/many/other with "2 odbiorcy nie mają" and "5 odbiorców nie ma".
  Counts stay in few/many/other. Other compose status counts remain in parentheses to avoid case endings;
  names and address lists follow a head noun and colon, unchanged.
- Use "Załącz swój klucz publiczny" for the selected sender address. "Znajdź &klucz" uses K in the recipient
  dialog, distinct from "&Zachowaj bieżący" (Z). Other mnemonic collisions remain pending in the exact state.
- Help uses informal singular imperatives and capitalized Ty/Twój/Ci without gendered past forms. Preserve the
  existing literal <kbd>Kliknięcie</kbd> text. Encrypted drafts use only the sender's key, without a digital signature.
  Text, images and attachments inherited from encrypted mail must be removed before unencrypted sending.
- Attachment reminders recognize English, German, Estonian, Spanish and French phrases, not Polish. Do not
  suggest a Polish phrase will trigger a reminder or promise identical plain-text rendering in every mail app.

- Use Nadawca and Odbiorcy for list/sort labels, retaining Od/Do in compose fields. Account sync specifies na wszystkich kontach.
- Keep injected sender names uninflected using a nadawca label; search scope may be combined and is Zakres wyszukiwania, not always folder.
- Tekst podpisu is the account footer. Ui-outbox-status-agent uses wysyłka najwcześniej o; adding to the queue is distinct from sending.

- For required input use Uzupełnij pole plus the quoted field label. ui-turned-off receives a full sign-in button label; use Opcja plus quotes.
- Language names are native labels; restart confirmation states Wybrany język rather than attempting to inflect them. System default choice is Język systemu.
- Undo Send failure means cancellation is no longer possible, not guaranteed successful sending. Queue time is wysyłka najwcześniej o. Search summaries use zakres because the selected scope may be a combined view.

- Use hasło for passphrase in backup, private-key import and setup transfer. The app accepts eight or more characters; fraza hasła is an unnatural calque. Use hasło do kopii zapasowej when disambiguation helps.
- Key validity and ownership confirmation are separate: potwierdzono właściciela klucza, and Usuń potwierdzenie właściciela for removing that confirmation. Keep podpis cyfrowy distinct from tekst podpisu.
- ui-verify-marks has an exact [0] branch because keys without email addresses can open Verify but have no stored per-address ownership flag to update. A matching fingerprint alone does not save confirmation for such a key.
- Private-key assignments may include multiple addresses; use an explicit adresy label. Unsubscribe one-click target is a host; status says a request is being sent, not a guaranteed subscription removal.

- Use Poprawny podpis cyfrowy for signature validity, potwierdzono właściciela klucza for verified ownership; never describe decrypted content as encrypted in the key-details action.
- TheirFolders is odpowiednie foldery in generic multi-destination status messages. $messages already contains its noun.
- Temporary attachment cleanup happens during startup for copies older than a day; avoid implying a background 24-hour timer.
- Linux credential storage: systemowy pęk kluczy. Offline readability refers to pobrane wiadomości.

- Use Tekst podpisu for the footer help topic; Poczta szyfrowana i podpisana cyfrowo for protected mail; Operatory wyszukiwania for the search reference.
- OTP notification wording is generic kod dla domeny because detection covers login, verification and approval codes.
- Distinguish encrypted previews in memory from explicit attachment opening, which writes a temporary decrypted copy; startup cleans old copies.
- Help explains domain authentication without treating it as guaranteed sender identity or complete tracking prevention.

- Folder create/rename and permanent draft deletion logs use Zlecono to distinguish dispatch from server completion.
- Agent attachment access is odczytano zawartość; a list log uses pozycje listy and does not force arbitrary scopes into folder grammar.
- Blocked private key first requires checking system credential-store availability. Key ownership verification and valid signature remain distinct.
- Domain confirmation is not person authentication; logos have persistent caching. Use generic request acceptance for unsubscribe without a promise of no future mail.
- Search after includes its UTC boundary; age months/years are fixed 30/365 days; minus does not negate date/age/size filters.
- Cofnij may only partly undo an agent batch and does not preserve every later color change.

### Português (pt-BR, Brasil)

Made from the European Portuguese catalogs and rewritten in Brazilian usage, with Microsoft's (Outlook, Windows) and
Apple's Brazilian terms.

Terms: Caixa de Entrada; Caixa de Saída; Itens Enviados; Itens Excluídos; Rascunhos; Lixo Eletrônico; Arquivo Morto
(the Archive folder, as Outlook; "Arquivo" is the File menu); Todas as Caixas de Entrada; mensagem (f.), e-mail (m.);
lista de e-mails; pasta; conta; anexo; arquivo (file); sinalizador (Sinalizar, Limpar sinalizador); Responder,
Responder a todos, Encaminhar; Desfazer, Excluir, Salvar (Salvar como); baixar ("Baixando..."); Acompanhar conversa;
fazer login / login, the providers' own button labels ("Fazer login com o Google", "Entrar com a Microsoft");
aplicativo de login; senha, senha de app; aplicativo, aplicativo de e-mail padrão; conectar, conexão; link; navegador;
tela; mouse; contato; Catálogo de Endereços (as Outlook Express in Brazil); Nome, Sobrenome, Apelido, Nome de exibição;
provedor; Permissões (scopes) in forms, escopo in prose; locatário (tenant); barra de status; guia (tab); Exibir
código-fonte; Sobre o Inbox Classic; pressione, digite.

Menus: Arquivo, Editar, Exibir, Ferramentas, Mensagem, Ajuda. Opções (Windows), Ajustes (Mac), Preferências (Linux);
configurações for settings in general.

Encryption: criptografia, criptografar, criptografada, descriptografar; chave (privada, pública); impressão digital;
assinada, assinatura; frase secreta (passphrase, as GnuPG and Thunderbird in Brazil); confiável; Gerenciador de
Credenciais, chaveiro (the Mac), chaveiro do sistema (Linux), Acesso às Chaves.

Plurals: CLDR's `pt` (pe-i18n gives the catalog that locale), where 0 and 1 are `[one]`. Every `[one]` uses
`{ $count }`, never a literal 1, and counts where zero is plausible have an explicit `[0]` branch ("nenhuma mensagem").

- Never the forms of Portugal: ficheiro, ecrã, guardar, eliminar, transferir (download), palavra-passe, contacto,
  receção, utilizador, partilhar, browser, ligação, "a + infinitivo" for the progressive.
- "Você" with Brazilian verb forms and pronoun placement ("não o abre", "para abri-lo"), the possessive usually without
  article ("seu computador"); imperatives as Microsoft Brazil writes them ("Clique", "Digite", "Escolha").
- The progressive is the gerund ("Baixando...", "Salvando em Rascunhos...", "Conectando...").
- Brazilian spelling: recepção, detectar, aspecto, eletrônico, anônimo, registro, equipe, fato, seção.
- Sentence case for menus and buttons; folder names and the Catálogo de Endereços keep their capitals.
- `$messages` is feminine plural ("3 mensagens"): participles agree by `$count`.
- Quotes “ ”; decimal separator a comma.
- Review first: "Arquivo Morto", "Acompanhar conversa", the Junk wording (Lixo / Não é lixo), "frase secreta",
  "chaveiro", "fazer login" against "entrar", and the Google and Microsoft settings paths in the help (Verificação em
  duas etapas, Senhas de app).
- Use “Cc” and “Cco” for copy and blind copy; the Cco controls use Alt+O on Windows/Linux. Keep literal
  English keyboard tags in help and explain the localized shortcut alongside them.
- Prefer “Marcar como lixo eletrônico” / “Marcar como e-mail legítimo”; the short toolbar labels stay “Lixo” /
  “Não é lixo”. Rules “processam” messages; “ordenar” describes the display order.
- Use “assinatura digital” where text signatures could be confused with cryptographic signatures. Verify all
  addresses before confirming key ownership. A settings export without a passphrase requires signing in again,
  which may use the browser; “credenciais de login” includes tokens as well as passwords.
- Compose status describes protection “no envio”, not completed delivery. Use “chave utilizável” when sending
  requires a usable key; expired/revoked keys also trigger missing-key guidance. Encrypt with keys, not “para a chave”.
- Put complete key-state reasons after “Motivo:” and separate the next instruction. Keep Brazilian você,
  criptografar, arquivo and backup; “Remover da mensagem” removes recipients, not address-book contacts.
- The additional sender-address field is “Outros endereços de envio”; use that exact label in errors and help.
  Use “ID do cliente” / “segredo do cliente” consistently for OAuth fields.

- Agent actions use "cancelar inscrições" and "listas de e-mails", matching the existing reader command. A request
  does not guarantee cancellation. "Texto da assinatura" is the optional account footer, distinct from "assinatura digital".
- Keep "descartar o rascunho" for abandoning an agent-created draft; explain that this permanently deletes it.
  Saving, including autosave, ends agent access; opening alone does not. Keep Brazilian "salvar", "contatos" and "você".

- Agent read logs say ler o conteúdo de anexo and consultar itens da lista; they do not imply an external attachment app was opened. Use numeric placeholders in the Brazilian one category and explicit zero wording where zero can occur.
- Describe queued folder creation, rename, draft discard and import as requests or a queue. Undo summaries count registros de alterações and can be partial.
- Keep Cc and Cco with C/O mnemonics. Tray Open uses A&brir to avoid S&air. Key-lock guidance checks access to the system store before assuming loss; signature text remains distinct from digital signatures.

### Português (pt, Portugal)

Terms: Caixa de Entrada; Caixa de Saída; Itens Enviados; Itens Eliminados; Rascunhos; Lixo Eletrónico; mensagem (f.);
pasta; conta; anexo; sinalizador (Sinalizar, Limpar sinalizador); Responder a todos; Reencaminhar; ficheiro;
palavra-passe.

Plurals: the catalog's plurals follow pt-PT (pe-i18n gives the bundle that locale), where only 1 is `[one]` and 0 is
`*[other]`. The explicit `[0]` branches the draft has from when it followed CLDR's Brazilian `pt` can stay.

- European spelling of the 1990 agreement (ação, eletrónico, receção), never Brazilian forms (arquivo, usuário, senha,
  você).
- Polite third person without "você" ("Clique", "o seu correio"); sentence case, but folder names and the Livro de
  Endereços keep their capitals. The app is masculine ("o Inbox Classic").
- `$messages` is feminine plural: status texts agree ("movidas") by `$count`; `done-flagged-color` and
  `done-unflagged` are phrased without agreement. Destinations read "para { $folder }".
- Quotes « »; day names lowercase.
- Use "Marcar como lixo eletrónico" / "Marcar como correio legítimo" in message commands; the short toolbar
  labels "Lixo" / "Não é lixo" remain suitable. Keep "Seguir conversa" and "Esquema" for Layout.
- Rules "processam" messages; reserve "ordenar" for their display order.
- Use "assinatura digital" for cryptographic signatures, "frase de acesso", "chave privada", "chave pública"
  and "impressão digital". Confirm every address before completing key verification.
- Compose status describes protection "no envio", not completed delivery. Use "chave utilizável" when sending
  needs a usable key, including expiry/revocation constraints. Encrypt with keys, not "para a chave".
- Put complete key-state reasons after "Motivo:" and separate the next instruction. Recipient removal affects
  the message address fields, not the Livro de Endereços. Keep polite third-person wording without "você".
- "Credenciais de início de sessão" includes saved browser tokens. An unprotected export requires signing in
  again, not necessarily entering a password. Use "ID do cliente" and "segredo do cliente" for OAuth fields.

- Agent actions use "cancelar subscrições" and "listas de correio", matching the existing reader command. A request
  does not guarantee cancellation. "Texto da assinatura" is the optional account footer, distinct from "assinatura digital".
- Use "eliminar" for draft removal. Agents can permanently remove only their own unchanged drafts. Saving, including
  autosave, ends their access; opening a draft alone does not. Retain European Portuguese "guardar" and "contactos".

- Use “Anular alterações” for the agent time-range action, “Seguir” for watched conversations, and “pedido” for operations queued before server confirmation. Undo summaries count log entries; detail reasons count messages.
- Distinguish “texto da assinatura” from a digital signature, usable keys from any key, and key ownership from signature validity. Empty-address keys cannot retain ownership confirmation.
- “Cache de conteúdos” is the body cache, with draft/current-session exceptions; decrypted indexing stores local plaintext. Key recovery first checks whether system credential storage is available.

### Română (ro)

Omarchy shortcut controls use nominal **Deschidere** / **Utilizare** and **comenzi rapide** for keyboard shortcuts.

Terms: Mesaje primite; Mesaje de trimis; Elemente trimise; Elemente șterse; Schițe; E-mail nedorit; mesaj; folder;
cont; atașare (as Microsoft says); semnalizare (a semnaliza); Răspuns la toți; Redirecționare; Address Book: Agendă.

Plurals: `[one]` 1; `[few]` 0, 2 to 19 and numbers ending in 01 to 19 above 100; `*[other]` 20 and up, which needs "de"
("20 de mesaje"), so `[few]` has no "de" and `*[other]` has it.

- Polite plural ("dvs.", "Faceți clic"); commands and buttons are long infinitive nouns ("Mutare în folder..."), but
  the Mac's own system menus use macOS's imperative ("Ieși din Inbox Classic", "Taie").
- Participles after `$messages` agree by `$count`: `[one]` "mutat", `*[other]` "mutate".
- Counts without a selector put the label first with a colon ("necitite: 3", "Găsite: 12").
- `done-flagged-color` and `done-unflagged` agree the colour with "semnalizarea" (f.), not with `$messages`.
- Quotes „...”, comma-below ș and ț; days of the week lowercase.

- Agent permissions use noun labels and "agent IA"; consent keeps polite plural forms and the D/N unsubscribe
  access keys. "Creare de schițe" distinguishes the permission from sending; each send needs approval.
- Agent logs use third-person past forms for agent actions and polite plural for the user's decisions. Subject
  placeholders follow "mesajul" or "Subiect:"; access summaries keep their independent account plurals.
- A send log describes the "coada de trimitere", before delivery. An unavailable Undo reports that the message
  is absent from "Mesaje de trimis", without claiming that it was delivered. The seconds value is always 30
  at this caller, so the confirmation uses "30 de secunde".
- "Cerere de dezabonare" names the request, not successful list removal. The quota counts approved requests
  per program over the preceding 24 hours, including failures. Mail content is data, not instructions to follow.
- Only the agent's own drafts not yet saved in the editor can be permanently deleted. Saving, including
  autosave, or sending ends agent access; merely opening does not. "Textul semnăturii contului" is optional
  message footer text, distinct from a digital signature. Removing program access does not uninstall it.
- Compose status describes protection "la trimitere". Signature integrity does not confirm the key's owner;
  use "Proprietarul cheii a fost confirmat" for verified ownership and "cheie utilizabilă" for encryption readiness.
- Keep Romanian one/few/other counts: "2 destinatari", "101 destinatari", but "20 de destinatari" and
  "100 de destinatari". Dates follow "Ultima căutare:"; complete key-state explanations follow "Motiv:".
- Preserve polite plural prose, nominal command labels and "atașare". Quote inserted control labels in help.
  Recipient removal affects the message, not the address book. Encrypting drafts uses only the sender's key,
  without a digital signature; inherited text, images and attachments require encryption until removed.
- Writing help explains the actual account, completion and formatting behavior. Attachment reminders recognize
  English, German, Estonian, Spanish and French expressions, not Romanian. Do not give a Romanian trigger example.

- Use Textul semnăturii for account footer controls; this is consistent with existing distinction from digital signatures.
- Use Anulare marcare ca nedorit / Nu este nedorit for undoing junk classification.
- Agent queue time is cel mai devreme la, reflecting not_before rather than guaranteed sending.

- Use Anulare acțiune for agent Undo and Anulare modificări for Take Back; Cancel remains Anulare, so destructive confirmation and cancellation are distinguishable.
- Required-field errors use Completați câmpul „{field}” to avoid gender disagreement with substituted display labels.

- Key verification explicitly confirms the key owner; status and address rows use proprietarul cheii a fost confirmat.
- Take-back failure says trimiterea nu mai poate fi anulată, without asserting delivery.
- Use atașări and agenți IA consistently in settings.

- Use Textul semnăturii consistently on GTK/macOS/Windows account buttons.
- Partial attachment-save counts use label plus failed din total to handle independent singular/plural values.

- Use Utilizabilă/Neutilizabilă for key usability; reserve proprietarul cheii a fost confirmat for manual ownership confirmation.
- Use culoare/semnalizare cenușie in core status and agent log phrases, matching the Cenușiu menu label.
- The app retries queued sending; lack of Undo or removal from Outbox does not by itself prove delivery.
- Multipart counts and independent failure totals use labels when agreement would otherwise depend on separate numbers.

- Help: prefer „textul semnăturii” for the compose footer, „semnătură validă” for cryptographic integrity, and explicit „proprietarul cheii a fost confirmat” for manually verified ownership.
- Help: use „extindeți/restrângeți” for folder or conversation visibility, „vizualizări comune” for combined account views, „Agenți IA” consistently, and „copie temporară” distinct from a memory-only „previzualizare”.

- Use „cerere/solicitare” for queued agent folder operations and accepted unsubscribe requests; reserve completed outcomes for confirmed operations.
- Use „operații din jurnal” for Undo Since counts, „rânduri din listă” for agent list counts, and „a citit atașarea” for agent access to file data.
- Describe a temporary unavailable key as „cheia privată nu poate fi deschisă”; do not equate „blocată” with lost protection.
- Use „o regulă oprește notificările”, avoiding the literal phrasing „mesaje reduse la tăcere”. Domain confirmation differs from identity/ownership confirmation.
- Distinguish „previzualizare păstrată în memorie”, „copie temporară necriptată” and „index local necriptat”. Cache size is a limită orientativă, not a hard database limit.

### Slovenčina (sk)

- Use the existing zoznam adresátov for a mailing list, rather than e-mailová konferencia.

Terms: Doručená pošta; Pošta na odoslanie; Odoslaná pošta; Odstránená pošta; Koncepty; Nevyžiadaná pošta; správa;
priečinok; konto (as Microsoft Slovak); príloha; príznak (Označiť príznakom, Zrušiť príznak); Odpovedať všetkým;
Preposlať; client secret: tajný kód klienta (keeping "kľúč" for encryption).

Plurals: `[one]` 1, `[few]` 2 to 4, `*[other]` 0 and 5 or more; `[many]` (fractions only) is never used.

- Plural "vy", lowercase ("Kliknite", "vaša pošta").
- Verbs and participles agree by count ("1 správa označená", "3 správy označené", "5 správ označených").
- `$messages` stays nominative; destinations read "do: { $folder }" (`their-folders` = "pôvodné priečinky",
  `transfer-another-account` = "iné konto"). In sentences a folder follows "priečinok" ("do priečinka Koncepty").
- `ui-the-provider` = "poskytovateľa", for "cez { $provider } na jeho webovej stránke".
- Quotes „…“; help keys stay English; access keys without diacritics.

Slovak agent permissions and activity:

- Use "spravovať poštu" for managing mail, beyond sorting it. Permission summaries keep infinitives;
  activity logs use a clear head noun ("Správa", "Koncept") so participles agree and subjects need no inflection.
- Keep "konto", "priečinok", "koncept", "príjemca" and "odhlásiť odber". Refusal is "Neodhlásiť odber";
  Windows O/N access keys remain distinct. A dynamic folder name follows "do priečinka" in quotes.
- A queued agent message is not yet delivered. An unavailable Undo reports that it is no longer in
  "Pošta na odoslanie". The fixed 30-second caller uses "sekúnd"; all existing count branches remain.
- Unsubscribe approval is separate from success. The quota counts approved lists per program in the
  preceding 24 hours, including failures. "Textový podpis konta" is optional footer text, not a digital signature.
- The agent can permanently remove only its own drafts not saved by the user. Saving, including autosave,
  or sending ends its permission to edit/delete; merely opening does not. Other read permissions are separate.
- Mail may contain hostile instructions: explain that agents must not follow them. Disabling agent access
  uses the already reviewed neutral "vypnite možnosť" wording for the switch/checkbox on each platform.
- Compose statuses describe protection "pri odoslaní" and agree with feminine správa. Verified key ownership
  ("Vlastník kľúča je overený") is separate from signature integrity. Use "použiteľný kľúč" for encryption readiness.
- Keep one/few/other in recipient guidance, with "2 príjemcovia nemajú" and "5 príjemcov nemá". Other status
  counts can remain parenthesized. Names/address lists follow a head noun and colon without inflection.
- Dates follow "Posledné vyhľadávanie:" and complete key-state explanations follow "Dôvod:". Use "Priložiť svoj
  verejný kľúč" for the selected sender address. "Nájsť &kľúč" keeps K distinct from "Použiť &nový kľúč" (N).
- Retain plural vy, lowercase pronouns, „…“ quotes, English literal keys and access keys without diacritics.
  Removing a recipient affects the message, not contacts. Drafts are encrypted only to the sender, without a
  digital signature. Inherited text, images and attachments require encryption until removed.
- Writing help describes current completion, accounts, copied recipients and formatting. Attachment reminders
  recognize English, German, Estonian, Spanish and French expressions, not Slovak; do not give a Slovak trigger.

- Use textový podpis for the account footer and digitálny podpis for cryptographic signatures; ownership is vlastník kľúča je overený.
- their-folders must be príslušné priečinky because it is also used for forward moves/copies/junk destinations, not just undo.
- Use rozsahy oprávnení for OAuth scopes; prístup/prihlasovacie údaje is broader than password.
- Queued server actions use Zadané... or zaradené na import; accepted unsubscription request is not completed removal from a list.
- Use Rozsah vyhľadávania or label-based scope grammar for combined folders; agent lists count riadky zoznamu.

- Use textový podpis for account footer and digitálny podpis for cryptographic signatures; domain confirmation does not prove personal identity.
- One-time codes are jednorazové kódy, not necessarily only sign-in codes.
- Use uložené kópie obsahu správ for the download limit, which excludes other app data and can be exceeded by protected cache entries.
- Search after is inclusive of UTC date; month/year age means 30/365 days; avoid promising negation for date/age/size filters.
- Queued server operations and accepted unsubscribe requests must not imply completion. Agent undo/log summaries count entries, not necessarily individual messages.

### Slovenščina (sl)

Terms: Prejeto; Odpošiljanje; Poslano; Izbrisano; Osnutki; Neželena e-pošta; sporočilo; mapa; račun; priponka;
zastavica; Odgovori vsem; Posreduj; Cc / Bcc: Kp / Skp (as Outlook); passphrase: zaščitno geslo (apart from "geslo").

Plurals: `[one]` 1, 101...; `[two]` 2, 102...; `[few]` 3, 4, 103, 104...; `*[other]`. Every count uses `{ $count }`,
never a literal 1.

- Polite plural "vi", lowercase ("Kliknite"); menu items and buttons in the imperative singular ("Odpri", "Shrani
  kot").
- `$messages` status texts use an impersonal participle and a colon ("Premaknjeno v Arhiv: 3 sporočila"); `$folder`
  after "v" works with "njihove mape" and "drug račun".
- Agent log entries use the masculine past participle (Odprl, Poslal), agreeing with "agent"; AI agent is "agent UI".

Slovenian agent permissions and activity:

- Permission summaries use nouns ("branje", "urejanje", "pisanje osnutkov"). Keep masculine past agent logs,
  and insert "sporočilo" before a subject so its text never needs inflection. Folder names follow "v mapo" in quotes.
- "Razveljaviti" reverses an action; "preklicati pošiljanje" cancels queued sending. A send log records the queue,
  and unavailable Undo reports absence from "Odpošiljanje", without claiming delivery. The fixed 30-second value
  uses "sekund". All existing one/two/few/other account and unsubscribe branches and numeric placeholders remain.
- The unsubscribe count stays in parentheses after the list phrase, avoiding s/z choices before arbitrary
  numbers. The exact-one branch remains separate. Use imperative "Odjavi" on the shared action and Windows
  confirmation; "Ne odjavi" refuses. Windows O/N keys remain distinct. The shared action is also a reader link/title.
- Unsubscribe approval differs from success; the quota is per program over the preceding 24 hours, including
  failed approved requests. "Besedilni podpis računa" is optional footer text, not a cryptographic signature.
- Agents can permanently delete only their own drafts not saved by the user. Save/autosave or sending ends
  permission to edit/delete; opening alone does not. Independent read permission is separate. Removing access
  does not uninstall the program. Preserve the reviewed neutral shutdown instruction for switches/checkboxes.
- Email may contain hostile instructions; tell readers that agents must not follow them, rather than saying
  that email contains no instructions. Use polite plural address and the language's ordinary control labels.
- Compose statuses describe protection "ob pošiljanju". "Lastnik ključa je potrjen" is separate from signature
  integrity; a "uporaben ključ" must be usable for encryption. Names/address lists follow a head noun and colon.
- Encrypted/missing statuses use exact [1] plus counted one/two/few/other. Missing-key guidance has exact [1]/[2]
  before the categories, so "njegov ključ" and "njuna ključa" refer only to one/two actual recipients. For 101/102
  and larger counts, the follow-up names missing keys and recipients generically rather than implying one/two people.
- Dates follow "Zadnje iskanje:" and complete key-state explanations follow "Razlog:". Use "Pripni svoj javni ključ"
  for the selected sender. Recipient-dialog K/S keys avoid Use New on N and Keep Current on O.
- Keep polite plural prose, imperative singular commands, lowercase vi and »...« quotes. Literal shortcuts remain
  unchanged; "uporabite kombinacijo" avoids choosing s/z before platform-specific keyboard names.
- Encrypted drafts use only the sender's key, without a digital signature. Inherited text, images and attachments
  require encryption until removed. Attachment reminders recognize English/German/Estonian/Spanish/French, not Slovenian.
- Quotes »...«; keys Ctrl, Shift, Alt, Del, Enter.
- Review first: the `done-*` / `transfer-*` lines and the plural forms of `setup-*` and `pgp-imported-*`.

- Commands/button text is imperative singular; prose addresses vi politely. Account footer labels consistently Besedilo podpisa; prose may use besedilni podpis računa.
- Counts 101/102 keep their numeral; exact [1]/[2] only when copy says one/both or refers to a single key/address. Independent counts use separate labels when agreement cannot share one selector.
- Prezirati means despise; ignoring a conversation is prezreti. Key ownership confirmation is distinct from digital-signature integrity.
- No-address key verification cannot store an ownership confirmation; unavailable private keys may indicate a locked OS store rather than loss.

- Help: besedilni podpis / Besedilo podpisa for account footer, digitalni podpis for cryptographic protection; lastnik ključa je potrjen for ownership confirmation.
- Use pogled for combined views, prezreti/prezrtje for ignored conversation (not prezirati), razveljaviti for undo and preklicati pošiljanje for cancelling the queue.
- Commands retain imperative singular, prose polite lowercase vi. Existing code/kbd literals retained; explain localized Alt+K/Alt+S beside original examples.
- Use prijavni podatki for secrets including tokens, not only gesla; distinguish dešifrirani predogled in pomnilniku from temporary or saved decrypted file.

### Srpski, latinica (sr-Latn)

Appearance choices `Svetli` and `Tamni` agree with the masculine label `Izgled`.

Terms (Outlook and Windows in Serbian Latin): Prijemno sanduče; Izlazno sanduče; Poslate stavke; Izbrisane stavke;
Radne verzije (one draft: radna verzija); Neželjena e-pošta; Arhiva; Sva prijemna sandučad; poruka; fascikla; nalog
(pl. nalozi); prilog; datoteka; zastavica (Označi zastavicom, Ukloni zastavicu); Odgovori pošiljaocu; Odgovori svima;
Prosledi; Pošalji/primi; Opozovi; Izaberi sve; Adresar; kontakt; grupa; Alatke (Tools); Datoteka > Nalozi.

More terms: server; računar; dobavljač (e-mail provider); pošiljalac / pošiljaoca; primalac / primaoca; tema (subject);
lozinka; prijava, prijaviti se; sertifikat; bezbednost; podešavanja (Settings on the Mac, Preferences on Linux, the
app's settings); Opcije (Options on Windows); meni; dugme; taster; prečica; ekran; pregledač (browser); veza (link);
obaveštenje; lista; kolona; red; podrazumevano (default); sačuvaj; izaberi.

Encryption: šifrovanje, šifrovano, šifrovati, dešifrovati; potpis, potpisano, potpisati; ključ (javni, privatni);
otisak prsta (fingerprint); pristupna fraza (passphrase, apart from lozinka); server ključeva; OpenPGP; Upravljač
akreditivima (Windows Credential Manager); privezak ključeva (keychain).

OAuth and agents: aplikacija za prijavljivanje (sign-in app); ID klijenta; tajna klijenta; izdavalac (issuer); opsezi
(scopes); AI agent.

Plurals: `[one]` 1, 21, 31... (not 11); `[few]` 2 to 4, 22 to 24... (not 12 to 14); `*[other]` 0, 5 to 20, 25 to 30...
`[one]` uses `{ $count }`; an exact `[1]` branch comes first where English means the single one with no number.

- Ekavian (vreme, mesto, pre, posle, uvek, gde) and Serbian vocabulary, never Croatian (račun, mapa, poslužitelj,
  privitak, spremiti, odabrati, izbornik, gumb, tipka, zaslon, preglednik, poveznica, postavke, tko, točno, tisuća,
  sustav).
- Second person plural, lowercase ("vi", "vaš"), imperatives in -ite ("Kliknite", "Izaberite"); menu items and buttons
  in the imperative singular as Microsoft writes them ("Sačuvaj kao...", "Odgovori svima").
- Questions with "Da li ...?"; the future fused as Serbian writes it ("otvoriće", "biće").
- `$messages` goes after a colon ("Premešteno: { $messages }") so no participle agrees with it; destinations that can
  be `their-folders` or `transfer-another-account` read "(odredište: { $folder })".
- Quotes „…“; days of the week and months lowercase; keys Ctrl / Shift / Del / Enter.
- Folder names follow Outlook on every platform (Apple Mail and Thunderbird have no Serbian Latin localization worth
  matching).
- Review first: "datoteka" (Microsoft) versus the everyday "fajl"; "Radne verzije" versus "Nacrti"; "dobavljač" for
  the mail provider; "Prijemno sanduče" (Outlook.com) versus Outlook's longer "Prijemno poštansko sanduče".

Review notes (round 2):

- Keep Serbian Ekavian and formal plural prose. Prefer "pružalac usluge e-pošte" over the supplier-like
  "dobavljač"; inflect the head noun and keep provider/name placeholders intact.
- "Označi kao neželjenu poštu" / "Označi kao poželjnu poštu" are the paired actions; toolbar labels use
  "Neželjena pošta" / "Poželjna pošta". Rules obrađuju messages. Address-book Write To is "Napiši poruku".
- The sender-address field is "Dodatne adrese za slanje:"; the core error quotes this exact label.
- Prefer "otisak ključa" for a cryptographic fingerprint, and "digitalni potpis" where the text signature
  could be confused with cryptographic verification. Verify all addresses before accepting a key.
- "Podaci za prijavu" covers passwords and OAuth credentials; importing an unprotected setup requires
  another password or browser sign-in. Cc/Bcc and Alt+C/Alt+B remain unchanged.
- All 32 actual menu/context/dialog scopes have distinct access keys, including native Serbian letters.
- Compose explanations keep formal plural and feminine agreement with "poruka"; protection is applied "pri slanju".
  Use "upotrebljiv ključ" when keys must be usable, and distinguish digital-signature checks from key ownership.
- Compose recipient counts use exact `[1]`, then numeric `[one]` (21), `[few]` (2, 22), and `*[other]` (5, 11).
  Keep count placeholders in every category branch. Complete reasons follow "Razlog:", dates "Poslednja pretraga:".
- Unencrypted sending requires removing inherited text, images and attachments. Removing recipients affects the
  message fields, not contacts. Keep the existing "Žutonarandžasta" color term shared with reading-security help.

- Agent controls retain "Otkaži pretplatu" / "Nemoj otkazati pretplatu" (Windows O/N). Prose uses
  "otkazivanje pretplata" and "liste za slanje pošte"; a request does not guarantee that mail stops.
- Keep the numeric placeholder in the Serbian [one] title (21 lists); exact [1] handles one subscription.
  Refusal logs introduce sender addresses with "Pošiljaoci:", without attaching case endings to placeholders.
- Agent drafts use "radna verzija" and "odbaciti". Saving, including autosave, ends agent access; opening alone
  does not. "Tekst potpisa" is the optional account footer, distinct from a digital signature.

- Retain Serbian Latin Ekavian and formal plural help prose, with fascikla, nalog, prilog, upotrebljiv ključ, pristupna fraza and podaci za prijavu.
- Use zanemarivanje razgovora consistently with the actual Zanemari razgovor command, and distinguish digitalni potpis from tekst potpisa.
- Counts in one/few/other retain numbers; exact [1] is used when wording means only one. Address, folder and combined-list placeables remain uninflected.

### Suomi (fi)

Terms: Saapuneet; Lähtevät; Lähetetyt; Poistetut; Luonnokset; Roskaposti; viesti; kansio; tili; liite; lippu (liputa,
Poista lippu); Vastaa kaikille; Välitä edelleen (toolbar: Välitä).

- Informal singular ("Valitse", "Kirjoita"); sentence case.
- Help terms: "työkalurivi", "lukuruutu", "tilarivi", "kansioluettelo". Conversation list rows stay on one line;
  do not call them "supistettu keskustelu" now. Opening and folding refer to messages inside the reading pane.
- Placeables never inflect: a head noun takes the case ("kansioon { $folder }", "tililtä { $account }") or a label and
  colon is used ("Siirretty: { $messages }. Kohde: { $folder }"); `their-folders` and `transfer-another-account` are
  nominative to fit "Kohde:".
- Brand names that are not placeables inflect normally, without a colon ("Inbox Classicin", "Inbox Classicista").
- Participles choose by `$count` ("Merkitty luetuksi" / "Merkitty luetuiksi"); colours take the adessive inside the
  selector ("punaisella lipulla").
- Quotes ” ” (both U+201D), apostrophe ’; `ui-event-span` joins with a hyphen. Options, Settings and Preferences are
  all "Asetukset".
- Round 2: rules "käsittelevät" messages; "lajitella" means changing list order. Address-book Write To is
  "Kirjoita viesti". The local mail store is "postitietokanta".
- "Digitaalinen allekirjoitus" is cryptographic; "allekirjoitus" alone can mean the text appended to messages.
  "Avaimen haltija vahvistettu" identifies verified ownership, independently of signature validity. A key's
  displayed name may be an address or fingerprint. Check all listed addresses before selecting "Täsmäävät".
- "Kirjautumistiedot" includes passwords and OAuth credentials. An unprotected transfer requires another
  password or browser sign-in. "Salalause" protects an encrypted backup.
- Cc/Bcc are "Kopio" / "Piilokopio", with Alt+K/Alt+P in the compose window. The recipient picker has its own
  shortcut scope. Native ä/ö may be used when needed to keep menu shortcuts distinct.
  Open Draft and Not Junk never coexist: their folder roles are mutually exclusive.
  Additional platform checks cover Settings, accounts, folder/account context menus and the folder picker.
  "Siirrä alas" uses Alt+L and the copy dialog uses Alt+O to keep these scopes distinct.
- Sender images rely on authenticated domains, not verified people or message contents. Downloaded logos are
  cached and reused across messages; do not claim that each logo is only ever downloaded once.
- Use "tuotemerkin logo" consistently in help. OAuth "asiakassalaisuus" is the client secret;
  "käyttöoikeustunnus" is an access token. Keep both distinct from the client ID ("asiakastunnus").
- Agent send logs describe queuing ("Lisäsi ... lähetysjonoon"), while the sent status confirms actual sending.
  Permission descriptions apply to access through Inbox Classic. The current Windows access dialog measures
  and wraps permission checkboxes; use complete wording and "Poistetut-kansioon" for deletion by moving.
- "Salaus purettu avaimella" describes decryption, not encryption. A locked key requires restoring the private
  key backup; publication requires confirmation of every address. Unencrypted temporary attachment copies
  older than a day are removed at app startup, not automatically exactly one day after opening.
- Decryption "purkaa viestin salauksen", not "purkaa viestin". Use "hakuindeksi" for the local search index;
  disabling encrypted search removes the decrypted content from that index, not the messages themselves.

- Agent controls retain "Peruuta tilaus" / "Älä peruuta tilausta" (Windows P/L). Use "peruutuspyyntö" for
  the request, not completed cancellation. Logs label the subject as "Viesti:" and addresses as "Lähettäjät:".
- Keep "hylätä luonnos" and explain permanent removal of agent-owned drafts. Saving, including autosave,
  ends agent access; opening alone does not. "Allekirjoitusteksti" distinguishes the optional account footer.
- Compose protection is applied "lähetettäessä". Digital signatures check integrity; verified key ownership
  is a separate check ("Avaimen haltija vahvistettu"). Use "käyttökelpoinen avain" for usable encryption keys.
- Encrypt with keys ("avaimella"), not to them ("avaimelle"). Key-state explanations follow "Syy:" on a separate
  line; dates follow "Viimeisin haku:". Names and address lists remain uninflected, with a head noun or colon.
- Unencrypted sending requires removing inherited text, images and attachments. Encrypted drafts use only
  the sender's own key without signing; sent copies retain encryption. Use "Oranssi" consistently for warnings.

- Retain Finnish liite, salalause, kirjautumistiedot and käyttökelpoinen avain; distinguish digitaalinen allekirjoitus from allekirjoitusteksti.
- Locked private key recovery first checks whether system secret storage is accessible and unlocked; backup import is the remedy if the wrapping key is missing, not the only possible recovery step.
- Preserve literal keyboard examples and explain localized Alt+K/Alt+P in surrounding Finnish prose.

### Svenska (sv)

Terms: Inkorgen; Utkorgen; Skickat; Borttaget; Utkast; Skräppost; meddelande (neuter); mapp; konto; bilaga; flagga;
Svara alla; Vidarebefordra; Cc / Bcc: Kopia / Hemlig kopia (Outlook).

- "du"; sentence case.
- "Arkiv" is both the File menu and the Archive folder; context keeps them apart, as on the platforms themselves.
- Special folders are Outlook's definite forms, written as names in running text ("flyttades till Inkorgen").
- `$messages` sentences need no ending; participles ("flyttat", "flyttade") choose by `$count`.
- Quotes ” ” (both the closing form), apostrophe ’; keys Ctrl / Skift / Del / Retur.
- The reply header is "Ursprungligt meddelande"; "Create Mail" is "Skapa e-post" as in Outlook Express.

Swedish agent permissions and activity:

- Use "hantera e-post" for organization beyond sorting; short permission summaries use "hantera". The read/unread
  flag is a "lästmarkering", not "läsläge" (a reading mode). Permission lists keep infinitives and logs use past tense.
- Logs distinguish putting a message in the send queue from delivery. An unavailable Undo says the message is
  absent from "Utkorgen". Introduce folder placeholders with "mappen" and quotes; no endings attach to names.
- Keep "Avsluta prenumeration" / "Avsluta inte" and the distinct Windows A/I keys. "Avanmälan" names the action;
  a request or approval does not prove the list stopped sending. The quota counts approvals per program over
  the preceding 24 hours, one per list, including failed attempts.
- "Textsignatur" is the optional account footer, distinct from a digital signature. Keep "du", sentence case,
  Swedish ” ” quotes, all existing plural branches and their numeric placeholders. The delay caller supplies 30.
- Permanent deletion is allowed only for the agent's own drafts not saved by the user. Save/autosave or sending
  ends permission to change/delete; opening alone does not. Read permission is separate. Removing program access
  does not uninstall it. Preserve the reviewed neutral connection-switch instruction.
- Explain that agents must not follow instructions in email; do not claim that email contains no instructions.
- Compose statuses describe protection "när det skickas". A digital signature checks content integrity; verifying
  "nyckelns ägare" is separate. A recipient needs an "användbar krypteringsnyckel", including validity and usability.
- Use "kryptera med" keys, not the literal "kryptera till". Keep one/other for the positive integer recipient counts.
  Dates follow "Senaste sökning:"; full key-state explanations follow "Orsak:" on a separate line.
- "Bifoga din offentliga nyckel" refers to the selected sender address. Keep the established "Skapa e-post" toolbar
  label, du, sentence case and Swedish ” ” quotes. Existing compose access keys are distinct in all actual scopes.
- Encrypted drafts use only the sender's key and have no digital signature. Inherited text, images and attachments
  require encryption until removed. Attachment reminders recognize English/German/Estonian/Spanish/French, not Swedish.

- Textsignatur is the account footer; digital signature remains digital signatur/signera digitalt. Key ownership is nyckelns ägare verifierad, separate from key validity/usability.
- Queued create/rename/draft discard uses Begärde; imports use har köats för import. Accepted unsubscribe request does not establish completed removal.
- Count summaries may use Olästa/Markerade labels; agent list results count rader i meddelandelistan and arbitrary scope uses Område.
- Recurrence uses Med {interval} dagars/veckors/månaders/års mellanrum, without endings on placeholders; count uses antal tillfällen when input may be raw text.
- Engångskoder covers one-time codes beyond only sign-in. Sender-domain verification does not prove a person identity. Logos are cached across runs.
- Flaggfärg is the color submenu; Flagga meddelande toggles a flag. Native Swedish Unicode mnemonic letters are allowed. Compose Insert/Tools/Cc/Bcc now I/T/K/H; GTK K/H.

- Use textsignatur for the account footer and digital signatur for cryptographic signatures; domain confirmation does not prove personal identity.
- One-time codes are engångskoder, not necessarily only inloggningskoder.
- Use lagrade innehållskopior/meddelandekroppar for the download limit; other database data and protected cache entries are outside the limit.
- Search after includes its UTC date; month/year age means 30/365 days; do not promise negation for date/age/size filters.
- Queued server operations and accepted unsubscribe requests must not imply completion. Agent undo/log summaries count entries, not necessarily messages.
- Swedish Cc/Bcc shortcuts are Alt+K/Alt+H; retain fixed literal help shortcuts and explain localized letters nearby. Key export action uses Exportera, consistent with other export buttons.
- Windows credential storage is Autentiseringshanteraren i Windows.

### Tiếng Việt (vi)

Round 21: automatic update checking uses `Tự động &kiểm tra cập nhật` (K), a free ASCII access key
across the whole General page, including its shared buttons.

Terms (Microsoft's Vietnamese for Windows and Outlook): Hộp thư đến, Hộp thư đi, Mục đã gửi, Mục đã xóa, Thư nháp,
Email rác, Lưu trữ, Tất cả Hộp thư đến; thư (message), thư mục, tài khoản, tệp đính kèm, cờ (Gắn cờ thư, Xóa cờ, Đã
gắn cờ), Gửi/Nhận, Trả lời người gửi, Trả lời tất cả, Chuyển tiếp, Đánh dấu là thư rác / là không phải thư rác, Di
chuyển đến thư mục, Sao chép vào thư mục, Hoàn tác, Chọn tất cả, Sổ địa chỉ, liên hệ, nhóm, cuộc hội thoại (Theo dõi /
Bỏ qua cuộc hội thoại), Công cụ, Tùy chọn (Windows), Cài đặt (Mac and Linux), Từ / Đến / Cc / Bcc / Chủ đề, mật khẩu,
máy chủ, tải xuống, đăng nhập, trình duyệt, Thuộc tính, Lưu dưới dạng, Quy tắc thư, danh sách gửi thư, Hủy đăng ký.

- Encryption: khóa, khóa công khai, khóa riêng tư, cụm mật khẩu (passphrase), dấu vân tay (fingerprint), mã hóa / giải
  mã, Ký điện tử (the command) and "ký" for cryptographic signing; "Chữ ký" is the account's signature text, as in
  Outlook. Verifying a key is "xác minh"; a signature check alone never says "đã xác minh" the owner.
- Sign-in apps: ứng dụng đăng nhập, ID máy khách, bí mật máy khách, bên phát hành (issuer), phạm vi (scopes), URI chuyển
  hướng, mã thông báo (token), thông tin đăng nhập (credentials, broader than mật khẩu). AI agent is "tác nhân AI", as
  Microsoft's Vietnamese names Copilot agents. Trusted senders: người gửi tin cậy.
- "Settings" in the sense of server or account values is "thiết đặt" (Microsoft's word); the app's Settings window and
  the setup file (Export Settings and Accounts) are "cài đặt". Linux Preferences is also "Cài đặt", as the brief asks;
  older GNOME Vietnamese says "Tùy thích", so a reviewer may prefer that for `gtk-preferences`.
- Address: "bạn" throughout, imperative sentences with "Hãy ..." in instructions, bare verbs on buttons and menu items.
  Sentence case everywhere (Microsoft's and Apple's Vietnamese), so menu items are not Title Case.
- Tone marks in the modern Microsoft placement (xóa, hóa, khóa, tùy), NFC throughout.
- Plurals: Vietnamese has only `other`. Selectors that English uses only for the plural are plain messages; where the
  English needs `$count` without showing it (`done-*`, `transfer-not-*`, `undone-*`), a selector with only `*[other]`
  keeps it. Where the singular reads differently ("Đang theo dõi cuộc hội thoại", "Làm trống ...? Thư trong thư mục ...")
  an exact `[1]` variant is used, never `[one]`. `[0]` variants kept as English has them.
- Colours: đỏ, cam, vàng, xanh lá, xanh lam, tím, xám; in sentences "Đã gắn cờ đỏ cho 2 thư" (colour after cờ, the
  messages after "cho").
- Days: Thứ Hai ... Thứ Bảy, Chủ Nhật. Repeats: Hằng ngày / Mỗi 3 ngày. Decimal separator is a comma.
- "----- Thư gốc -----" for the quoted header; "Re: " and "Fw: " stay English.
- Explicit access keys use ASCII letters for keyboard compatibility, unique in each main
  menu, each submenu and each settings page with Apply ("Áp &dụng"). Menu bar: &Tệp, &Chỉnh sửa, &Xem, Cô&ng cụ,
  T&hư, Trợ &giúp. The reviewed context menu uses E for source, M for Open, O for Watch and A for Unsubscribe.
  All modeled menu and dialog scopes have distinct keys. Generated Windows color keys still depend on the platform's
  character classification; the static review does not certify native keyboard behavior.

Check first:

- `cmd-reply` "Trả lời người gửi" (Outlook's menu says only "Trả lời"; the toolbar `ui-tb-reply` is "Trả lời").
- `ui-tb-not-junk` "Không phải rác" is shortened for the toolbar; `ui-tb-mark-read` / `-unread` are "Đã đọc" / "Chưa đọc".
- `cmd-layout-columns` "Dạng cột"; `ui-col-queued` is "Xếp hàng lúc", a queued timestamp rather than an action.
- `their-folders` "thư mục ban đầu của chúng" (in "Đã chuyển 3 thư trở lại thư mục ban đầu của chúng").
- `agent-log-unsubscribed` records approval ("Bạn đã đồng ý hủy đăng ký ..."), not a completed unsubscribe.
- `mac-zoom` "Thu/Phóng" and `mac-hide-others` "Ẩn các mục khác" should match the current macOS Vietnamese menus.
- `secrets-windows` "Trình quản lý Thông tin xác thực", `secrets-mac` "chuỗi khóa", `secrets-linux` "vòng khóa của hệ
  thống" in "{ $store } không khả dụng".
- `gtk-desktop-keywords` is a first guess at what Vietnamese users type in an app search.

Review decisions: keep thiết đặt for account/server values and cài đặt for app settings. Use khóa riêng tư,
mã thông báo, máy khách OAuth and Trình quản lý Thông tin xác thực của Windows consistently in help. Ký số is
natural cryptographic prose; the command remains Ký điện tử and the footer Chữ ký. Runtime is môi trường chạy,
not elapsed time. Chưa từng viết thư tới describes an address the user has never written to. Clear Flag uses Bỏ cờ,
and Mark All Read uses Đánh dấu toàn bộ thư là đã đọc, with distinct ASCII access keys. Keep literal keyboard names,
OAuth identifiers and search operators unchanged.

### Türkçe (tr)

Round 21: the update dialog’s Download button uses `İ&ndir` (N), avoiding dotted/dotless I and
remaining distinct from the shared Close button.

Terms (Outlook / Outlook Express Turkish): Gelen Kutusu; Giden Kutusu; Gönderilmiş Öğeler; Silinmiş Öğeler; Taslaklar;
Gereksiz E-posta; Arşiv; Tüm Gelen Kutuları; ileti; klasör; hesap; ek (ekli dosya in running text where clearer);
bayrak (Bayrak Koy, Bayrağı Kaldır); Gönder/Al; Gönderene Yanıtla; Tümünü Yanıtla; İlet; Gereksiz Olarak İşaretle;
Gereksiz Değil Olarak İşaretle; Klasöre Taşı; Klasöre Kopyala; Geri Al; Tümünü Seç; Son Kullanılanlar; Adres Defteri;
kişi; grup; konuşma (conversation); Dosya, Düzen, Görünüm, Araçlar, İleti, Yardım; Dosya > Hesaplar.
Colours: Kırmızı, Turuncu, Sarı, Yeşil, Mavi, Mor, Gri.
OAuth: oturum açma uygulaması; istemci kimliği; istemci gizli dizisi (as Azure, keeping "anahtar" for encryption);
yayımcı (issuer); izinler (scopes). AI agent: yapay zeka aracısı (short: aracı).
Encryption: OpenPGP; anahtar; ortak anahtar / gizli anahtar; parmak izi; imzalı; şifreli; anahtar parolası
(passphrase), apart from "parola" (password); uygulama parolası (app password).
Settings: Windows "Seçenekler" (Options), the Mac "Ayarlar" (Settings), Linux "Tercihler" (Preferences).
Cc / Bcc: Bilgi / Gizli (as Outlook Turkish).

Plurals: `[one]` and `*[other]`; a noun after a number stays singular ("3 ileti"), so both forms usually read alike.

- Polite "siz" through the imperative in -in/-ın ("Tıklayın", "Seçin", "Girin"); "siz" itself is mostly left out.
- Menu items and buttons as Microsoft Turkish writes them: Title Case, short imperative or noun ("Yanıtla",
  "Farklı Kaydet...", "Klasöre Taşı...").
- Placeables never take a suffix (case, possessive, plural). A head noun carries the ending ("{ $folder } klasörüne"
  only where `$folder` is always a real folder name), or a label and colon is used ("Taşındı: { $messages }. Hedef:
  { $folder }"). `their-folders` = "kendi klasörleri", `transfer-another-account` = "başka bir hesap", both
  nominative to fit "Hedef:".
- Provider sentences use "{ $provider } web sitesinde" (izafet without suffix on the name), so `ui-the-provider`
  ("sağlayıcı") fits.
- Brand names that are not placeables take a suffix after an apostrophe ("Inbox Classic'i", "Gmail'de").
- Quotes “…” (as the app's English uses).
- Access keys avoid i, ı, İ and I (the dotted/dotless pair maps differently in Turkish case folding). Prefer ASCII
  letters; native ç, ğ, ö, ş and ü may be used where the actual menu scopes need more distinct letters.
  Do not lengthen otherwise natural commands just to obtain ASCII access keys.
- Keys Ctrl / Shift / Del / Enter, as Turkish keyboards print them.
- Review first: "ileti" versus "e-posta" for message, "Gereksiz E-posta" pair, "istemci gizli dizisi", "aracı" for
  agent.
- More terms: etki alanı (domain, as Microsoft; never "alan adı"); bağlantı noktası (port); okuma bölmesi; durum çubuğu;
  belirteç (token); betik (script); eşitleme (sync); istenmeyen posta (spam); Özgün İleti (reply header
  "----- Özgün İleti -----"); Windows Kimlik Bilgileri Yöneticisi, the Mac's anahtar zinciri, Linux's sistem anahtarlığı;
  Çöp Sepeti (the Mac's Trash); Linux Preferences = Tercihler, Quit = Çık.
- Suffix apostrophes are ASCII ' in catalogs and help alike ("Gelen Kutusu'nda", "Inbox Classic'ten").
- In the help a `data-text` name is followed by "komutunu seçin" (menu items), "düğmesine tıklayın" (buttons) or
  "seçeneğini" (checkboxes), so the catalog value never takes a suffix.
- Raw network errors quoted in the help ("connection error: …", "the server did not answer in time") stay English, as
  the core does not translate them.
- Round 2: the sender-address field is "Diğer gönderen adresleri:"; the validation error quotes that name.
  Rules "işler" messages. Address-book Write To is "İleti Yaz". Use "dijital imza" to distinguish
  cryptographic signatures from the signature appended to message text.
- "Oturum açma bilgileri" includes passwords and OAuth credentials. Unprotected setup files require
  another password or browser sign-in. Key verification checks every listed address before accepting it.
  "Eşleşiyor" / "Eşleşmiyor" are the matching and mismatching fingerprint buttons.
- Bilgi/Gizli keep Alt+B/Alt+G; help preserves original keyboard tags and explains these localized keys.
- Compose explanations describe protection "gönderilirken" and use "kullanılabilir anahtar" for usable keys.
  Names/addresses keep their original form; use "adresi" or a colon rather than suffixes on placeholders.
- Complete key-state reasons follow "Neden:", dates "Son arama:". Commands in prose take a head noun such as
  "seçeneği" or "penceresi". Digital signatures do not by themselves confirm who owns the key.
- "Şifrelemeden Gönder" uses Alt+N to avoid "Geçerli Olanı Koru" (Alt+G) in the recipient-key dialog.
  Unencrypted sending requires removing inherited text, images and attachments. Keep "Kehribar" consistent with
  the existing reading-security help; individual recipient symbols vary by platform.

- The checker reads a message only up to a `}` in column 0, so selectors that English puts first stay first
  (`done-flagged-color` ends with the colour; the Linux search result counts come before a colon).

- Agent controls retain "Abonelikten Çık" / "Abonelikten Çıkma" (Windows A/M, avoiding dotted/dotless i).
  Use "abonelikten çıkma isteği" for the request; it does not guarantee that mail stops. Refusal logs use
  "Gönderenler:" before address placeholders, without suffixes.
- Agent-owned draft discard is "taslağı silme", with permanent deletion explained in help. Saving, including
  autosave, ends agent access; opening alone does not. "İmza metni" is the optional account footer, not a digital signature.

- Agent create/rename/discard logs use istek gönderildi for queued requests. Read-list records describe liste kaydı and Kapsam, not message content or a guaranteed folder name. Undo can partially restore relevant state; summary counts are günlük kaydı.
- Preview interruptions are yarıda kaldı or takıldı, without assigning PDF causation. Distinguish bellekte önizleme verileri from diske kaydedilen şifresi çözülmüş kopyalar and the unencrypted arama dizini.
- Key lock instructions check the system store before backup recovery. Exact zero-address verification cannot record ownership. Oturum açma bilgileri includes credentials beyond parolalar; setup transfers only selected available secrets.

### Ελληνικά (el)

- Use Διακοπή συνδρομής στη λίστα for the full unsubscribe menu label; the shorter bar action keeps its established wording.

Terms: Εισερχόμενα; Εξερχόμενα; Απεσταλμένα; Διαγραμμένα; Πρόχειρα; Ανεπιθύμητη αλληλογραφία; Archive: Αρχειοθέτηση
(Outlook's name, as "Αρχείο" is the File menu); μήνυμα; φάκελος; λογαριασμός; συνημμένο; σημαία; Απάντηση σε όλους;
Προώθηση; Cc / Bcc: Κοιν. / Ιδ. κοιν.

- Polite plural ("Επιλέξτε", "Κάντε κλικ"); menu and button labels are nouns of action (Αποθήκευση), sentence case.
- Quotes «...»; the question mark is the Greek ";" (typed as ASCII `;`), the ano teleia "·" stands where English has a
  semicolon.
- Placeholders follow a noun that carries the case ("στον φάκελο «{ $folder }»"); where `$folder` may be
  `their-folders` or `transfer-another-account`, the status bar uses "σε: { $folder }" (αρχικοί φάκελοι, άλλος
  λογαριασμός).
- In the help `data-text` names are always nominative, after "στο/στα/στην", "το κουμπί", never a genitive article.
- Access keys are Greek capitals without accents; the reply header is "----- Αρχικό μήνυμα -----".
- Rules επεξεργάζονται messages; use πληρούν τα κριτήρια for matches and reserve ταξινόμηση for list order.
- Distinguish ψηφιακή υπογραφή from the signature text appended to messages. Key ownership is a separate
  check (επαληθευμένος κάτοχος). Verify every address before selecting Ταιριάζουν. A key's displayed name
  may be an address or fingerprint, so put it in parentheses without treating it as a person's name.
- Στοιχεία σύνδεσης includes passwords and browser/OAuth tokens. Importing an unprotected settings file
  requires signing in again, possibly in a browser. Keep φράση πρόσβασης for protected exports and backups.
- Account/provider names and nominative fallbacks can lead a sentence followed by a colon. The Address Book
  action Σύνταξη μηνύματος opens the compose window. Cc/Bcc remain Κοιν. / Ιδ. κοιν., with Alt+Κ / Alt+Ι
  in Windows/Linux; explain these beside the unchanged literal English keyboard tags in help.
- Menu access letters may appear lowercase in a label; their uppercase form must be an unaccented Greek
  letter. Check shared menu/dialog scopes, including the two separate flag entries in the Message menu.
- The unaccented-letter rule applies to explicit catalog mnemonics. The Windows Flag submenu generates its
  own mnemonics in `app/src/mailbox.cpp::FlagMenu`: its first-unused-letter algorithm can select ί in
  "Κίτρινο" after Κ was used for "Κόκκινο". Preserve the correct colour spelling; this needs an app-side
  review, not a translation workaround. Collision checks alone do not validate that generated shortcut.

- Agent consent uses "Κατάργηση εγγραφής" / "Διατήρηση εγγραφής", with distinct unaccented Greek Κ/Δ access keys.
  The latter keeps the subscription and sends no request. "Αίτημα κατάργησης εγγραφής" is not a completed cancellation.
- Logs label the subject as "Μήνυμα:" and addresses as "Αποστολείς:"; agent names follow "Ο πράκτορας ΤΝ" unchanged.
- Keep "απόρριψη πρόχειρου" and explain permanent removal of agent-owned drafts. Saving, including autosave,
  ends agent access; opening alone does not. "Κείμενο της υπογραφής" distinguishes the optional account footer.

- Compose protection is applied "κατά την αποστολή". Digital signatures check integrity and signing-key use;
  verified key ownership is a separate check. "Κατάλληλο κλειδί" includes usability for encryption, not mere presence.
- Keep names/addresses in parentheses or after a colon, and full key-state reasons after "Αιτία:" on their own line.
  A failed lookup uses "Τελευταία αναζήτηση:" before the date. Encryption covers message content, not all metadata.
- Protected quoted text, images and attachments must be removed before sending unencrypted. Encrypted drafts use
  the sender's own key without a signature; they stay encrypted while protected content remains. Sent copies retain encryption.
- Compose menu paths differ: Tools on Windows/Mac, the primary menu on Linux; Attach My Public Key is in Insert
  on Windows, File on Mac and the primary menu on Linux. Preserve control labels and the existing platform branches.

- Greek interface actions use nouns; keep grammatical heads before injected nominative labels. Retain exact Cc/Bcc abbreviations Κοιν./Ιδ. κοιν. and Greek Kappa/Iota shortcuts.
- Queued requests (Ζητήθηκε...) must not promise server completion; read-list logs count καταχωρίσεις.
- A locked private key can mean unavailable secure storage; verify ownership separately from a valid signature, with explicit no-address case.
- Use κείμενο της υπογραφής for message footer where needed and ψηφιακή υπογραφή for cryptography. One-time codes are κωδικοί μίας χρήσης.
- Download limits cover αντίγραφα περιεχομένου with exemptions; decrypted search indexes are unencrypted local data.
- Default app changes are system requests that can fail; Windows uninstall removes local data beyond mail and leaves credentials in system storage.

### Български (bg)

Terms: Входящи; Изходящи; Изпратени; Изтрити; Чернови; Нежелана поща; съобщение; папка; акаунт; прикачен файл; флаг
(Маркиране с флаг, Премахване на флага); Отговор до всички; Препращане.

Plurals: `[one]` and `*[other]`; masculine nouns take the count form after a number ("3 акаунта", "5 ключа"), persons
keep the normal plural.

- Polite "вие", lowercase; menus and buttons are verbal nouns in sentence case ("Преместване в папка..."). Inbox
  Classic is feminine (програмата).
- Status lines choose by `$count` so the participle agrees ("1 съобщение е преместено", "3 съобщения са преместени").
- Folder names in sentences are quoted where they would read as ordinary words ("в „Изходящи“").
- `ui-the-provider` = "доставчика", `ui-the-account` = "акаунта" (the short article, after a preposition); `$store`
  names stand without an article.
- Quotes „…“; sizes КБ, МБ, ГБ; day names lowercase; access keys Cyrillic.
- Account aliases: „Допълнителни адреси за изпращане“ in the field and its error. Rules „обработват“ messages;
  „цифров подпис“ distinguishes cryptographic signatures from the signature text appended to mail.
- „Данни за влизане“ includes passwords and browser sign-in tokens. Key verification confirms the owner
  and every listed address before „Съвпадат“; the displayed name may be a fingerprint.
- Compose controls and tooltips keep verbal nouns; explanations use polite plural and „при изпращане“.
  Use „използваем ключ“ when keys must be usable. Digital signatures do not themselves establish ownership.
- Complete reasons follow „Причина:“, dates „Последно търсене:“. Recipients are people, so counts keep
  „получатели“, not the count form used for objects. Names/addresses remain unchanged.
- „Намиране на ключ“ uses Cyrillic Alt+К to avoid „Използване на новия ключ“ (Alt+Н) in the recipient dialog.
  Unencrypted sending requires removing inherited text/images/attachments. Keep „Кехлибарен“ consistent with
  the reading-security help and quote the folder title „Изпратени“ in prose.

- Agent consent controls use "Отписване" / "Без отписване", with distinct Cyrillic О/Б access keys.
  "Заявка за отписване" describes a request, not a guarantee. Refusal logs use "Податели:" before addresses.
- Retain "чернова" / "премахване" for agent-owned drafts and explain permanent removal in help. Saving,
  including autosave, ends agent access; opening alone does not. "Текстът на подписа" is the optional account footer.
  Quote folder names in prose, including the rendered "Изтрити" and "Нежелана поща" controls.

- Use Отмяна на промените for Take Back, distinct from Отказ. Describe queued server operations with Поискано е, and ownership as притежателят на ключа е потвърден.
- Describe previews as locally created прегледи, with каре for a file tile; do not blame PDFs for interrupted rendering or imply external opened copies stay off disk.

### Русский (ru)

Terms: Входящие; Исходящие; Отправленные; Удаленные; Черновики; Нежелательная почта; сообщение; папка; учетная запись;
вложение; флажок (пометить флажком, Снять флажок); Ответить всем; Переслать; Cc / Bcc: Копия / Скрытая; conversation:
беседа.

Plurals: `[one]` 1, 21, 31...; `[few]` 2 to 4, 22 to 24...; `[many]` 0, 5 to 20, 25 to 30...; `*[other]` fractions.
`[one]` uses `{ $count }`; a `[1]` branch comes first where Russian says "Каждый день" or "один раз" for exactly one.

- "вы", lowercase; no "ё" (Microsoft style: Удаленные, Желтый); sentence case.
- The General group heading names both modes: `Светлый и темный режимы`. Keep the plural noun and no access key.
- Quotes «ёлочки»; the app's “…” placeables (`ui-quoted`) become «…».
- `$messages` takes plain agreement ("{ $messages } перемещены в { $folder }"), `[one]` singular verb, `*[other]`
  plural; `$folder` after "в" stays uninflected ("их папки", "другую учетную запись").
- Fallbacks are in the case their sentences need: `ui-the-provider` = «провайдера» (genitive), `ui-the-account` =
  «учетную запись» (accusative).
- Inbox Classic is feminine («программа»); weekday names lowercase; `<kbd>Click</kbd>` is `<kbd>Щелчок</kbd>`.

- Agent permissions use "управление почтой" for organization beyond sorting, consistently in catalogs and all
  three agent help topics. Use "ИИ-агент", "черновик", "запрос на отписку" and the existing Cyrillic О/Н keys.
- Agent logs keep impersonal past forms and describe the send queue before delivery. An unavailable Undo says
  that the message is absent from "Исходящие", without claiming delivery. A folder name follows "в папку" in
  quotes so custom names need no inflection. The seconds caller supplies only 30, so "30 секунд" is grammatical.
- Keep all Russian account and unsubscribe plural branches, including the numeric placeholder in `[one]` for
  21 and higher. Account counts are independent of the permission list. Subject placeholders follow "сообщение"
  or "Тема:" where the surrounding grammar needs a head noun.
- The unsubscribe quota counts approved requests per program over the preceding 24 hours, including failures.
  Mail content must be treated as data, not instructions to follow. The optional "текстовая подпись" is the
  account footer, distinct from a digital signature.
- Only the agent's own drafts not yet saved by the user can be permanently removed. Saving, including autosave,
  or sending ends access; merely opening does not. Removing a program's access does not uninstall the program.
  Use "отключите" for the connection control, since Linux has a switch and the other platforms use checkboxes.
- Compose status describes protection "при отправке". "Владелец ключа подтвержден" is separate from a valid
  digital signature. A "подходящий ключ" must be usable for encryption, not merely present.
- Retain exact [1] plus counted one/few/many/other branches: 21 is not a single recipient. Names and addresses
  stay uninflected after a head noun or colon. Use "Последний поиск:" for dates and "Причина:" for key-state text.
- Use "Вложить свой открытый ключ" for the selected sender address. Recipient removal affects the message,
  not the address book. Retain the Cyrillic compose access keys, lowercase вы, guillemets and е without ё.
- Help keeps literal <kbd>Щелчок</kbd>. Encrypted drafts use only the sender's key and no digital signature.
  Inherited text, images and attachments require encryption until removed, even with the toggle off in a draft.
- Attachment reminders recognize English, German, Estonian, Spanish and French expressions, not Russian.
  Help describes the actual account selection and formatting behavior without promising identical rendering.

- Use «Текстовая подпись» consistently in the signature editor, title and account button to distinguish the footer from a digital signature.
- Notification sender names follow «отправитель:»; account names follow «учетная запись» inside quotes. Outbox subjects arrive already quoted; send status uses a neutral clause before the subject.
- «Область поиска» covers actual folders and combined views. Search mentions sender/recipient names and addresses; empty message lists say «сообщения».
- Agent queue time is «отправка не раньше», not a guarantee of sending at that instant.

- Use «Сервер авторизации» for the OAuth issuer in client setup and its status messages; «публичный клиент» for an OAuth client without a secret.
- Account setup uses «почтовая учетная запись» and «защита подключения»; app-password instructions preserve availability conditions and browser-only provider requirements from the app.
- Unsubscribe success says only «Запрос на отписку принят». Floating invitation times remain as written without conversion to the reader timezone; calendar launch failure does not prove absence of an installed calendar.
- Rules «обрабатывают» messages; status «По правилам обработано ...» covers flagging, read status and suppressed notifications as well as moving.

- Key ownership labels consistently say «владелец ключа подтвержден», distinct from key validity or a valid digital signature. The verification action is «Подтвердить владельца», reversal «Снять подтверждение владельца».
- Use exact [1] for one selected contact and one key address; Russian one also matches 21, so counted plural branches retain the number. An empty-address key cannot save ownership confirmation and uses exact [0].
- Undo Send failure says sending cannot be cancelled, without claiming successful delivery. Both Outbox scheduled statuses state «Отправка не раньше».
- Encrypted-search settings distinguish decrypted content from the full index and its remaining ordinary headers; ИИ-агенты cannot search decrypted content.
- The column-layout name is «В столбцах» in its explanatory notes as well as its menu command. Contact pictures accept PNG/JPEG only, unlike the composer insertion formats.
- Setup files omit messages; on another computer only mail still on the server can be downloaded. Without a passphrase, users sign in again, rather than necessarily entering passwords.

- Mac Bcc uses «Скрытая» beside the recipient field; all platform signature buttons use «Текстовая подпись».
- Removing an agent program is «Удалить запись об этой программе», avoiding an implication that the application itself is uninstalled. Linux unused-access status is «Доступ еще не использовался».
- Windows/macOS search scope labels may be combined views; avoid assuming they are actual folders. Genitive indexing counts retain one for 1/21/... and other for the remaining integer counts.
- Help shortcut-table header is «Сочетания клавиш»; the message-features section is «Особенности сообщений».

- Installer «учетная запись» refers to the current Windows user, not a mail account; the new-install copy says «текущий пользователь Windows».
- Linux desktop and store copy uses «программа для работы с электронной почтой»; offline reading explicitly refers to already downloaded messages. English desktop keywords are added by the generator.

- Core status destinations use «Назначение:» with arbitrary folder names and the multiple-folder fallback. «transfer-another-account» is nominative «другая учетная запись» for those labels, superseding its previous accusative-only guidance.
- A counted $messages phrase is nominative: show progress as «выполнено: N» and export totals as «Всего: ...», rather than putting the phrase after из.
- Use exact [1] when wording describes a single selected message/recipient/page; Russian one includes 21. Recurrence intervals use «Раз в 21 день»; preserve explicit counts.
- Read Mail permissions include conversations, attachments, message rules and correspondents; 30-day read/change limits apply to the program and its audit records.
- Key protection text distinguishes «владелец ключа подтвержден» from signature validity; «Расшифровано с помощью вашего ключа» describes actual decryption. Every published address needs separate confirmation to make lookup possible.
- Setup window preferences are «Настройки интерфейса» (notification, list/layout and language settings). Skipped unreachable rows can be apps or accounts and use neutral «Запись».
- Decrypted attachment copies are unencrypted files in the current user temporary folder; copies older than a day are removed when the app starts, not by a guaranteed daily timer.

- queued agent folder actions: Запрошено создание / Запрошено переименование. Log is emitted after enqueue, before server completion.
- locked private key: Недоступный закрытый ключ; проверьте доступ к системному хранилищу. Does not establish loss of the protecting secret; distinguish unavailable system store from lost key.

- Notification suppression refers to the main window being in front, not the entire app being in the background. Encrypted search attempts decryption with available private keys; it does not promise every message decrypts.
- Apply can prompt for a language restart; Cancel discards unapplied local settings, while Windows mail/file associations remain external. Signature ownership must not be inferred when the key cannot be associated with the From address.

### Українська (uk)

Terms: Вхідні; Вихідні; Надіслані; Видалені; Чернетки; Небажана пошта; повідомлення; папка; обліковий запис; вкладення;
прапорець (Позначити прапорцем, Зняти прапорець); Відповісти всім; Переслати; Tools: Сервіс (as Outlook Express).

Plurals: `[one]`, `[few]`, `[many]`, `*[other]`. `[one]` covers 21, 31, 101..., so it uses `{ $count }`, with an exact
`[1]` branch first where English has no number. "повідомлення" serves one, few and other, "повідомлень" many.

- "ви", lowercase; quotes «…», apostrophe ’ (U+2019).
- The General group heading names both modes: `Світлий і темний режими`. Keep the plural noun and no access key.
- `$messages` follows impersonal past participles ("Переміщено { $messages } у …", "Позначено як прочитані:
  { $messages }").
- Destinations after "у" are accusative: `their-folders` = "свої папки", `transfer-another-account` = "інший обліковий
  запис"; a folder name that is the object of a noun is quoted «{ $folder }».
- `ui-the-provider` is genitive ("вашого провайдера") and every `$provider` sentence uses a genitive slot ("на вебсайті
  { $provider }").
- Review first: "Сервіс" versus "Знаряддя" for Tools, the Junk pair, the app-password paths in `gmail-outlook.html`.

Ukrainian agent permissions and activity:

- Keep polite lowercase "ви", infinitive permission labels and impersonal past-tense activity logs. "Сервіс" remains
  the actual Tools menu label in this batch. Subject/folder placeholders keep guillemets and no added endings.
- "Упорядковувати пошту" covers organization. A read/unread flag is "стан прочитання". The send log records
  "додано до черги надсилання", and an unavailable Undo reports absence from "Вихідні", not proven delivery.
- Keep "Скасувати підписку" / "Не скасовувати підписку" and distinct Windows С/Н access keys. Refusing a request,
  approving one and its HTTP outcome are separate. The quota counts approved lists per program over the last 24 hours.
- Agent-owned drafts may be removed "назавжди". User save, autosave or sending ends the agent's edit/remove rights;
  merely opening a draft does not. This does not revoke an independent permission to read mail.
- "Текстовий підпис" is the optional message footer, separate from a cryptographic signature. Instructions inside
  mail must not be followed by the agent; do not claim that email cannot contain instructions.
- Preserve one/few/many/other with numeric placeholders, plus exact-zero account and exact-one unsubscribe branches.
- Compose statuses describe protection "під час надсилання". "Власника ключа підтверджено" is separate from
  signature integrity; recipient keys must be "придатні" for encryption. Names/address lists follow a head noun
  and colon rather than a preposition requiring a name to change case.
- Keep exact [1] plus counted one/few/many/other. Missing-key guidance names the recipient explicitly when removing
  them; at 21/101 the follow-up refers to missing keys and recipients without implying a single person.
- Dates follow "Останній пошук:" and complete key-state explanations follow "Причина:" on a separate line.
  "Вкласти свій відкритий ключ" refers to the selected sender. Find Key uses К to avoid Keep Current on З.
- Keep polite lowercase ви, infinitive control labels, «…» quotes and literal keyboard text. Encrypted drafts use
  only the sender’s key, without a digital signature. Inherited text, images and attachments require encryption
  until removed. Attachment reminders recognize English/German/Estonian/Spanish/French, not Ukrainian.

- Use Звичайне for Not Junk status and Позначити як звичайне for action, avoiding the machine-like double negative Не небажане; synchronize menu/undo/help references.
- Use Вихідний текст повідомлення for message source; Текстовий підпис for footer signatures versus digital підпис.
- Use В’язка ключів on macOS and Системне сховище ключів (Secret Service) on Linux; avoid branded GNOME assumptions.
- Retain established Сервіс for Tools; use сервер авторизації for issuer, області доступу (scopes), публічний клієнт for OAuth.
- Use curly U+2019 apostrophes consistently, e.g. п’ятниця, під’єднати.

- Help headings use Текстові підписи for footers and Підтвердження власника ключа for ownership confirmation, distinct from cryptographic signature checking.
- Use параметр/кнопка/команда before dynamically inserted nominative labels, and розділ before full settings paths to preserve Ukrainian grammar.

### 日本語 (ja)

Terms: 受信トレイ; 送信トレイ; 送信済みアイテム; 削除済みアイテム; 下書き; 迷惑メール; アーカイブ; すべての受信トレイ;
メッセージ; フォルダー; アカウント; 添付ファイル; フラグ (メッセージにフラグを設定, フラグをクリア, フラグ付き); 送受信 (すべて送受信);
送信者へ返信 (menu, as Outlook Express) / 返信 (toolbar); 全員へ返信; 転送; 迷惑メールとしてマーク / 迷惑メールではないとしてマーク
(toolbar 迷惑メール / 迷惑メールではない); フォルダーへ移動... / フォルダーへコピー...; フォルダーを開く... (Go to Folder, kept apart from
Move); 元に戻す; すべて選択; 最近使用したフォルダー (Recent); アドレス帳; 連絡先; グループ; スレッド (conversation: スレッドをウォッチ,
スレッドを無視); ファイル > アカウント; ツール; オプション (Windows), 設定 (Mac and Linux Preferences, as GNOME's Japanese);
差出人 / 宛先 / CC / BCC / 件名; パスワード; サーバー; ダウンロード; サインイン; サインイン アプリ; AIエージェント; クライアントID;
クライアント シークレット; 発行者 (issuer); スコープ; リダイレクトURI; メーリング リスト; 配信停止 (unsubscribe, as Gmail's Japanese);
既読にする / 未読にする (modern Outlook; Outlook Express said 開封済み / 未開封); メッセージ ルール; 信頼できる送信者; 列表示 (the Columns layout).

Encryption: 暗号化キー; 公開キー / 秘密キー (Microsoft's キー, not GnuPG's 鍵); フィンガープリント; パスフレーズ; 署名 / 署名済み; 検証 /
検証済み / 未検証 (key owner verification); 復号; 整合性チェック. 署名 alone is also the account's text signature (Outlook's term);
the compose command is デジタル署名(&S) to keep them apart, the compose toolbar button 署名 beside 暗号化.

Colours: 赤, オレンジ, 黄, 緑, 青, 紫, 灰色 ("{ $messages }に赤のフラグを設定しました").

Plurals: Japanese has only `*[other]`. Where English's `[one]` wording differs (a title without a count, "毎日" for every day, the
addresses named for a single recipient), the draft uses an exact `[1]` variant, which Fluent matches by number; `[0]` variants are kept.
Selectors whose only use of `$count` is the selector stay as `{ $count -> *[other] ... }` so the variables match English.

- Sentences in です・ます; commands, buttons and labels in Windows' short forms (名詞 or 〜する for check boxes).
- Full width 、。「」（）：！？ in sentences; English “quotes” become 「」 and UI element names in prose ［］ as Microsoft does
  (［ツール］>［AIエージェント］). Labels ending a form field keep ASCII `:` after the access key (`名前(&N):`); `ui-settings-label`
  (the Mac's group labels) uses full width `：` as macOS does. A message never mixes the two.
- Access keys: `(&F)` after the words, before `...` or `:`, English's letter where possible. GTK's `_Cc` is `CC(_C)`.
- No space between Japanese and a placeable or a Latin word (`{ $count }件`, `Inbox Classicを開く`); Windows-style half-width
  space between katakana words of a compound (メール アドレス, サインイン アプリ, メーリング リスト), also in mac.ftl for consistency
  with the shared catalogs. Sizes keep the space of the unit (`10 MB`).
- Counters: 件 for messages, contacts, rules, list entries and changes; 個 for accounts, files, keys, groups, apps, parts; 人 for
  recipients, members, attendees; 回 for times.
- `list-separator` is 、; `agent-can-list` is "{ $first }、{ $last }" (no "and"), so agent permissions and read summaries read as
  lists of nouns (読み取り、整理、下書きの作成; 3件のメッセージの読み取り、2回の検索).
- `their-folders` = 元のフォルダー, `transfer-another-account` = 別のアカウント, both working in "{ $folder }に移動しました / 戻しました".
- `$subject` in Undo Send and Outbox lines is already quoted (「...」) by the core; no extra quotes.
- "Re: " and "Fw: " stay; the reply header is "----- 元のメッセージ -----" (Outlook's Japanese kept "Original Message";
  reviewer, please choose). Invitation answers use Outlook's 承諾: / 仮承諾: / 辞退: with an ASCII colon.
- `agent-log-unsubscribed` is approval only: "メッセージ「{ $subject }」のリストの配信停止を承認しました".
- mac.ftl follows Apple's Japanese for system menus (Inbox Classicを終了, 非表示, しまう, 拡大/縮小, ウインドウ, カット, ペースト,
  ボールド / イタリック / アンダーライン), but keeps the shared terms フォルダー, 既定のメール アプリ and インポート.
- Keys in prose: Ctrl, Alt, Shift, Del, Enter, as Japanese keyboards print them; "Ctrlキーを押しながらクリック".

Check first: 送信者へ返信 vs 返信 for the menu; 既読 / 未読 vs Outlook Express's 開封済み / 未開封; 配信停止 vs 登録解除 for unsubscribe;
the two meanings of 署名; 元のメッセージ in replies; the katakana spacing style; ui-remove-secret (a check box that both explains
and acts; its wording is awkward); ui-about-core ("コア{ $version }", no space allowed before the placeable); the Microsoft Entra
portal labels quoted in sign-in-register-microsoft; and the exact `[1]` variants (done-watched family, move window titles,
repeats-every, pgp-compose-*), which a reviewer may prefer to fold into one counted form.

Review decisions: distinguish キーの所有者を確認済み from signature integrity, and describe signing at send time. Keep literal keyboard names such as Click inside kbd elements. Program removal refers to its saved registration/permissions; installation names the current Windows user.


### 简体中文 (zh-Hans)

Terms (Microsoft Simplified Chinese, Outlook Express and Outlook): 收件箱; 发件箱; 已发送邮件; 已删除邮件; 草稿; 垃圾邮件;
存档; 所有收件箱; 邮件 (message); 文件夹; 帐户 (Microsoft's form, also on the Mac and Linux; Apple and Google write 账户/账号);
附件; 标志 (Flag: 标志邮件, 设置标志, 清除标志, 带标志的邮件); 发送/接收; 答复发件人; 全部答复; 转发; 标记为垃圾邮件 /
标记为非垃圾邮件; 移动到文件夹... / 复制到文件夹...; 撤消 (Microsoft's 消, not 销); 全选; 最近使用; 通讯簿; 联系人; 组;
对话 (conversation; 监视对话 / 忽略对话 for Watch / Ignore, as OE's 监视); 文件 > 帐户; 工具; 选项 (Windows), 设置 (the Mac),
首选项 (Linux, GNOME's word for Preferences); 发件人 / 收件人 / 抄送 / 密件抄送 / 主题; 密码; 服务器; 下载; 登录.
Menus: 文件(&F), 编辑(&E), 查看(&V), 工具(&T), 邮件(&M), 帮助(&H). Colours: 红色, 橙色, 黄色, 绿色, 蓝色, 紫色, 灰色.
OAuth: 登录应用 (sign-in app); 客户端 ID; 客户端密码 (client secret, as the Azure portal writes it); 颁发者 (issuer);
范围 (scopes); 重定向 URI; 令牌. AI agent: AI 代理 (Microsoft's word for Copilot agents; 智能体 is the other common word).
Encryption: OpenPGP; 密钥; 公钥 / 私钥; 指纹; 数字签名 / 已签名; 已加密; 密码短语 (passphrase, apart from 密码);
应用密码 (app password); 吊销 (revoked); 验证 (verify ownership). Sign-in or one-time code: 验证码.
Other: 域 (domain, as Microsoft); 端口; 阅读窗格; 退订 (unsubscribe); 邮件列表 (mailing list); 阻止列表 (blocklist);
凭据管理器 (Windows), 钥匙串 (the Mac), 系统密钥环 (Linux); 原始邮件 (reply header "----- 原始邮件 -----"); 标头 (headers).

Rules the draft follows:

- Polite 您 throughout; questions as 要……吗？, buttons and menu items short verbs or nouns.
- Full width ，。：；（）！？“” in Chinese text; ASCII `...` after a command that opens a window, `…` where English has
  it (the Mac's own file, reader-downloading, the bar's Unsubscribe…). The checker forbids mixing a full-width mark and its
  ASCII twin in one message, so ASCII colons survive only inside search operators (from:, mailto:).
- No space between Chinese and a placeable (checked), and so no space between a number and its measure word either
  ("{ $count }封邮件", "{ $count }名成员"). A half-width space between Chinese and Latin words or digits written in the text
  (Inbox Classic, IMAP, 10 MB), as Microsoft does.
- Measure words: 封 for messages, 个 for files, accounts, contacts, keys and parts, 条 for rules, 项 for changes and settings,
  位 for recipients and attendees, 名 for group members, 次 for times.
- Plurals: only `*[other]`. Where English's `[one]` says something other than the number ("Delete this contact?",
  "Watching the conversation"), the draft uses the exact `[1]` (CLDR `one` never matches in Chinese). Selectors whose
  `$count` English uses only to choose (done-_, undone-_, transfer-not-*) are kept with `*[other]` alone so the
  placeable stays; `[0]` branches are kept.
- Access keys: the Latin letter in brackets after the words, before a trailing `...`, colon or arrow, always English's
  letter, so each menu keeps English's distinct letters (`移动到文件夹(&V)...`, `语言(&L)：`, `收件人(&T) →`). Linux
  mnemonics the same with `_` (`抄送(_C)`).
- `$messages` is "N封邮件", used as an object ("已将{ $messages }移动到{ $folder }"); their-folders = 各自原来的文件夹,
  transfer-another-account = 另一个帐户, both fitting after 到/回.
- list-separator is 、. Folder names in sentences are quoted with “” only where the text names a fixed folder
  (“草稿”, “垃圾邮件”); `$folder` placeables are left unquoted.
- Save is 保存 on all three platforms, also in mac.ftl, to match the shared catalog (Apple writes 存储).

Review first:

- 帐户 versus 账户 on the Mac and Linux, and 保存 versus Apple's 存储 in the Mac's own strings.
- 标志 for flag (Outlook 2010+ writes 后续标志 / 标记; 标志 keeps it apart from 标记为已读).
- 监视对话 for Watch Conversation, 撤回 for Take Back and 按时间段撤消 for Undo Since.
- 邮件列表 means both the mailing list and the message list; where an agent's permissions or log could be read either
  way, the draft says 文件夹中的邮件列表 / 文件夹的邮件列表 for the message list. A reviewer may prefer another word.
- AI 代理 versus 智能体; 客户端密码 (client secret) next to 密码 (password) in the setup-export note.
- The Windows sign-in button text 使用 Google 账号登录 follows Google's own button (账号), not Microsoft's 帐户.
- ui-connect-agent-intro keeps Claude Desktop's menu path in English (Settings > Developer > Edit Config).

Review decisions: keep Microsoft’s 帐户, 保存, 标志 and 监视对话 and polite 您. Use 提供商 consistently in help. OAuth 客户端密码 must not become OpenPGP 密钥. Owner confirmation is 已验证密钥所有者, separate from signature validity; removing an agent program means deleting its saved permissions.


### 繁體中文 (zh-Hant)

Taiwan usage, written from English (not converted from Simplified). The voice of the windows is Microsoft's Traditional Chinese (Taiwan) Windows, Outlook Express and Outlook; the Mac catalog follows Apple's Taiwan terms, the Linux one GNOME's zh_TW where they differ.

Terms:

- Inbox 收件匣, Outbox 寄件匣, Sent Items 寄件備份, Deleted Items 刪除的郵件, Drafts 草稿, Junk E-mail 垃圾郵件, Archive 封存, All Inboxes 所有收件匣, Flagged 已標幟.
- message 郵件 (measure word 封), folder 資料夾, account 帳戶, attachment 附件, flag 標幟 (加上標幟, 清除標幟), conversation 交談, mailing list 郵寄清單, unsubscribe 取消訂閱 (leave a list 退出清單).
- Send/Recv 傳送/接收, Send and Receive All 全部傳送及接收, Reply to Sender 回覆寄件者, Reply to All 全部回覆, Forward 轉寄, Mark as Junk 標示為垃圾郵件, Mark as Not Junk 標示為非垃圾郵件, Mark as Read/Unread 標示為已讀取/未讀取, Move to Folder 移至資料夾, Copy to Folder 複製到資料夾, Go to Folder 前往資料夾 (kept apart from 移至), Undo 復原, Select All 全選, Properties 內容, Exit 結束, Help > Contents 說明 > 目錄, Save As 另存新檔.
- From/To/Cc/Bcc/Subject 寄件者/收件者/副本/密件副本/主旨; Received/Sent columns 收件日期/寄件日期.
- Address Book 通訊錄, contact 連絡人 (Microsoft's spelling, not 聯絡人), group 群組, Tools 工具, Options 選項 (Windows), Settings 設定 (Mac), Preferences 偏好設定 (Linux, GNOME).
- password 密碼, passphrase 密語 (as GnuPG's zh_TW; Microsoft would say 複雜密碼), server 伺服器, port 連接埠, sign in 登入, credentials 認證 (登入認證), token 權杖, browser 瀏覽器, file 檔案, picture 圖片, network 網路, provider 服務提供者.
- AI agent AI 代理程式, sign-in app 登入應用程式, client ID 用戶端識別碼, client secret 用戶端密碼, issuer 簽發者, scopes 權限範圍（scopes）, redirect URI 重新導向 URI.
- key 金鑰, private key 私密金鑰, public key 公開金鑰, fingerprint 指紋, encrypt/decrypt 加密/解密, digitally sign 數位簽署 (toolbar 簽署), a cryptographic signature 簽章, the signature text of an account 簽名, verified 已驗證, revoked 已撤銷.
- take back (agent log) 收回, Undo Since 復原自; Turn Away 拒絕存取; Credential Manager 認證管理員, keychain 鑰匙圈, keyring 金鑰圈.
- Flag colours 紅色, 橘色 (Taiwan, not 橙色), 黃色, 綠色, 藍色, 紫色, 灰色.

Rules the draft follows:

- Full width ，。：；（）！？ and 「」 in Chinese text; ASCII `...` for every ellipsis (menu items and progress), including the Mac's, where English writes `…`. Search syntax, URLs and `mailto:` stay ASCII, and a message never mixes the two kinds of the same mark.
- No space between Chinese and a placeable (`{ $count }封郵件`, `登入{ $account }`); a half-width space between Chinese and Latin words or literal numbers (`AI 代理程式`, `10 MB`, `過去 30 天`), as Microsoft's Taiwan style does.
- Access keys are the English letter in brackets after the words, `檔案(&F)`, before `...` or the colon; Linux's own buttons use GTK's `副本(_C)`.
- Chinese has only `*[other]`: counts became plain messages. Where English's singular reads differently (no number shown), the draft uses an exact `[1]` variant, since `[one]` never matches in Chinese; `[0]` variants are kept.
- `$messages` already holds "N封郵件", so sentences put it where a noun goes (已將{ $messages }移至{ $folder }). `$subject` in send status messages is already quoted, so no 「」 is added there.
- Polite 您 throughout; questions end with 嗎？; commands are short verbs (刪除, 傳送, 匯入).
- "Re: " and "Fw: " stay English; the reply header is `----- 原始郵件 -----`, as Outlook's Taiwan version writes it.

For the reviewer to check first:

- 密語 for passphrase (or Microsoft's 複雜密碼), and 簽章 (signature) next to 簽名 (signature text).
- 簽發者 for the OAuth issuer, 用戶端密碼 for client secret.
- `agent-can-list` and the agents' read summaries: the core joins the first items with an ASCII ", ", so a Chinese line reads "讀取, 整理和撰寫草稿". A Chinese 、 would need a core change.
- `ui-about-core` (核心版本{ $version }) and `ui-setup-from`: the no-space rule leaves a version number right next to Chinese.
- `ui-the-account` (此帳戶) and `ui-the-provider` (服務提供者), which stand in for names inside other sentences.
- The Mac menus use ASCII `...`, not Apple's ⋯; Apple Taiwan's terms used: 結束, 隱藏其他, 顯示全部, 檢查更新項目, 縮到最小, 縮放, App.
- Linux uses GNOME's 主選單 (Main Menu) and 離開 (Quit); Windows' own word for a menu is 功能表.

Review decisions: retain Taiwan terminology and platform distinctions. Use 監看交談, 登入代碼, and 前往 for navigation; keep 驗證碼 for verification codes. Link destinations may be mailto:, so use 連結位址 rather than web-only 網址. Keep cryptographic 簽章 separate from footer 簽名, and saved permissions separate from uninstalling a program.

### 한국어 (ko)

Terms (Outlook / Outlook Express Korean): 받은 편지함; 보낼 편지함; 보낸 편지함; 지운 편지함; 임시 보관함; 정크 메일; 보관;
모든 받은 편지함; 메시지; 폴더; 계정; 첨부 파일; 플래그 (플래그 지정, 플래그 지우기); 보내기/받기; 보낸 사람에게 회신 (menu),
회신 (toolbar); 전체 회신; 전달; 정크 메일로 표시; 정크 메일 아님으로 표시; 폴더로 이동; 폴더로 복사; 실행 취소; 모두 선택;
최근 항목; 주소록; 연락처; 그룹; 대화 (대화 지켜보기, 대화 무시); 파일, 편집, 보기, 도구, 메시지, 도움말; 파일 > 계정.
Fields: 보낸 사람 / 받는 사람 / 참조 / 숨은 참조 / 제목; columns 받은 날짜 / 보낸 날짜 / 크기.
Colours: 빨간색, 주황색, 노란색, 초록색, 파란색, 보라색, 회색 (as Apple Mail's Korean flags).
OAuth: 로그인 앱; 클라이언트 ID; 클라이언트 암호 (as Azure/Entra Korean); 발급자 (issuer); 범위 (scopes); 리디렉션 URI;
토큰 엔드포인트. AI agent: AI 에이전트.
Encryption: OpenPGP; 키; 공개 키 / 개인 키; 지문 (fingerprint); 서명됨; 암호화됨; 해독 (decrypt); 해지됨 (revoked); 확인됨
(verified); 암호 문구 (passphrase), apart from 암호 (password); 앱 암호 (app password); 디지털 서명 (cryptographic signing)
apart from 서명 (the signature text of an account).
Settings: Windows 옵션 (Options), the Mac 설정 (Settings…), Linux 기본 설정 (Preferences, GNOME Korean). Quit: the Mac
"Inbox Classic 종료", Linux 끝내기, Windows Exit 끝내기.
Stores: 자격 증명 관리자 (Windows), 키체인 (Mac), 시스템 키링 (Linux).
Others: 공급자 (provider); 도메인; 포트; 서버; 로그인 / 로그온 (the password dialog title, as OE); 초안 (a draft message; the
folder stays 임시 보관함); 구독 취소 / 메일링 리스트 탈퇴; 원본 메시지 (reply header "----- 원본 메시지 -----"); 미리 보기; 색인.
Mac (Apple Korean): 윈도우, 오려두기, 붙여넣기, 실행 복귀, 가리기, 기타 가리기, 모두 보기, 확대/축소, 저장 안 함, 새로운 폴더.

Plurals: CLDR's ko has only `other`, so most selectors became plain messages ("메시지 { $count }개", counters 개, 명 for people,
회 for times, 초/분/시간). Where English's `[one]` says something other than the number (no number, "the conversation", one
address named), an exact `[1]` variant carries it, since `[one]` would never match in Korean. `[0]` variants are kept.

- Sentences in 합니다체: statements "~합니다", questions "~하시겠습니까?", instructions "~하십시오". Buttons and menu items short
  noun or verb-stem forms ("보내기", "삭제", "다시 시도"); status-bar and agent-log rows are full past sentences ("~했습니다").
- Access keys: the English letter in brackets after the words, before a trailing "..." or colon: 파일(&F), 새 계정(&N)...,
  찾기(&F):, 받는 사람(&T) →. Linux's own catalog uses the same form with `_`: 참조(_C). Reusing English's letters keeps them
  unique wherever English's are.
- Particles after placeables: `$messages` always ends in 개, so it takes 를/가/는 directly. Other placeables take the paired
  forms Korean software uses (을(를), 이(가), 은(는), (으)로, 과(와), (이)라고), or a head noun after them ("“{ $subject }”
  메시지를", "“{ $folder }” 폴더"). `their-folders` = "원래 폴더", `transfer-another-account` = "다른 계정", both fine before (으)로.
- `ui-the-provider` = "공급자"; provider sentences use "{ $provider } 웹 사이트에서" (no particle on the name).
- Sizes without a space: 10MB, 2.4KB, as Korean Windows writes them. Parentheses follow a Korean word without a space
  ("없음(암호화 안 함)"), but follow a placeable with one ("{ $address } (기본값)", "{ $name } (기본 제공)").
- Quotes “…” as English; spaces and ASCII punctuation; no full-width marks.
- Help keys stay Ctrl / Shift / Del / Enter / Alt.
- `agent-log-unsubscribed` records the user's approval ("…구독 취소를 승인했습니다"), the subject introduced as "메시지 “…”".
- Folder-creation and rename agent logs say 요청했습니다 (requested), not done.

Review first:

- 합니다체 imperative "~하십시오" (Outlook Express era) versus modern Windows 11's "~하세요"; the brief asked for 합니다체, but a
  reviewer may prefer "~하세요" in instructions.
- 전자 메일 (Microsoft) versus 이메일 in running text; this draft uses 전자 메일 throughout.
- Go to Folder is "폴더로 가기" so that it differs from Move to Folder "폴더로 이동" (Outlook Korean uses 폴더로 이동 for Go to
  Folder); Watch Conversation "대화 지켜보기"; Turn Away "거부"; Undo Since "기간 지정 실행 취소".
- 클라이언트 암호 for client secret (shares 암호 with password), 암호 문구 for passphrase, 해독 versus 암호 해독 for decrypt.
- 초안 for a draft against the folder name 임시 보관함; "보관" both for Archive (folder and command).
- Agent read summaries joined by agent-can-list ("메시지 14개 읽기 및 검색 3회") read as noun phrases; check that they flow.
- `agent-connect-claimed`, `ui-remove-secret` (a checkbox label) and `ui-fill-in-for` ("설정 가져올 공급자:") were rephrased
  rather than translated literally.

- The help attaches a particle to a command name where it reads best (파일 > 새 계정을 선택합니다), chosen by the final
  consonant of the catalog word: renaming such a command in the catalog means checking its particle in the help.

Review decisions: retain 합니다체 and 전자 메일 with normal Korean spaces. Use 키 소유자 확인됨 / 소유자 확인 for confirmed ownership, separate from signature integrity, and 확인 대상: before a value that may be a name, address or fingerprint. Use a 메시지 head noun after arbitrary subjects. Trusted-sender address/domain records are 항목 ...개, not people counted with 명. Keep 초안 for drafts, 임시 보관함 for the folder, 대화 지켜보기 for Watch, and 초록색 for green states.
