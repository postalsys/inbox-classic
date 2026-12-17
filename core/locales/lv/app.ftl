# Latviešu. Melnraksts, gaida dzimtās valodas runātāja pārskatīšanu (sk. core/locales/GLOSSARY.md).
# The words of the windows, the same on every platform. An & marks the letter of a menu item that Alt and the letter
# choose on Windows and Linux (&& is an ampersand); the Mac leaves it out. Put it on a letter of your word, a different
# one for each item of a menu where you can.

## The menus

menu-file = &Fails
menu-edit = &Rediģēt
menu-view = &Skats
menu-tools = Rī&ki
menu-message = &Ziņojums
menu-help = &Palīdzība
menu-layout = &Izkārtojums
menu-sort-by = Kārtot pē&c
menu-text-size = &Teksta lielums
menu-folder = &Mape
menu-advanced = Papildu &funkcijas
menu-insert = &Ievietot

## The commands of the menus, the toolbar and the tray (core/commands.toml)

cmd-new-account = &Jauns konts...
cmd-exit = I&ziet
cmd-sync = Sūtīt un saņemt &visos kontos
cmd-mark-read = Atzīmēt kā &lasītu
cmd-mark-unread = Atzīmēt kā &nelasītu
cmd-pictures = Lejupielādēt &attēlus
cmd-about = &Par Inbox Classic
cmd-new-mail = &Jauns ziņojums
cmd-reply = At&bildēt sūtītājam
cmd-reply-all = Atbildēt &visiem
cmd-forward = &Pārsūtīt
cmd-help = &Saturs
cmd-delete = &Dzēst ziņojumu
cmd-move = Pārviet&ot uz mapi...
cmd-flag = &Atzīmēt ar karodziņu
cmd-new-folder = &Jauna mape...
cmd-rename-folder = Pā&rdēvēt mapi...
cmd-delete-folder = &Dzēst mapi
cmd-empty-folder = &Iztukšot mapi
ui-empty-button = Iztukšot
cmd-accounts = &Konti...
cmd-find = Meklēt &ziņojumu
cmd-save-as = &Saglabāt kā...
cmd-print = Dr&ukāt...
cmd-print-conversation = Drukāt &visu sarunu...
cmd-import = &Importēt ziņojumus...
cmd-outbox = &Izsūtne...
cmd-properties = R&ekvizīti
cmd-mark-all-read = Atzīmēt visus kā lasī&tus
cmd-junk = A&tzīmēt kā nevēlamu
cmd-not-junk = At&celt nevēlama pasta atzīmi
cmd-archive = Ar&hivēt
cmd-watch-conversation = Vērot sa&runu
cmd-ignore-conversation = I&gnorēt sarunu
cmd-next-message = &Nākamais ziņojums
cmd-previous-message = Ie&priekšējais ziņojums
cmd-next-unread = Nākamais nelasītais &ziņojums
cmd-go-to-folder = Pā&riet uz mapi...
cmd-find-in-message = M&eklēt šajā ziņojumā...
ui-go-to-prompt = Pāriet uz mapi:
ui-find-in-message-hint = Meklēt šajā ziņojumā
ui-find-not-found = Šajā ziņojumā nav „{ $words }”
cmd-next-in-conversation = Nākamais ziņo&jums sarunā
cmd-previous-in-conversation = I&epriekšējais ziņojums sarunā
cmd-open-all-messages = Atvērt &visus ziņojumus
cmd-fold-all-messages = Sa&kļaut visus ziņojumus
ui-group-by-conversation = &Grupēt ziņojumus pēc sarunām
ui-conversation-order = Sarunas &secība:
ui-conversation-oldest-first = Vispirms vecākie
ui-conversation-newest-first = Vispirms jaunākie
ui-thread-count = { $new ->
    [0] ({ $count })
    [zero] ({ $count }, { $new } jaunu)
    [one] ({ $count }, { $new } jauns)
   *[other] ({ $count }, { $new } jauni)
}
ui-conversation-to = kam: { $people }
ui-conversation-draft = Melnraksts
ui-conversation-downloading = Lejupielādē…
ui-conversation-you = Es
ui-conversation-messages = { $count ->
    [zero] { $count } ziņojumu
    [one] { $count } ziņojums
   *[other] { $count } ziņojumi
}
ui-conversation-unread = { $count ->
    [zero] { $count } nelasītu
    [one] { $count } nelasīts
   *[other] { $count } nelasīti
}
ui-conversation-found-in = Atrasts mapē „{ $folder }”
ui-conversation-hidden = { $count ->
    [zero] Vēl { $count } ziņojumu
    [one] Vēl { $count } ziņojums
   *[other] Vēl { $count } ziņojumi
}
ui-conversation-open-message = Atvērt ziņojumu
ui-conversation-fold-message = Sakļaut ziņojumu
ui-conversation-show-details = Rādīt informāciju
ui-conversation-hide-details = Paslēpt informāciju
ui-conversation-more = Vairāk
ui-conversation-edit = Rediģēt
ui-conversation-elsewhere = { $count ->
    [1] Šai sarunai ir arī ziņojums citā mapē.
    [zero] Šai sarunai ir arī { $count } ziņojumu citās mapēs.
    [one] Šai sarunai ir arī { $count } ziņojums citās mapēs.
   *[other] Šai sarunai ir arī { $count } ziņojumi citās mapēs.
}
ui-conversation-this-folder = &Tikai šajā mapē
ui-conversation-whole = &Visā sarunā
cmd-folder-list = &Mapju saraksts
cmd-layout-automatic = &Automātisks
cmd-layout-classic = &Klasisks
cmd-layout-columns = K&olonnas
cmd-sort-date = &Datums
cmd-sort-from = &Sūtītājs
cmd-sort-subject = &Temats
cmd-sort-size = &Lielums
cmd-sort-ascending = &Augošā secībā
cmd-sort-descending = D&ilstošā secībā
cmd-text-size-largest = &Vislielākais
cmd-text-size-larger = &Lielāks
cmd-text-size-medium = Vi&dējs
cmd-text-size-smaller = &Mazāks
cmd-text-size-smallest = Vism&azākais
cmd-hide-ignored = Slēpt ign&orētās sarunas
cmd-hide-read = Slēpt &lasītos ziņojumus
cmd-notify = &Paziņot par jauniem ziņojumiem
cmd-open = &Atvērt Inbox Classic
cmd-default-app = Iestatīt kā &noklusējuma pasta lietotni...
cmd-view-source = Ziņojuma pirmko&ds
cmd-inspect-message = &Izpētīt ziņojumu
cmd-copy-bodystructure = Kopēt &BODYSTRUCTURE
cmd-copy-message-location = Kopēt ziņojuma &atrašanās vietu
cmd-download-again = &Lejupielādēt ziņojumu vēlreiz
cmd-ai-agents = &MI aģenti...
cmd-options = &Opcijas...
cmd-message-rules = Ziņojumu &kārtulas...
cmd-encryption-keys = Šifrēšanas &atslēgas...
cmd-create-rule-from-message = I&zveidot kārtulu no ziņojuma...
cmd-unsubscribe = Atteiktie&s no saraksta...
cmd-select-all = Atlasīt &visu
cmd-undo = &Atsaukt
cmd-copy = Kopēt uz &mapi...
cmd-address-book = A&drešu grāmata...
cmd-add-sender-to-book = Pievienot sūtītā&ju adrešu grāmatai
cmd-import-address-book = Importēt &adrešu grāmatu...
cmd-export-address-book = Eksportēt adrešu &grāmatu...
cmd-export-setup = Eksportēt iestatījumus un k&ontus...
cmd-import-setup = Importēt iestatījumus u&n kontus...
cmd-compose-sign = &Digitāli parakstīt
cmd-compose-encrypt = Šif&rēt
cmd-attach-my-key = Pievienot savu &publisko atslēgu

## The tray icon's menu

tray-check = Pārbaudīt, &vai ir jauni ziņojumi
tray-no-accounts = Vēl nav kontu

## Words the windows of more than one platform share

ui-tb-create-mail = Jauns ziņojums
ui-tb-reply = Atbildēt
ui-tb-reply-all = Atbildēt visiem
ui-tb-forward = Pārsūtīt
ui-tb-print = Drukāt
ui-tb-delete = Dzēst
ui-tb-junk = Nevēlams
ui-tb-not-junk = Nav nevēlams
ui-tb-archive = Arhivēt
ui-tb-previous = Iepriekšējais
ui-tb-next = Nākamais
ui-previous-tip = Iepriekšējais ziņojums
ui-next-tip = Nākamais ziņojums
ui-tb-sync = Sūtīt/saņemt
ui-tb-mark-read = Lasīts
ui-tb-mark-unread = Nelasīts
ui-still-running = Inbox Classic joprojām darbojas
ui-no-subject = (bez temata)
ui-quoted = „{ $subject }”
ui-newest-from = Jaunākais ziņojums: { $subject } (sūtītājs: { $sender })
ui-new-messages = { $count ->
    [zero] { $count } jaunu ziņojumu
    [one] { $count } jauns ziņojums
   *[other] { $count } jauni ziņojumi
}
ui-outbox-waiting = { $count ->
    [zero] Mapē „Izsūtne” ir { $count } ziņojumu
    [one] Mapē „Izsūtne” ir { $count } ziņojums
   *[other] Mapē „Izsūtne” ir { $count } ziņojumi
}
ui-outbox-waits = Ziņojums { $subject } gaida mapē „Izsūtne”
ui-outbox-sending = Nosūta ziņojumu { $subject }...
ui-from-account = No konta „{ $account }”
ui-sign-in-refused = Pierakstīšanās kontā „{ $account }” ir noraidīta vai sesija ir beigusies.
ui-sign-in-again-ask = Vai pierakstīties vēlreiz pārlūkprogrammā?
ui-sign-in-again-failed = Neizdevās pierakstīties vēlreiz: { $reason }
ui-unknown-reason = nezināms iemesls
ui-checking = Pārbauda, vai kontā „{ $account }” ir jauni ziņojumi...
ui-done = Gatavs
ui-sent-at = Ziņojums { $subject } nosūtīts plkst. { $time }
ui-draft-saved = Ziņojums saglabāts mapē „Melnraksti”
ui-draft-not-saved = Neizdevās saglabāt ziņojumu mapē „Melnraksti”: { $reason }
ui-about-core = Kodols { $version }
ui-add-account-first = Vispirms pievienojiet pasta kontu.
ui-add-account-first-link = Vispirms pievienojiet pasta kontu, pēc tam vēlreiz noklikšķiniet uz e-pasta saites.
ui-default-app-is = Inbox Classic ir jūsu noklusējuma pasta lietotne. Noklikšķinot uz e-pasta saites, tajā tiek atvērts jauna ziņojuma logs.
ui-select-message-first = Vispirms atlasiet ziņojumu.
ui-store-not-opened = Neizdevās atvērt pasta datubāzi.
ui-store-or-cert-not-opened = Neizdevās atvērt pasta datubāzi vai sertifikāta failu.
ui-help-title = Inbox Classic palīdzība
ui-help-missing = Šajā Inbox Classic kopijā nav palīdzības failu.
ui-ok = Labi
ui-cancel = Atcelt
ui-close = Aizvērt
ui-col-subject = Temats
ui-col-from = Sūtītājs
ui-col-to = Adresāti
ui-col-received = Saņemts
# the column of the glasses of a watched conversation (and the sign of an ignored one)
# a notification of new mail in a watched conversation, over who it is from
ui-watched-conversation = Vērota saruna
ui-col-sent = Nosūtīts
ui-col-size = Lielums
ui-col-folder = Mape
ui-col-account = Konts
ui-col-queued = Rindā kopš
ui-col-status = Statuss
ui-outbox-title = Izsūtne
ui-outbox-status-waiting = Gaida
ui-outbox-status-not-sent = Nav nosūtīts: { $reason }
# This message is still queued, during the grace period before an agent’s send.
ui-outbox-status-agent = MI aģenta ziņojums rindā; sūtīšana ne agrāk kā plkst. { $time }
ui-outbox-delete-ask = Vai dzēst šo ziņojumu, to nenosūtot?
ui-open-link = Atvērt saiti
ui-edit-link = Rediģēt saiti...
ui-remove-link = Noņemt saiti
ui-insert-attachment = Ievietot pielikumu
ui-insert-picture = Ievietot attēlu
ui-filter-all = Visi faili
ui-filter-pictures = Attēli
ui-filter-messages = Pasta ziņojumi
ui-save-attachment-as = Saglabāt pielikumu kā
ui-not-sent = Neizdevās nosūtīt ziņojumu.
ui-attachment-forgotten = Jūs uzrakstījāt „{ $word }”, bet neviens fails nav pievienots. Vai tomēr nosūtīt ziņojumu?
ui-send-anyway = Tomēr nosūtīt
ui-go-back = Atgriezties
ui-not-saved = Neizdevās saglabāt ziņojumu.
ui-saving-draft = Saglabā mapē „Melnraksti”...
ui-compose-saved-at = Saglabāts mapē „Melnraksti” plkst. { $time }
ui-compose-restored = Ziņojums atjaunots pēc negaidītas Inbox Classic aizvēršanās
ui-compose-not-saved = Neizdevās saglabāt mapē „Melnraksti”: { $reason }
ui-save-changes-ask = Vai saglabāt šī ziņojuma izmaiņas mapē „Melnraksti”?
ui-new-message-title = Jauns ziņojums
ui-link-invalid = Ierakstiet tīmekļa adresi (https://...) vai e-pasta saiti (mailto:...).
ui-link-address = Adrese:
ui-hyperlink = Hipersaite
ui-hyperlink-intro = Adrese, uz kuru ved atlasītais teksts.
ui-edit-hyperlink = Rediģēt hipersaiti
ui-edit-hyperlink-intro = Saites mērķa adrese. Izdzēsiet adresi, lai noņemtu saiti, saglabājot tekstu.
ui-not-a-picture = Neizdevās ievietot attēlu. Izvēlieties PNG, JPEG, GIF vai WebP failu, kas nav lielāks par 10 MB.
ui-format-color = Fonta krāsa
ui-format-numbers = Numurēts saraksts
ui-format-bullets = Aizzīmēts saraksts
ui-format-outdent = Samazināt atkāpi
ui-format-indent = Palielināt atkāpi
ui-format-left = Līdzināt pa kreisi
ui-format-center = Centrēt
ui-format-right = Līdzināt pa labi
ui-format-line = Ievietot horizontālu līniju
ui-tb-send = Sūtīt
ui-tb-save = Saglabāt
ui-tb-attach = Pievienot
ui-tb-sign = Parakstīt
ui-tb-encrypt = Šifrēt
ui-field-keys = Atslēgas:
ui-field-from = No:
ui-field-to = Kam:
ui-field-cc = Kopija:
ui-field-bcc = Diskrētā kopija:
ui-field-subject = Temats:
ui-field-attach = Pielikumi:
ui-signature = Paraksta teksts
ui-signature-hint = Šo tekstu pievieno jaunajiem ziņojumiem, atbildēm un pārsūtītajiem ziņojumiem, ko sūtāt no šī konta.
ui-signature-not-saved = Neizdevās saglabāt paraksta tekstu.
ui-all-inboxes = Visas iesūtnes
ui-all-sent = Visi nosūtītie
ui-all-drafts = Visi melnraksti
ui-flagged-folder = Ar karodziņu
ui-all-folders = Visas mapes
ui-the-account = konts
ui-folder-name = Mapes nosaukums:
ui-find-hint = Meklēt ziņojumus
ui-find-tip = Meklē ziņojumu tematos un tekstā, sūtītāju un adresātu vārdos un adresēs, kā arī pielikumu nosaukumos.
ui-clear-search = Notīrīt meklēšanu
ui-no-match = Neviens ziņojums neatbilst „{ $words }”.
ui-no-match-all = Visās mapēs meklē ziņojumu tematos un tekstā, sūtītāju un adresātu vārdos un adresēs, kā arī pielikumu nosaukumos. Pārbaudiet pareizrakstību vai ievadiet mazāk vārdu.
ui-no-match-in = Meklēšanas vieta: „{ $folder }”. Meklē ziņojumu tematos un tekstā, sūtītāju un adresātu vārdos un adresēs, kā arī pielikumu nosaukumos. Pārbaudiet pareizrakstību vai ievadiet mazāk vārdu.
ui-no-items = Šajā skatā nav ziņojumu.
ui-choose-folder = Izvēlieties mapi, lai redzētu tās ziņojumus.
ui-unsubscribe = Atteikties no abonēšanas
ui-open-in-calendar = Atvērt kalendārā
ui-pictures-blocked = Daži attēli ir bloķēti, lai sūtītājam būtu grūtāk izsekot, kad lasāt ziņojumu.
ui-not-shown = Neizdevās parādīt ziņojumu.
ui-attachment-not-read = Neizdevās nolasīt pielikumu.
ui-attachment-not-saved = Neizdevās saglabāt pielikumu.
ui-not-downloaded = Ziņojums vēl nav lejupielādēts.
ui-leave-list = Vai atteikties no šī adresātu saraksta abonēšanas?
ui-leave-one-click = Inbox Classic nosūtīs atteikšanās pieprasījumu vietnei „{ $target }”. Tīmekļa lapa netiks atvērta un e-pasta ziņojums netiks nosūtīts.
ui-leave-mail = Inbox Classic sagatavos ziņojumu ar pieprasījumu atteikties no abonēšanas. Saņēmējs: { $target }. Nosūtiet šo ziņojumu, lai iesniegtu pieprasījumu.
ui-leave-web = Adresātu saraksta atteikšanās lapa tiks atvērta jūsu pārlūkprogrammā ({ $target }).
ui-unsubscribing = Nosūta atteikšanās pieprasījumu vietnei „{ $target }”...
ui-cannot-unsubscribe = Šajā ziņojumā nav iespējas atteikties no abonēšanas.
ui-unsubscribed = Atteikšanās pieprasījums pieņemts.
ui-not-unsubscribed = Neizdevās atteikties no abonēšanas: { $reason }
ui-list-bar = Šis ziņojums ir no adresātu saraksta ({ $domain }).
ui-list-bar-plain = Šis ziņojums ir no adresātu saraksta.
ui-list-bar-asked = Jūs pieprasījāt atteikties no šī saraksta abonēšanas { $date }.
ui-list-bar-came-after = Jūs pieprasījāt atteikšanos { $date }, bet šis ziņojums pienāca vairāk nekā divas dienas vēlāk.
ui-list-bar-opened = Jūs atvērāt šī saraksta atteikšanās lapu { $date }.
ui-list-bar-failed = Atteikšanās pieprasījums neizdevās: { $reason }
ui-unsubscribe-ask = Atteikties…
ui-unsubscribe-again = Atteikties vēlreiz…
ui-event-span = { $start } līdz { $end }
ui-event-floating = { $when } (laika josla nav noteikta)
ui-invitation = Uzaicinājums: { $title }
ui-invitation-updated = Atjaunināts uzaicinājums: { $title }
ui-invitation-canceled = Atcelts: { $title }
ui-invitation-answer = Atbilde uz uzaicinājumu: { $title }
ui-no-title = (bez nosaukuma)
ui-organizer = Organizators: { $name }
ui-invitation-not-read = Neizdevās nolasīt uzaicinājumu.
ui-no-calendar = Neizdevās atvērt uzaicinājumu kalendāra lietotnē. Pārbaudiet, vai datorā ir lietotne .ics failu atvēršanai.
ui-messages-not-changed = Neizdevās mainīt ziņojumus.
ui-new-folder-in-selected = Jaunā mape tiks izveidota atlasītajā mapē.
ui-new-folder-at-top = Jaunā mape tiks izveidota konta augšējā līmenī.
ui-folder-not-created = Neizdevās izveidot mapi.
ui-folder-not-renamed = Neizdevās pārdēvēt mapi.
ui-folder-not-deleted = Neizdevās izdzēst mapi.
ui-rename-folder-intro = Ievadiet jaunu nosaukumu mapei „{ $folder }”.
ui-properties-of = { $subject }: rekvizīti
ui-internet-headers = Šī ziņojuma galvenes:
ui-properties-general = Vispārīgi
ui-properties-details = Detalizēti
ui-properties-source-button = Ziņojuma pirmko&ds...
# the Message Inspector (Message > Advanced > Inspect Message, and View > Message Source): its tabs, the two views of
# its Structure tab, and the buttons of the strip under them that tells about the selected part
ui-inspector-structure = Struktūra
ui-inspector-headers = Galvenes
ui-inspector-source = Pirmkods
ui-inspector-outline = Koks
ui-inspector-wire = No servera
# shows the names of the BODYSTRUCTURE's fields in Wire (not part of what the server sent)
ui-inspector-hints = Lauku nosaukumi
ui-inspector-copy-bodystructure = Kopēt BODYSTRUCTURE
ui-inspector-raw = Neapstrādāts
ui-inspector-decoded = Dekodēts
ui-inspector-save-part = Saglabāt daļu kā…
ui-inspector-copy = Kopēt
ui-inspector-copied = Nokopēts
ui-inspector-parts = Daļas
ui-inspector-content = Atlasītās daļas saturs
ui-save-messages-in = Izvēlieties mapi ziņojumu saglabāšanai
ui-save-message-as = Saglabāt ziņojumu kā
ui-import-choose-folder = Vispirms izvēlieties mapi, kurā importēt ziņojumus.
ui-add-account-title = Pievienot pasta kontu
ui-accounts-title = Konti
ui-security-none = Nav (nešifrēts)
ui-field-required = Aizpildiet lauku „{ $field }”.
ui-email-invalid = E-pasta adrese nav derīga.
ui-ports-invalid = Portu numuriem jābūt skaitļiem no 1 līdz 65535.
ui-looking-up = Meklē domēna „{ $domain }” iestatījumus...
ui-found-none = Ievadiet konta datus, ko norādījis jūsu e-pasta pakalpojumu sniedzējs.
ui-found-change = Mainiet šos iestatījumus, ja jūsu pakalpojumu sniedzējs ir norādījis citus.
ui-found-guess = Šai adresei iestatījumi netika atrasti. Ieteiktie serveru nosaukumi ir tikai minējumi. Salīdziniet tos ar pakalpojumu sniedzēja norādījumiem.
ui-found-mx = Inbox Classic atpazina jūsu e-pasta pakalpojumu sniedzēju un ievadīja tā serveru iestatījumus.
ui-found-srv = Šie iestatījumi tika atrasti jūsu domēna DNS ierakstos.
ui-found-autodiscover = Šie iestatījumi atrasti, izmantojot Microsoft Autodiscover (Exchange).
ui-found-other = Šai adresei tika atrasti šie iestatījumi.
ui-app-password-needed = Pakalpojuma sniedzējs: { $provider }. Ja konts atbalsta lietotņu paroles, izveidojiet tādu konta drošības iestatījumos un ierakstiet to nākamās veidlapas laukā Parole. Pretējā gadījumā pierakstieties pārlūkā, ja tas ir pieejams.
ui-app-password-open = Vai pārlūkprogrammā atvērt norādījumus, ko sniedz { $provider }?
ui-plain-warning = Bez šifrēšanas ikviens, kas pārtver jūsu tīkla datplūsmu, var izlasīt jūsu paroli un ziņojumus. Turpiniet tikai tad, ja savienojums ir aizsargāts citā veidā. Lokāls tīkls pats par sevi nenodrošina šifrēšanu.
ui-continue-ask = Vai turpināt?
ui-add-sign-in-app = Pievienot pierakstīšanās lietotni...
ui-turned-off = Iespēja „{ $name }” šajā datorā ir izslēgta.
ui-off-here = Šajā datorā izslēgta.
ui-why = Kāpēc?
ui-more-sign-in = Citas pierakstīšanās iespējas...
ui-other-account = Lai pievienotu citu e-pasta kontu, ievadiet savu e-pasta adresi un vārdu, ko redzēs adresāti. Pēc tam tiks meklēti servera iestatījumi.
ui-field-account-name = Konta nosaukums:
ui-field-name = Parādāmais vārds:
ui-field-email = E-pasta adrese:
ui-field-user = Lietotājvārds:
ui-field-password = Parole:
ui-field-imap-host = Ienākošā pasta (IMAP) serveris:
ui-field-imap-port = IMAP ports:
ui-field-imap-security = IMAP drošība:
ui-field-smtp-host = Izejošā pasta (SMTP) serveris:
ui-field-smtp-port = SMTP ports:
ui-field-smtp-security = SMTP drošība:
ui-field-other-addresses = Citas adreses, no kurām sūtāt:
ui-sign-in-not-started = Neizdevās sākt pierakstīšanos pārlūkprogrammā.
ui-sign-in-in-browser = Atvērtajā pārlūkprogrammas logā pabeidziet pierakstīšanos: { $account }. Pēc tam atgriezieties šeit.
ui-sign-in-failed = Neizdevās pierakstīties: { $reason }
ui-account-not-saved = Neizdevās saglabāt kontu.
ui-start-intro = Lai pievienotu Gmail, Google Workspace, Outlook.com vai Microsoft 365 kontu, pierakstieties Google vai Microsoft vietnē. Paroli ievadīsiet tur; Inbox Classic to nesaņems.
ui-start-intro-apps = Pierakstieties pārlūkprogrammā, izmantojot kādu no savām pierakstīšanās lietotnēm (izvēle „Citas pierakstīšanās iespējas”), vai pievienojiet e-pasta kontu, tālāk ievadot savu vārdu un adresi.
ui-use-app-password = Izmantot lietotnes paroli
ui-the-provider = pakalpojumu sniedzējs
ui-provider-intro = Pierakstieties kontā „{ $email }” vietnē, ko pārvalda { $provider }. Inbox Classic nesaņem jūsu paroli. Ja kontā ir atļautas lietotņu paroles e-pastam, varat izmantot paroli, kas izveidota konta drošības iestatījumos. Outlook.com un Microsoft 365 kontiem šeit jāizmanto pierakstīšanās pārlūkprogrammā.
ui-provider-intro-apps = Pierakstieties kontā „{ $email }” vietnē, ko pārvalda { $provider }. Izmantojiet kādu no savām pierakstīšanās lietotnēm (izvēle „Citas pierakstīšanās iespējas”). Ja kontā ir atļautas lietotņu paroles e-pastam, varat izmantot paroli, kas izveidota konta drošības iestatījumos. Outlook.com un Microsoft 365 kontiem šeit jāizmanto pierakstīšanās pārlūkprogrammā.
ui-finish = Pabeigt
ui-logon = Pierakstīšanās
ui-enter-password = Ievadiet konta „{ $account }” paroli.
ui-signs-in-with = Pierakstīšanās lietotne: { $app }. Pierakstīšanās notiek pārlūkprogrammā, un konts izmanto šīs lietotnes serverus.
ui-keep-password = Atstājiet paroles lauku tukšu, lai saglabātu pašreizējo paroli.
ui-remove-account = Noņemt kontu
ui-remove-account-ask = Vai noņemt šo kontu no Inbox Classic? Tiks dzēsti tā ziņojumi šajā datorā un saglabātie pierakstīšanās dati. Ziņojumi serverī paliks, taču ziņojumi, kas glabājas tikai šajā datorā, tiks zaudēti.
ui-col-email = E-pasta adrese
ui-col-incoming = Ienākošā pasta serveris
ui-type-email = Ierakstiet savu e-pasta adresi, vards@example.com.
ui-ai-agent = MI aģents
ui-ai-agent-access = MI aģenta piekļuve
ui-ai-agents = MI aģenti
ui-program-path = Programma: { $path }
ui-it-may = Atļautās darbības:
ui-accounts-it-may-use = Atļautie konti:
ui-send-message-ask = Vai nosūtīt ziņojumu?
ui-col-name = Nosaukums
ui-never = Nekad
ui-connect-agent = Pievienot MI aģentu
ui-connect-agent-intro = Pievienojiet šīs rindas sava aģenta MCP serveru iestatījumiem (Claude Desktop: Settings > Developer > Edit Config):
ui-col-program = Programma
ui-col-may = Atļaujas
ui-col-last-used = Pēdējā lietošana
ui-col-when = Kad
ui-col-what = Darbība
ui-sign-in-app = Pierakstīšanās lietotne
ui-sign-in-apps = Pierakstīšanās lietotnes
ui-add-sign-in-app-title = Pievienot pierakstīšanās lietotni
ui-preset-app-name = Pierakstīšanās lietotne: { $provider }
ui-issuer-not-checked = izdevēju nevar pārbaudīt
ui-checking-issuer = Pārbauda izdevēju: { $issuer }...
ui-issuer-unusable = Izdevēju nevar izmantot: { $reason }
ui-issuer-usable = Izdevēju var izmantot.
ui-sign-in-app-not-saved = Neizdevās saglabāt pierakstīšanās lietotni: { $reason }
ui-check = &Pārbaudīt
ui-fill-in-for = Izmantot iestatījumus:
ui-app-name = Nosaukums:
ui-issuer = Izdevējs:
ui-client-id = Klienta ID:
ui-client-secret = Klienta noslēpums:
ui-scopes = Atļaujas (scopes):
ui-imap-server = IMAP serveris:
ui-smtp-server = SMTP serveris:
ui-redirect-uri = Novirzīšanas URI:
ui-sign-in-app-intro = Pierakstīšanās lietotne ir OAuth klients, ko reģistrējat pie sava pakalpojumu sniedzēja, lai pierakstītos pārlūkprogrammā. Izvēlieties pakalpojumu sniedzēju, lai ievadītu tā iestatījumus, pēc tam pievienojiet klienta ID un klienta noslēpumu, ja pakalpojumu sniedzējs to ir izsniedzis.
ui-remove-secret = Noņemt saglabāto klienta noslēpumu. Lai to aizstātu, ievadiet jaunu.
ui-register-it = Reģistrējiet lietotni pie sava pakalpojumu sniedzēja
ui-built-in-note = Lietotne „{ $name }” ir iebūvēta Inbox Classic. Varat mainīt tikai to, vai tā tiek piedāvāta jauniem kontiem.
ui-client-with-secret = Klienta ID: { $client }. Klienta noslēpums ir saglabāts.
ui-client-public = Publisks klients bez noslēpuma. Klienta ID: { $client }.
ui-no-accounts = Nav kontu
ui-remove-sign-in-app = Noņemt pierakstīšanās lietotni
ui-remove-sign-in-app-ask = Vai noņemt pierakstīšanās lietotni „{ $name }” un tās saglabāto klienta noslēpumu?
ui-sign-in-app-not-removed = Neizdevās noņemt pierakstīšanās lietotni. { $reason }
ui-sign-in-apps-intro = Pierakstīšanās lietotnes ļauj kontiem pierakstīties pārlūkprogrammā. Lietotne, kas nav atzīmēta, netiek piedāvāta jauniem kontiem; konti, kas to jau izmanto, turpina darboties.
ui-col-issuer = Izdevējs
ui-col-used-by = Izmanto
ui-options-system-default = Sistēmas valoda ({ $language })
ui-settings-general = Vispārīgi
ui-settings-reading = Lasīšana
ui-settings-new-mail = Jauni ziņojumi
ui-settings-sending = Sūtīšana
ui-settings-default-apps = Noklusējuma lietotnes
ui-settings-message-list = Ziņojumu saraksts
ui-settings-messages = Ziņojumi
ui-settings-encryption = Šifrēšana
ui-settings-language = Valoda
ui-settings-label = { $label }:
ui-apply = &Lietot
ui-settings-sync = Sinhronizācija
ui-sync-note = Uzturiet kontus, atslēgas, adrešu grāmatu, kārtulas un iestatījumus vienādus visos datoros, izmantojot jums piederošu mapi vai krātuvi. Pirms dati atstāj šo datoru, viss tiek šifrēts ar jūsu sinhronizācijas paroles frāzi.
ui-sync-place = Sinhronizācijas vieta:
ui-sync-status = Statuss:
ui-sync-set-up = Iestatīt &sinhronizāciju…
ui-sync-now = Sinhronizēt &tūlīt
ui-sync-computers = &Datori…
ui-sync-history = &Vēsture…
ui-sync-turn-off = I&zslēgt sinhronizāciju…
ui-sync-what = Ko sinhronizēt
ui-sync-what-note = Paroles, pierakstīšanās datus un privātās atslēgas pārsūta tikai šifrētā veidā. Neiekļaujiet datus, kam jāpaliek tikai šajā datorā.
ui-sync-accounts = &Konti
ui-sync-passwords = &Paroles
ui-sync-sign-ins = Pierakstīšanās dati: &Google, Microsoft un lietotnes
ui-sync-sign-in-apps = Pierakstīšanās lietot&nes
ui-sync-app-secrets = Pierakstīšanās lietotņu klientu n&oslēpumi
ui-sync-contacts = Adr&ešu grāmata
ui-sync-keys = &Atslēgas
ui-sync-private-keys = &Jūsu privātās atslēgas
ui-sync-rules = Kā&rtulas
ui-sync-trusted = Uzti&camie sūtītāji
ui-sync-settings = &Iestatījumi
ui-sync-preferences = Izkārtojums &un skats
ui-sync-everything = Viss
ui-sync-some-left-out = Daļa nav iekļauta
ui-sync-where = Kur to glabāt
ui-sync-folder = Mape
ui-sync-folder-note = Dropbox, OneDrive, iCloud Drive, Google Drive, Nextcloud vai Syncthing to kopē uz jūsu citiem datoriem.
ui-sync-bucket = Ar S3 saderīga krātuve
ui-sync-bucket-note = Amazon S3, Cloudflare R2, Backblaze B2, MinIO vai cita krātuve, kas darbojas kā S3.
ui-sync-folder-label = &Mape:
ui-sync-folder-none = Vēl nav izvēlēta
ui-sync-choose-folder = &Izvēlēties…
ui-sync-choose-folder-title = Izvēlieties mapi, caur kuru sinhronizēt
ui-sync-endpoint = &Galapunkts:
ui-sync-region = &Reģions:
ui-sync-bucket-name = &Konteiners:
ui-sync-prefix = M&ape konteinerā:
ui-sync-access-key = Piekļuves atslēgas I&D:
ui-sync-secret-key = Slepenā &piekļuves atslēga:
ui-sync-next = &Tālāk
ui-sync-join-title = Pievienoties sinhronizācijai
ui-sync-join-note = Šajā vietā jau ir sinhronizēti dati. Ievadiet sinhronizācijas paroles frāzi, ko izvēlējāties pirmajā datorā.
ui-sync-start-title = Sākt sinhronizāciju
ui-sync-start-note = Izvēlieties sinhronizācijas paroles frāzi. Tā būs jāievada vienreiz katrā datorā, ko pievienosiet. Glabājiet to drošā vietā: bez tās neviens cits dators nevarēs pievienoties.
ui-sync-name = Šī &datora nosaukums:
ui-sync-merge-note = Šī datora dati tiek apvienoti ar sinhronizētajiem datiem. Atbilstošie kontu un kontaktpersonu ieraksti tiek apvienoti.
ui-sync-turn-on = Ie&slēgt sinhronizāciju
ui-sync-on = Sinhronizācija ir ieslēgta.
ui-sync-turn-off-ask = Vai izslēgt sinhronizāciju šajā datorā? Viss paliek, kā ir, gan šeit, gan jūsu citos datoros. Šis dators vienkārši pārtrauc sinhronizāciju.
ui-sync-turn-off-button = Izslēgt
ui-sync-computers-title = Datori
ui-sync-computers-note = Šie datori izmanto vienu sinhronizācijas vietu. Noņemiet datoru, ko vairs neizmantojat, lai pārtrauktu tā sinhronizāciju. Tā sinhronizētie dati tiek saglabāti.
ui-sync-this-computer = Šis dators
ui-sync-seen = Pēdējā sinhronizācija: { $when }
ui-sync-remove-ask = Vai noņemt datoru „{ $name }” no sinhronizācijas? Tas pārtrauks sinhronizāciju nākamajā mēģinājumā. Lai to atkal sinhronizētu, vēlreiz iestatiet sinhronizāciju tajā datorā.
ui-sync-loading = Notiek lasīšana…
ui-sync-history-title = Vēsture
ui-sync-history-note = Ja dažādos datoros veiktās izmaiņas ir pretrunā, sinhronizācija patur vienu versiju. Aizstātās vērtības redzamas šeit; atjaunojiet tās, lai atkal izmantotu. Paroles, pierakstīšanās dati un privātās atslēgas šajā vēsturē netiek glabāti.
ui-sync-history-empty = Neviena izmaiņa nav aizstāta.
ui-sync-history-row = Avots: { $source }, { $when }
ui-sync-restore = &Atjaunot
ui-sync-restore-points = Atjaunošanas punkti
ui-sync-restore-points-note = Atjaunošanas punkti saglabā lietotnes iestatījumus, pirms sinhronizācija no šī datora noņem ierakstus. Atveriet punktu, lai izvēlētos, ko atjaunot.
ui-sync-restore-points-empty = Vēl nav neviena.
ui-sync-open-point = A&tvērt…
# Set Up Sync on Windows: back from its second step to the first, as a wizard's Back button
win-sync-back = A&tpakaļ
ui-language-label = &Valoda:
ui-restart-note = Restartējiet Inbox Classic, lai mainītu valodu.
ui-restart-ask = Pēc restartēšanas Inbox Classic būs šajā valodā: { $language }. Restartēt tūlīt?
ui-notify-new-mail = &Paziņot par jauniem ziņojumiem
ui-new-folder-title = Jauna mape
ui-rename-folder-title = Pārdēvēt mapi
ui-delete-folder-question = Vai dzēst mapi „{ $folder }” ar tās ziņojumiem un tajā esošajām mapēm? Tā tiks izdzēsta arī serverī.
ui-properties = R&ekvizīti
ui-account-sync = Sūtīt un saņe&mt
ui-account-properties = &Rekvizīti...
ui-account-properties-of = &Konta rekvizīti...
ui-account-move-up = Pārvietot &augšup
ui-account-move-down = Pārvietot l&ejup
ui-menu-open = &Atvērt
ui-menu-flag = &Karodziņš
ui-menu-view-source = Skatīt p&irmkodu
# Context menu: the same action as cmd-unsubscribe, with its own access key.
ui-menu-unsubscribe = &Atteikties no saraksta...
ui-save-attachments = Saglabāt pielikumus
ui-attachment-open = Atvērt
ui-attachment-save-as = Saglabāt kā...
ui-attachment-save-all = Saglabāt visus...
ui-attachment-show-in-message = Rādīt ziņojumā
ui-attachments-strip = Pielikumi
ui-attachment-note-title = Šī faila atvēršana
ui-attachment-program-tip = Šeit nevar atvērt šāda veida failus, jo tie var palaist programmas. Lai failu atvērtu paši, vispirms to saglabājiet.
ui-clear-flag = &Noņemt karodziņu
ui-button-move = &Pārvietot
ui-button-copy = &Kopēt
ui-find-folder = Meklēt mapi
ui-new-folder-in = Jaunā mape tiks izveidota mapē „{ $folder }”.
ui-outbox-send-all = &Sūtīt visus tagad
ui-yes = Jā
ui-no = Nē
ui-try-again = Mēģināt vēlreiz
ui-remove = Noņem&t
ui-signature-of = Paraksta teksts: { $account }
ui-sign-in-with = Pierakstīties ar { $provider }
ui-sign-in-in-browser-yours = Pierakstieties savā kontā atvērtajā pārlūkprogrammas logā, pēc tam atgriezieties šeit.
ui-browser-sign-in-server = { $server } (pierakstīšanās pārlūkprogrammā)
ui-dont-allow = Neatļaut
ui-allow = &Atļaut
ui-dont-send = Nesūtīt
ui-dont-unsubscribe = Neatteikties
ui-edit-first = &Vispirms rediģēt
ui-new-address = Jauna adrese
ui-turn-away = A&traidīt
ui-clear-agent-log = Vai notīrīt aģentu darbību vēsturi?
ui-clear-agent-log-detail = Tas neatsauks aģentu veiktās izmaiņas.
ui-let-agents-connect = Ļa&ut MI aģentiem pieslēgties Inbox Classic
ui-change-button = Mainīt…
ui-undo-button = Atsaukt
# Tools > AI Agents: takes back everything the selected program did in a span the user picks
ui-undo-since-button = Atsaukt kopš…
ui-undo-since-span = Atsaukt šīs programmas darbības:
ui-take-back = Atsaukt
ui-rules-title = Ziņojumu kārtulas
ui-rules-intro = Kamēr Inbox Classic darbojas, jaunajiem ziņojumiem mapē „Iesūtne” tiek piemērotas kārtulas. Ziņojumam atbilstošās kārtulas tiek izpildītas pēc kārtas. Ja kāda kārtula pārvieto ziņojumu ārpus šīs mapes, pārējās kārtulas tam vairs netiek piemērotas.
ui-rules-none = Vēl nav kārtulu. Noklikšķiniet uz pogas „Jauna”, lai izveidotu kārtulu.
ui-rule-new = &Jauna...
ui-rule-edit = &Rediģēt...
ui-rule-delete-button = &Dzēst
ui-rule-title = Ziņojumu kārtula
ui-rule-name = Nosaukums:
ui-rule-account = Konts:
ui-rule-all-accounts = Visi konti
ui-rule-query = Meklēšanas kritēriji:
ui-rule-query-hint = Izmantojiet meklēšanas vārdus, piemēram, from:ann@example.com, subject:rēķins vai list:news.example.com, tāpat kā meklēšanas lodziņā.
ui-rule-count = { $count ->
    [zero] Pašlaik šiem kritērijiem atbilst { $count } ziņojumu mapē „Iesūtne”.
    [one] Pašlaik šiem kritērijiem atbilst { $count } ziņojums mapē „Iesūtne”.
   *[other] Pašlaik šiem kritērijiem atbilst { $count } ziņojumi mapē „Iesūtne”.
}
ui-rule-show = &Rādīt
ui-rule-actions = Darbības:
ui-rule-move = &Pārvietot uz:
ui-rule-mark-read = Atzīmēt kā &lasītu
ui-rule-flag = Atzīmēt ar &karodziņu
ui-rule-archive = &Arhivēt
ui-rule-junk = Pārvietot uz mapi „&Nevēlamais e-pasts”
ui-rule-delete = &Dzēst
ui-rule-quiet = Nerādīt pa&ziņojumu
ui-rule-apply-now = Piemērot arī ziņojumiem, kas jau ir mapē „&Iesūtne”
ui-rule-delete-ask = Vai dzēst kārtulu „{ $name }”?
ui-create-rule = Izveidot kārtulu...
ui-rules-applied = { $count ->
    [one] Jūsu kārtulas apstrādāja { $count } ziņojumu
   *[other] Jūsu kārtulas apstrādāja { $count } ziņojumus
}
ui-col-rule-matches = Kritēriji
ui-clear-button = &Notīrīt
ui-how-to-connect = Kā pievienot aģentu…
ui-agent-programs = Programmas, kuru aģenti ir lūguši piekļuvi jūsu pastam
ui-what-agents-did = Aģentu darbības
ui-restart-now = &Restartēt tagad
ui-restart-later = &Vēlāk

## The Address Book (Tools > Address Book), Contact and Group Properties, Select Recipients

ui-tb-new-contact = Jauna kontaktpersona
ui-tb-new-group = Jauna grupa
ui-tb-properties = Rekvizīti
ui-tb-write-to = Rakstīt
ui-menu-new-contact = Jauna &kontaktpersona...
ui-menu-new-group = Jauna &grupa...
ui-menu-write-to = &Rakstīt
ui-menu-delete = &Dzēst
ui-book-find-hint = Ierakstiet vārdu vai e-pasta adresi
ui-book-all-contacts = Visas kontaktpersonas
ui-col-phone = Tālrunis
ui-book-empty = Adrešu grāmata ir tukša. Noklikšķiniet uz pogas „Jauna kontaktpersona” vai importējiet kontaktpersonas no vCard vai CSV faila.
ui-book-no-match = Neviena kontaktpersona neatbilst „{ $words }”.
ui-book-delete-ask = { $count ->
    [1] Vai dzēst šo kontaktpersonu no adrešu grāmatas?
    [one] Vai dzēst { $count } kontaktpersonu no adrešu grāmatas?
   *[other] Vai dzēst { $count } kontaktpersonas no adrešu grāmatas?
}
ui-group-delete-ask = Vai dzēst grupu „{ $name }”? Tajā esošās personas paliek adrešu grāmatā.
ui-book-no-address = Kontaktpersonai „{ $name }” nav e-pasta adreses.
ui-new-contact-title = Jauna kontaktpersona
ui-contact-title = { $name }: rekvizīti
ui-contact-first = Vārds:
ui-contact-last = Uzvārds:
ui-contact-display = Parādāmais vārds:
ui-contact-nickname = Iesauka:
ui-contact-company = Uzņēmums:
ui-contact-addresses = E-pasta adreses:
ui-contact-address-hint = Ierakstiet e-pasta adresi
ui-contact-add = &Pievienot
ui-contact-set-default = Iestatīt par &noklusējuma adresi
ui-contact-default = { $address } (noklusējuma adrese)
ui-contact-phones = Tālruņa numuri:
ui-phone-home = Mājas
ui-phone-work = Darba
ui-phone-mobile = Mobilais
ui-phone-other = Cits
ui-contact-notes = Piezīmes:
ui-contact-name-needed = Ierakstiet kontaktpersonas vārdu vai e-pasta adresi.
ui-contact-address-invalid = „{ $address }” nav derīga e-pasta adrese.
ui-contact-not-saved = Neizdevās saglabāt kontaktpersonu: { $reason }
ui-new-group-title = Jauna grupa
ui-group-title = { $name }: rekvizīti
ui-group-name = Grupas nosaukums:
ui-group-members = Dalībnieki:
ui-group-select-members = &Atlasīt dalībniekus...
ui-group-new-member = Pievienot e-pasta adresi, kuras nav adrešu grāmatā:
ui-group-name-needed = Ierakstiet grupas nosaukumu.
ui-group-not-saved = Neizdevās saglabāt grupu: { $reason }
ui-group-members-count = { $count ->
    [zero] { $count } dalībnieku
    [one] { $count } dalībnieks
   *[other] { $count } dalībnieki
}
ui-select-recipients = Atlasīt adresātus
ui-select-members = Atlasīt grupas dalībniekus
ui-pick-intro = Ierakstiet vārdu vai atlasiet to sarakstā:
ui-pick-recipients = Ziņojuma adresāti:
ui-pick-members = Grupas dalībnieki:
ui-pick-to = &Kam →
ui-pick-cc = K&opija →
ui-pick-bcc = &Diskrētā kopija →
ui-pick-add = &Pievienot →
ui-pick-tip = Izvēlēties adresātus no adrešu grāmatas
ui-filter-address-books = Adrešu grāmatas (vCard, CSV)
ui-filter-vcard = vCard faili
ui-book-export-name = Adrešu grāmata
ui-book-imported = { $added ->
    [one] Inbox Classic pievienoja { $added } kontaktpersonu.
   *[other] Inbox Classic pievienoja { $added } kontaktpersonas.
} { $skipped ->
    [one] Izlaida { $skipped } kontaktpersonu, kas jau ir adrešu grāmatā.
   *[other] Izlaida { $skipped } kontaktpersonas, kas jau ir adrešu grāmatā.
}
ui-book-not-imported = Neizdevās importēt adrešu grāmatu: { $reason }
ui-book-exported = { $count ->
    [one] Inbox Classic saglabāja { $count } kontaktpersonu failā „{ $file }”.
   *[other] Inbox Classic saglabāja { $count } kontaktpersonas failā „{ $file }”.
}
ui-book-not-exported = Neizdevās saglabāt adrešu grāmatu: { $reason }
ui-code-copied = Kods nokopēts
ui-codes-in-notifications = &Rādīt pierakstīšanās kodus paziņojumos par jauniem ziņojumiem
# review: new
ui-check-updates-automatically = Automātiski &meklēt atjauninājumus
ui-tool-unread-only = Nelasītie
ui-no-unread = Šeit nav nelasītu ziņojumu.
ui-pictures-always-sender = Vienmēr lejupielādēt attēlus no šī sūtītāja: { $sender }
ui-pictures-always-domain = Vienmēr lejupielādēt attēlus no visiem sūtītājiem šajā domēnā: { $domain }
ui-pictures-unconfirmed = Sūtītāja domēns ({ $domain }) nav apstiprināts, tāpēc attēli šajā ziņojumā netiek lejupielādēti automātiski.
ui-pictures-always-option = Lejupielādēt &attēlus visos ziņojumos
ui-pictures-always-warning = Tad sūtītāji var redzēt, kad jūs lasāt viņu ziņojumus.
ui-protection-details = &Detaļas...
ui-protection-details-title = Informācija par drošību
ui-download-heading = Lejupielāde
ui-download-ahead = Lejupielādēt &ziņojumus iepriekš:
ui-download-ahead-recent = Jaunākos ziņojumus, kas nav lielāki par 1 MB
ui-download-ahead-all = Visus ziņojumus
ui-download-ahead-never = Tikai atverot
ui-download-limit = &Krātuves ierobežojums kontam:
ui-send-delay = &Aizture pirms sūtīšanas:
ui-send-delay-note = Atpakaļskaitīšanas laikā sūtīšanu var atcelt ar Atsaukt. Šī iespēja beidzas līdz ar atpakaļskaitīšanu, pat ja ziņojums vēl gaida nosūtīšanu.
ui-settings-appearance = Gaišais un tumšais režīms
ui-appearance-label = &Izskats:
ui-appearance-system = Sistēmas noklusējums
ui-appearance-light = Gaišs
ui-appearance-dark = Tumšs
ui-dark-messages = Rādīt &ziņojumus uz tumša fona tumšajā režīmā
ui-preview-show = Rādīt &pielikumus ziņojumos
ui-preview-show-note = Pēc ziņojuma teksta rāda attēlus un PDF failu pirmās lappuses. Inbox Classic pati izveido šos priekšskatījumus, neizpildot failos esošos skriptus.
ui-preview-pdfs = Rādīt PDF &failus ziņojumos
ui-sending-in = Ziņojuma { $subject } sūtīšana pēc { $count ->
    [one] { $count } sekundes
   *[other] { $count } sekundēm
}
ui-send-undone = Ziņojums { $subject } netika nosūtīts. Tas ir atkal atvērts rediģēšanai.
ui-send-too-late = Ziņojuma { $subject } sūtīšanu vairs nevar atsaukt.
ui-outbox-status-undo = Sūtīšana ne agrāk kā plkst. { $time }
ui-download-note = Iepriekš lejupielādēti ziņojumi atveras ātrāk. Pārsniedzot ierobežojumu, var tikt dzēstas vecākās lejupielādēto ziņojumu kopijas. Atverot šādu ziņojumu, tas jālejupielādē no servera vēlreiz. Melnraksti un ziņojumi, kas atvērti kopš pēdējās Inbox Classic palaišanas, netiek dzēsti.
ui-attachment-downloading = Šī ziņojuma lejupielāde vēl nav pabeigta. Mēģiniet vēlreiz, kad lejupielāde būs pabeigta.
ui-trusted-senders-button = &Uzticamie sūtītāji...
ui-trusted-senders-title = Uzticamie sūtītāji
ui-trusted-senders-note = Attēli šo sūtītāju ziņojumos tiek lejupielādēti automātiski, ja pasta pakalpojuma sniedzējs apstiprina sūtītāja domēnu. Mapē „Nevēlamais e-pasts” un šifrētajās ziņojumu daļās attēlu ielāde joprojām jāatļauj atsevišķi.
ui-trusted-everyone-at = Visi sūtītāji šajā domēnā: { $domain }
ui-trusted-senders-empty = Vēl nav pievienots neviens uzticams sūtītājs.
ui-search-encrypted = M&eklēt šifrētos ziņojumos
ui-search-encrypted-note = Ja lejupielādētu vai atvērtu ziņojumu šajā datorā izdodas atšifrēt, var meklēt tā tekstā un sarakstā redzēt īsto tematu. Meklēšanas indekss nav šifrēts. MI aģenti atšifrētajā saturā nemeklē. Izslēdzot šo opciju, atšifrētais saturs tiek noņemts no indeksa.
ui-pgp-keyserver = &Meklēt atslēgas vietnē keys.openpgp.org
ui-pgp-keyserver-note = Meklējot atslēgu pēc e-pasta adreses, vispirms tiek vaicāts adreses domēnam. Ja atslēga nav atrasta, e-pasta adrese tiek nosūtīta uz keys.openpgp.org. Šajā vietnē var meklēt atslēgas arī pēc to pirkstu nospiedumiem.
ui-eml-default = Atvērt .&eml failus ar Inbox Classic
ui-eml-default-done = Inbox Classic tagad atver .eml failus.
ui-eml-default-failed = Neizdevās iestatīt Inbox Classic kā noklusējuma lietotni .eml failiem: { $reason }
ui-folders = Mapes
ui-sorted-by = Kārtots pēc: { $field }
ui-layout-label = &Izkārtojums:
ui-columns-note = Logs ir pietiekami plats kolonnu izkārtojumam. Citu izkārtojumu varat izvēlēties izvēlnē „Izkārtojums”.
ui-row-unread = Nelasīts
ui-row-flagged = Ar karodziņu
ui-row-attachments = Ir pielikumi
ui-row-encrypted = Šifrēts
ui-row-signed = Parakstīts
ui-row-messages = { $count ->
    [zero] { $count } ziņojumu
    [one] { $count } ziņojums
   *[other] { $count } ziņojumi
}
ui-list-pictures = &Rādīt sūtītāju attēlus ziņojumu sarakstā
ui-list-pictures-note = Kolonnu izkārtojumā rāda zīmolu logotipus vai adrešu grāmatas attēlus, ja pasta pakalpojumu sniedzējs ir apstiprinājis sūtītāja domēnu. Ja attēla nav, rāda iniciāļus. Lejupielādētos logotipus saglabā un izmanto arī citos ziņojumos; vajadzības gadījumā tos atjaunina.
ui-card-picture = Attēls:
ui-card-picture-choose = &Izvēlēties...
ui-picture-not-picture = Neizdevās nolasīt attēlu. Izvēlieties derīgu PNG vai JPEG failu.
ui-picture-too-large = Šis attēls ir pārāk liels. Izvēlieties attēlu, kas nav lielāks par 10 MB un kura platums un augstums nepārsniedz 8000 pikseļu.

## Encryption keys (Tools > Encryption Keys, Account Properties > Security, a contact's key)
ui-keys-title = Šifrēšanas atslēgas
ui-keys-intro = Ar savām atslēgām varat parakstīt ziņojumus un atšifrēt jums sūtītos šifrētos ziņojumus. Ar kontaktpersonu atslēgām varat pārbaudīt viņu parakstus un šifrēt viņiem sūtāmos ziņojumus.
ui-keys-empty = Vēl nav atslēgu. Noklikšķiniet uz pogas „Jauna atslēga”, lai izveidotu savu atslēgu, vai uz „Importēt”, lai pievienotu jau esošu atslēgu.
ui-keys-col-name = Vārds
ui-keys-col-address = Adrese
ui-keys-col-kind = Veids
ui-keys-col-status = Statuss
ui-keys-kind-own = Jūsu atslēga
ui-keys-kind-contact = Kontaktpersona
ui-keys-status-verified = { $status }, piederība apstiprināta
ui-keys-new = &Jauna atslēga...
ui-keys-import = &Importēt...
ui-keys-export = &Eksportēt...
ui-keys-backup = &Dublēt...
ui-keys-verify = Pār&baudīt...
ui-keys-new-title = Jauna atslēga
ui-keys-new-for = Izveidot atslēgu kontam:
ui-keys-new-make = &Izveidot atslēgu
ui-keys-no-account = Vispirms pievienojiet pasta kontu: atslēga tiek izveidota konta adresēm.
ui-keys-memory-only = Paroles tiek glabātas tikai atmiņā. Pēc Inbox Classic atkārtotas palaišanas tagad izveidotā vai importētā privātā atslēga vairs nebūs izmantojama.
ui-keys-backup-offer = Jūsu jaunā atslēga ir gatava. Vai saglabāt tās dublējumu tagad? Ja zaudēsiet datoru vai tā datus, atslēgu varēs atjaunot no dublējuma.
ui-keys-backup-now = &Saglabāt dublējumu...
ui-keys-later = &Vēlāk
ui-keys-backup-title = Dublēt atslēgu
ui-keys-backup-intro = Dublējumu aizsargā paroles frāze. Glabājiet failu un paroles frāzi dažādās drošās vietās: lai atgūtu atslēgu, vajadzēs abus.
ui-keys-passphrase = &Paroles frāze:
ui-keys-passphrase-again = &Ierakstiet vēlreiz:
ui-keys-passphrase-differ = Paroles frāzes nesakrīt.
ui-keys-passphrase-short = Izmantojiet paroles frāzi, kurā ir vismaz 8 rakstzīmes.
ui-keys-backup-saved = Dublējums saglabāts.
ui-keys-import-title = Importēt atslēgu
ui-keys-import-passphrase = Šo privāto atslēgu aizsargā paroles frāze. Ierakstiet to, lai importētu atslēgu:
ui-keys-file-filter = OpenPGP atslēgas
ui-keys-use-for = Vai izmantot šo atslēgu šādām adresēm: { $addresses }? Ar šo atslēgu varēsiet parakstīt no šīm adresēm sūtītos ziņojumus un atšifrēt ar to šifrētos ziņojumus.
ui-keys-use = &Izmantot
ui-keys-not-now = &Ne tagad
ui-keys-remove-own = Vai noņemt savu atslēgu { $fingerprint }? Bez tās vairs nevarēs atšifrēt ar šo atslēgu šifrētos ziņojumus, ja vien neatjaunosiet atslēgu no dublējuma.
ui-keys-remove-contact = Vai noņemt atslēgu „{ $name }”? Šo atslēgu vairs nevarēs izmantot parakstu pārbaudei vai ziņojumu šifrēšanai. Vajadzības gadījumā to varēs pievienot no jauna.
ui-key-properties-title = Atslēgas rekvizīti
ui-key-names = Vārdi:
ui-key-fingerprint = Pirkstu nospiedums:
ui-key-status = Statuss:
ui-key-created = Izveidota:
ui-key-expires = Derīga līdz:
ui-key-never = Bez termiņa
ui-key-algorithm = Algoritms:
ui-key-source = Avots:
ui-key-addresses = Adreses:
ui-key-address-verified = { $address } (atslēgas piederība apstiprināta)
ui-key-address-not-verified = { $address } (atslēgas piederība nav apstiprināta)
ui-verify-title = Pārbaudīt atslēgu
ui-verify-intro = Atslēga: { $name }. Klātienē vai pa tālruni palūdziet otrai personai nolasīt savas atslēgas pirkstu nospiedumu no savas lietotnes. Nesalīdziniet to ar e-pastā atsūtītu nospiedumu: tas, kurš var aizstāt atslēgu, var aizstāt arī atsūtīto nospiedumu.
ui-verify-fingerprint = Jūsu rīcībā esošās atslēgas pirkstu nospiedums:
ui-verify-marks = { $count ->
    [0] Šai atslēgai nav e-pasta adrešu, tāpēc tai nevar saglabāt piederības apstiprinājumu.
    [1] Ja pirkstu nospiedumi sakrīt, atslēgas piederība šai personai tiks apstiprināta norādītajai adresei. Adrese: { $addresses }. Ja adrese nepieder šai personai, noklikšķiniet uz pogas „Atšķiras”.
   *[other] Ja pirkstu nospiedumi sakrīt, atslēgas piederība šai personai tiks apstiprināta norādītajām adresēm. Adreses: { $addresses }. Ja kaut viena adrese nepieder šai personai, noklikšķiniet uz pogas „Atšķiras”.
}
ui-verify-match = &Sakrīt
ui-verify-differ = &Atšķiras
ui-verify-differs = Atslēga „{ $name }” nesakrīt ar otras personas atslēgu. Noņemiet to un lūdziet šai personai atsūtīt savu atslēgu vēlreiz.
ui-verify-unmark = Atcelt piederības apstipri&nājumu
ui-account-security = Drošība
ui-account-security-intro = Ar atslēgu jūsu ziņojumus var parakstīt, un cilvēki var jums sūtīt šifrētu pastu.
ui-account-key = &Atslēga šim kontam:
ui-account-key-none = Nav
ui-account-key-new = &Jauna atslēga...
ui-account-autocrypt = &Sūtīt manu publisko atslēgu kopā ar ziņojumiem (Autocrypt)
ui-contact-key = Šifrēšanas atslēgas:
ui-contact-key-use-new = Izmantot &jauno atslēgu
ui-contact-key-keep = Paturēt pašrei&zējo
ui-recipient-keys-title = Adresātu atslēgas
ui-recipient-col-recipient = Adresāts
ui-recipient-col-key = Atslēga
ui-recipient-find-key = &Meklēt atslēgu
ui-recipient-remove = &Noņemt no ziņojuma
ui-send-unencrypted = Sūtīt &bez šifrēšanas
ui-compose-make-key = &Izveidot atslēgu...
ui-compose-show-keys = Šifrēšanas a&tslēgas...
ui-compose-encrypt-off = &Izslēgt šifrēšanu
ui-compose-keep-encrypted = &Atstāt ieslēgtu
ui-setup-export-title = Eksportēt iestatījumus un kontus
ui-setup-import-title = Importēt iestatījumus un kontus
ui-setup-export-intro = Izvēlieties, ko pārnest uz citu datoru. Ziņojumi šajā failā netiek iekļauti. Citā datorā varēs lejupielādēt tikai tos ziņojumus, kas ir serverī.
ui-setup-use-passphrase = &Aizsargāt failu ar paroles frāzi
ui-setup-passphrase-note = Ja izmantojat paroles frāzi, fails tiek šifrēts. Tajā iekļauj arī pieejamās saglabātās paroles, citus pierakstīšanās datus un privātās atslēgas. Bez šīs aizsardzības citā datorā kontos būs jāpierakstās no jauna.
ui-setup-export-button = &Eksportēt...
ui-setup-file-filter = Inbox Classic iestatījumi un konti
ui-setup-ask-passphrase = Šo failu aizsargā paroles frāze. Ierakstiet to, lai redzētu, kas ir failā:
ui-setup-import-intro = Izvēlieties, ko importēt. Konti, kas jau ir šajā datorā, paliek nemainīti.
ui-setup-from = Fails saglabāts ar Inbox Classic { $version } ({ $date }).
ui-setup-import-button = &Importēt
ui-setup-done = Gatavs
ui-setup-first-run = Importēt iestatījumus un kontus no cita datora...
ui-first-run-other = Vai jau izmantojat Inbox Classic citā datorā? Pārnesiet uz šejieni tā kontus un iestatījumus.
ui-first-run-sync = Pievienoties sinhronizācijai…
ui-first-run-import = Importēt no faila…

ui-field-verifiers = Uzticēties sūtītāja pārbaudēm no:
ui-attachment-import-key = Importēt atslēgu...
ui-book-key-known = Ir šifrēšanas atslēga
ui-book-key-verified = Ir šifrēšanas atslēga ar apstiprinātu piederību
ui-keys-publish = Publi&cēt...
ui-keys-publish-ask = Vai publicēt jūsu publisko atslēgu serverī keys.openpgp.org, lai citi to varētu atrast? Atslēgas adreses: { $addresses }. Katra adrese pirms iekļaušanas sarakstā jāapstiprina ar saiti, kas nosūtīta uz šo adresi.
ui-keys-publish-now = Publicēt
ui-keys-paste = Importēt no &starpliktuves
ui-keys-paste-none = Starpliktuvē nav OpenPGP atslēgas.
ui-contact-find-key = &Meklēt atslēgu
ui-reactions-label = Reakcijas:
ui-reaction-open-email = Atvērt reakcijas e-pasta ziņojumu
ui-reaction-show-as-email = Rādīt kā e-pasta ziņojumu
ui-reaction-when = Reakcija: { $when }

cmd-sign-in-again = Pierak&stīties vēlreiz...
