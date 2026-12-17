# Lietuvių. Juodraštis, laukia gimtakalbio peržiūros (žr. core/locales/GLOSSARY.md).

## The menus

menu-file = &Failas
menu-edit = &Taisa
menu-view = &Rodinys
menu-tools = Įra&nkiai
menu-message = &Laiškas
menu-help = Ž&inynas
menu-layout = &Išdėstymas
menu-sort-by = &Rikiuoti pagal
menu-text-size = &Teksto dydis
menu-folder = &Aplankas
menu-advanced = Išplėstinės &funkcijos
menu-insert = Įt&erpti

## The commands of the menus, the toolbar and the tray (core/commands.toml)

cmd-new-account = &Nauja paskyra...
cmd-exit = &Išeiti
cmd-sync = Siųsti ir &gauti visose paskyrose
cmd-mark-read = &Žymėti kaip skaitytą
cmd-mark-unread = Žymėti kaip &neskaitytą
cmd-pictures = Atsisiųsti &paveikslėlius
cmd-about = &Apie Inbox Classic
cmd-new-mail = &Naujas laiškas
cmd-reply = &Atsakyti siuntėjui
cmd-reply-all = Atsakyti &visiems
cmd-forward = Persi&ųsti
cmd-help = &Turinys
cmd-delete = Panaikin&ti laišką
cmd-move = Perk&elti į aplanką...
cmd-flag = Žymėti vėliavėl&e
cmd-new-folder = &Naujas aplankas...
cmd-rename-folder = &Pervardyti aplanką...
cmd-delete-folder = Panaikin&ti aplanką
cmd-empty-folder = &Išvalyti aplanką
ui-empty-button = Išvalyti
cmd-accounts = &Paskyros...
cmd-find = &Ieškoti laiško
cmd-save-as = Įrašyti &kaip...
cmd-print = &Spausdinti...
cmd-print-conversation = Spausdinti p&okalbį...
cmd-import = Importuoti &laiškus...
cmd-outbox = &Siunčiami laiškai...
cmd-properties = &Ypatybės
cmd-mark-all-read = Žymėti &visus kaip skaitytus
cmd-junk = Žymėti kaip nepa&geidaujamą
cmd-not-junk = Žymėti &kaip pageidaujamą
cmd-archive = A&rchyvuoti
cmd-watch-conversation = Ste&bėti pokalbį
cmd-ignore-conversation = &Ignoruoti pokalbį
cmd-next-message = &Kitas laiškas
cmd-previous-message = A&nkstesnis laiškas
cmd-next-unread = Kitas ne&skaitytas laiškas
cmd-go-to-folder = &Eiti į aplanką...
cmd-find-in-message = Ieškoti šiame &laiške...
ui-go-to-prompt = Eiti į aplanką:
ui-find-in-message-hint = Ieškoti šiame laiške
ui-find-not-found = „{ $words }“ šiame laiške nėra
cmd-next-in-conversation = Kitas laiškas pokalby&je
cmd-previous-in-conversation = Ankstesnis laiškas pokal&byje
cmd-open-all-messages = Ati&daryti visus laiškus
cmd-fold-all-messages = Suskleisti visus lai&škus
ui-group-by-conversation = &Grupuoti laiškus pagal pokalbius
ui-conversation-order = Pokalbio laiškų tvar&ka:
ui-conversation-oldest-first = Seniausi pirmiau
ui-conversation-newest-first = Naujausi pirmiau
ui-thread-count = { $new ->
    [0] ({ $count })
    [one] ({ $count }, { $new } naujas)
    [few] ({ $count }, { $new } nauji)
   *[other] ({ $count }, { $new } naujų)
}
ui-conversation-to = kam: { $people }
ui-conversation-draft = Juodraštis
ui-conversation-downloading = Atsisiunčiama…
ui-conversation-you = Aš
ui-conversation-messages = { $count ->
    [one] { $count } laiškas
    [few] { $count } laiškai
   *[other] { $count } laiškų
}
ui-conversation-unread = { $count ->
    [one] { $count } neskaitytas
    [few] { $count } neskaityti
   *[other] { $count } neskaitytų
}
ui-conversation-found-in = Rasta aplanke „{ $folder }“
ui-conversation-hidden = { $count ->
    [one] Dar { $count } laiškas
    [few] Dar { $count } laiškai
   *[other] Dar { $count } laiškų
}
ui-conversation-open-message = Išskleisti laišką
ui-conversation-fold-message = Suskleisti laišką
ui-conversation-show-details = Rodyti išsamią informaciją
ui-conversation-hide-details = Slėpti išsamią informaciją
ui-conversation-more = Daugiau
ui-conversation-edit = Redaguoti
ui-conversation-elsewhere = { $count ->
    [1] Šis pokalbis dar turi laišką kitame aplanke.
    [one] Šis pokalbis dar turi { $count } laišką kituose aplankuose.
    [few] Šis pokalbis dar turi { $count } laiškus kituose aplankuose.
   *[other] Šis pokalbis dar turi { $count } laiškų kituose aplankuose.
}
ui-conversation-this-folder = &Tik šis aplankas
ui-conversation-whole = &Visas pokalbis
cmd-folder-list = &Aplankų sąrašas
cmd-layout-automatic = &Automatinis
cmd-layout-classic = &Klasikinis
cmd-layout-columns = &Stulpeliai
cmd-sort-date = &Data
cmd-sort-from = &Siuntėjas
cmd-sort-subject = &Tema
cmd-sort-size = D&ydis
cmd-sort-ascending = Didėjimo tvar&ka
cmd-sort-descending = &Mažėjimo tvarka
cmd-text-size-largest = &Didžiausias
cmd-text-size-larger = Did&esnis
cmd-text-size-medium = &Vidutinis
cmd-text-size-smaller = &Mažesnis
cmd-text-size-smallest = Mažiau&sias
cmd-hide-ignored = Slėpti ign&oruojamus pokalbius
cmd-hide-read = Slėpti skait&ytus laiškus
cmd-notify = Pranešti apie &naujus laiškus
cmd-open = &Atidaryti Inbox Classic
cmd-default-app = N&ustatyti kaip numatytąją pašto programą...
cmd-view-source = &Laiško šaltinis
cmd-inspect-message = &Tirti laišką
cmd-copy-bodystructure = Kopijuoti &BODYSTRUCTURE
cmd-copy-message-location = Kopijuoti laiško &vietą
cmd-download-again = &Atsisiųsti laišką iš naujo
cmd-ai-agents = &DI agentai...
cmd-options = Pa&rinktys...
cmd-message-rules = Laiškų &taisyklės...
cmd-encryption-keys = Šifravimo ra&ktai...
cmd-create-rule-from-message = Kurti &taisyklę iš laiško...
cmd-unsubscribe = At&sisakyti sąrašo prenumeratos...
cmd-select-all = &Pažymėti viską
cmd-undo = &Atšaukti
cmd-copy = K&opijuoti į aplanką...
cmd-address-book = &Adresų knygelė...
cmd-add-sender-to-book = Įtraukti siuntėją į adresų knyge&lę
cmd-import-address-book = Importuoti a&dresų knygelę...
cmd-export-address-book = &Eksportuoti adresų knygelę...
cmd-export-setup = Eksportuoti nus&tatymus ir paskyras...
cmd-import-setup = Importuoti n&ustatymus ir paskyras...
cmd-compose-sign = Skaitmeniškai &pasirašyti
cmd-compose-encrypt = Ši&fruoti
cmd-attach-my-key = Pridėti savo &viešąjį raktą

## The tray icon's menu

tray-check = &Tikrinti, ar yra naujų laiškų
tray-no-accounts = Paskyrų dar nėra

## Words the windows of more than one platform share

ui-tb-create-mail = Naujas laiškas
ui-tb-reply = Atsakyti
ui-tb-reply-all = Atsakyti visiems
ui-tb-forward = Persiųsti
ui-tb-print = Spausdinti
ui-tb-delete = Naikinti
ui-tb-junk = Nepageidaujamas
ui-tb-not-junk = Pageidaujamas
ui-tb-archive = Archyvuoti
ui-tb-previous = Ankstesnis
ui-tb-next = Kitas
ui-previous-tip = Ankstesnis laiškas
ui-next-tip = Kitas laiškas
ui-tb-sync = Siųsti ir gauti
ui-tb-mark-read = Skaitytas
ui-tb-mark-unread = Neskaitytas
ui-still-running = Inbox Classic vis dar veikia
ui-no-subject = (be temos)
ui-quoted = „{ $subject }“
ui-newest-from = Naujausias laiškas: { $subject } (siuntėjas: { $sender })
ui-new-messages = { $count ->
    [one] { $count } naujas laiškas
    [few] { $count } nauji laiškai
   *[other] { $count } naujų laiškų
}
ui-outbox-waiting = { $count ->
    [one] { $count } laiškas aplanke „Siunčiami laiškai“
    [few] { $count } laiškai aplanke „Siunčiami laiškai“
   *[other] { $count } laiškų aplanke „Siunčiami laiškai“
}
ui-outbox-waits = Laiškas { $subject } laukia aplanke „Siunčiami laiškai“
ui-outbox-sending = Siunčiamas laiškas { $subject }...
ui-from-account = Paskyra: { $account }
ui-sign-in-refused = Prisijungimas prie paskyros { $account } atmestas arba seansas baigėsi.
ui-sign-in-again-ask = Prisijungti iš naujo naršyklėje?
ui-sign-in-again-failed = Nepavyko prisijungti iš naujo: { $reason }
ui-unknown-reason = nežinoma priežastis
ui-checking = Ieškoma naujų laiškų. Paskyra: { $account }...
ui-done = Atlikta
ui-sent-at = Laiškas { $subject } išsiųstas { $time }
ui-draft-saved = Laiškas įrašytas į aplanką „Juodraščiai“
ui-draft-not-saved = Laiškas neįrašytas į aplanką „Juodraščiai“: { $reason }
ui-about-core = Branduolys { $version }
ui-add-account-first = Pirmiausia pridėkite pašto paskyrą.
ui-add-account-first-link = Pirmiausia pridėkite pašto paskyrą, tada dar kartą spustelėkite el. pašto nuorodą.
ui-default-app-is = Inbox Classic yra numatytoji pašto programa. Spustelėjus el. pašto nuorodą, joje atveriamas naujo laiško langas.
ui-select-message-first = Pirmiausia pažymėkite laišką.
ui-store-not-opened = Nepavyko atidaryti pašto saugyklos.
ui-store-or-cert-not-opened = Nepavyko atidaryti pašto saugyklos arba sertifikato failo.
ui-help-title = Inbox Classic žinynas
ui-help-missing = Šioje programos Inbox Classic kopijoje nėra žinyno.
ui-ok = Gerai
ui-cancel = Atšaukti
ui-close = Uždaryti
ui-col-subject = Tema
ui-col-from = Nuo
ui-col-to = Kam
ui-col-received = Gauta
# the column of the glasses of a watched conversation (and the sign of an ignored one)
# a notification of new mail in a watched conversation, over who it is from
ui-watched-conversation = Stebimas pokalbis
ui-col-sent = Išsiųsta
ui-col-size = Dydis
ui-col-folder = Aplankas
ui-col-account = Paskyra
ui-col-queued = Įtraukimo laikas
ui-col-status = Būsena
ui-outbox-title = Siunčiami laiškai
ui-outbox-status-waiting = Laukia
ui-outbox-status-not-sent = Neišsiųsta: { $reason }
# This message is still queued, during the grace period before an agent’s send.
ui-outbox-status-agent = Į eilę įtraukė DI agentas; siuntimas nuo { $time }
ui-outbox-delete-ask = Panaikinti šį laišką jo neišsiuntus?
ui-open-link = Atidaryti nuorodą
ui-edit-link = Redaguoti nuorodą...
ui-remove-link = Pašalinti nuorodą
ui-insert-attachment = Įterpti priedą
ui-insert-picture = Įterpti paveikslėlį
ui-filter-all = Visi failai
ui-filter-pictures = Paveikslėliai
ui-filter-messages = El. laiškai
ui-save-attachment-as = Įrašyti priedą kaip
ui-not-sent = Laiško išsiųsti nepavyko.
ui-attachment-forgotten = Parašėte „{ $word }“, bet joks failas nepridėtas. Vis tiek siųsti laišką?
ui-send-anyway = Vis tiek siųsti
ui-go-back = Grįžti
ui-not-saved = Laiško įrašyti nepavyko.
ui-saving-draft = Įrašoma į aplanką „Juodraščiai“...
ui-compose-saved-at = Įrašyta į aplanką „Juodraščiai“ { $time }
ui-compose-restored = Laiškas atkurtas po netikėto programos užsidarymo
ui-compose-not-saved = Neįrašyta į aplanką „Juodraščiai“: { $reason }
ui-save-changes-ask = Ar įrašyti šio laiško pakeitimus į aplanką „Juodraščiai“?
ui-new-message-title = Naujas laiškas
ui-link-invalid = Įveskite žiniatinklio adresą (https://...) arba el. pašto nuorodą (mailto:...).
ui-link-address = Adresas:
ui-hyperlink = Hipersaitas
ui-hyperlink-intro = Adresas, į kurį veda pažymėtas tekstas.
ui-edit-hyperlink = Redaguoti hipersaitą
ui-edit-hyperlink-intro = Nuorodos paskirties adresas. Ištrinkite adresą, kad pašalintumėte nuorodą ir paliktumėte tekstą.
ui-not-a-picture = Nepavyko įterpti paveikslėlio. Pasirinkite ne didesnį kaip 10 MB PNG, JPEG, GIF arba WebP failą.
ui-format-color = Šrifto spalva
ui-format-numbers = Numeruotas sąrašas
ui-format-bullets = Sąrašas su ženkleliais
ui-format-outdent = Mažinti įtrauką
ui-format-indent = Didinti įtrauką
ui-format-left = Lygiuoti kairėje
ui-format-center = Centruoti
ui-format-right = Lygiuoti dešinėje
ui-format-line = Įterpti horizontalią liniją
ui-tb-send = Siųsti
ui-tb-save = Įrašyti
ui-tb-attach = Pridėti
ui-tb-sign = Pasirašyti
ui-tb-encrypt = Šifruoti
ui-field-keys = Raktai:
ui-field-from = Nuo:
ui-field-to = Kam:
ui-field-cc = Kopija:
ui-field-bcc = Slapta kopija:
ui-field-subject = Tema:
ui-field-attach = Priedai:
ui-signature = Parašo tekstas
ui-signature-hint = Įterpiamas į šios paskyros naujus laiškus, atsakymus ir persiunčiamus laiškus.
ui-signature-not-saved = Nepavyko įrašyti parašo teksto.
ui-all-inboxes = Visi gauti laiškai
ui-all-sent = Visi išsiųsti
ui-all-drafts = Visi juodraščiai
ui-flagged-folder = Su vėliavėle
ui-all-folders = Visi aplankai
ui-the-account = paskyra
ui-folder-name = Aplanko pavadinimas:
ui-find-hint = Ieškoti laiškų
ui-find-tip = Ieško laiškų temose ir tekste, siuntėjų bei gavėjų varduose ir adresuose, taip pat priedų pavadinimuose.
ui-clear-search = Išvalyti paiešką
ui-no-match = Nėra laiškų, atitinkančių „{ $words }“.
ui-no-match-all = Visuose aplankuose ieškoma laiškų temose ir tekste, siuntėjų bei gavėjų varduose ir adresuose, taip pat priedų pavadinimuose. Patikrinkite rašybą arba įveskite mažiau žodžių.
ui-no-match-in = Paieškos vieta: „{ $folder }“. Ieškoma laiškų temose ir tekste, siuntėjų bei gavėjų varduose ir adresuose, taip pat priedų pavadinimuose. Patikrinkite rašybą arba įveskite mažiau žodžių.
ui-no-items = Šiame rodinyje nėra laiškų.
ui-choose-folder = Pasirinkite aplanką, kad pamatytumėte jo laiškus.
ui-unsubscribe = Atsisakyti prenumeratos
ui-open-in-calendar = Atidaryti kalendoriuje
ui-pictures-blocked = Kai kurie paveikslėliai užblokuoti, kad siuntėjui būtų sunkiau sekti, kada skaitote laišką.
ui-not-shown = Laiško parodyti nepavyko.
ui-attachment-not-read = Priedo perskaityti nepavyko.
ui-attachment-not-saved = Priedo įrašyti nepavyko.
ui-not-downloaded = Laiškas dar neatsisiųstas.
ui-leave-list = Atsisakyti šio adresatų sąrašo prenumeratos?
ui-leave-one-click = Inbox Classic išsiųs prašymą atsisakyti prenumeratos svetainei { $target }. Tinklalapis nebus atidarytas ir el. laiškas nebus siunčiamas.
ui-leave-mail = Inbox Classic paruoš laišką su prašymu atsisakyti prenumeratos. Gavėjas: { $target }. Išsiųskite laišką, kad pateiktumėte prašymą.
ui-leave-web = Adresatų sąrašo prenumeratos atsisakymo puslapis bus atidarytas jūsų naršyklėje ({ $target }).
ui-unsubscribing = Siunčiamas prašymas atsisakyti prenumeratos: { $target }...
ui-cannot-unsubscribe = Šiame laiške nėra galimybės atsisakyti prenumeratos.
ui-unsubscribed = Prašymas atsisakyti prenumeratos priimtas.
ui-not-unsubscribed = Nepavyko atsisakyti prenumeratos: { $reason }
ui-list-bar = Šis laiškas yra iš adresatų sąrašo ({ $domain }).
ui-list-bar-plain = Šis laiškas yra iš adresatų sąrašo.
ui-list-bar-asked = Paprašėte atsisakyti šio sąrašo prenumeratos { $date }.
ui-list-bar-came-after = Paprašėte atsisakyti prenumeratos { $date }, tačiau šis laiškas gautas daugiau nei po dviejų dienų.
ui-list-bar-opened = Šio sąrašo prenumeratos atsisakymo puslapį atidarėte { $date }.
ui-list-bar-failed = Nepavyko pateikti prašymo atsisakyti prenumeratos: { $reason }
ui-unsubscribe-ask = Atsisakyti prenumeratos…
ui-unsubscribe-again = Dar kartą atsisakyti…
ui-event-span = { $start } iki { $end }
ui-event-floating = { $when } (laiko juosta nenustatyta)
ui-invitation = Kvietimas: { $title }
ui-invitation-updated = Atnaujintas kvietimas: { $title }
ui-invitation-canceled = Atšaukta: { $title }
ui-invitation-answer = Atsakymas į kvietimą: { $title }
ui-no-title = (be pavadinimo)
ui-organizer = Organizatorius: { $name }
ui-invitation-not-read = Kvietimo perskaityti nepavyko.
ui-no-calendar = Nepavyko atidaryti kvietimo kalendoriaus programoje. Patikrinkite, ar kompiuteryje yra programa .ics failams atidaryti.
ui-messages-not-changed = Laiškų pakeisti nepavyko.
ui-new-folder-in-selected = Naujas aplankas bus sukurtas pažymėtame aplanke.
ui-new-folder-at-top = Naujas aplankas bus sukurtas paskyros viršutiniame lygmenyje.
ui-folder-not-created = Aplanko sukurti nepavyko.
ui-folder-not-renamed = Aplanko pervardyti nepavyko.
ui-folder-not-deleted = Aplanko panaikinti nepavyko.
ui-rename-folder-intro = Įveskite naują aplanko „{ $folder }“ pavadinimą.
ui-properties-of = Ypatybės: { $subject }
ui-internet-headers = Šio laiško antraštės:
ui-properties-general = Bendra
ui-properties-details = Išsami informacija
ui-properties-source-button = &Laiško šaltinis...
# the Message Inspector (Message > Advanced > Inspect Message, and View > Message Source): its tabs, the two views of
# its Structure tab, and the buttons of the strip under them that tells about the selected part
ui-inspector-structure = Struktūra
ui-inspector-headers = Antraštės
ui-inspector-source = Šaltinis
ui-inspector-outline = Medis
ui-inspector-wire = Iš serverio
# shows the names of the BODYSTRUCTURE's fields in Wire (not part of what the server sent)
ui-inspector-hints = Laukų pavadinimai
ui-inspector-copy-bodystructure = Kopijuoti BODYSTRUCTURE
ui-inspector-raw = Neapdorotas
ui-inspector-decoded = Iškoduotas
ui-inspector-save-part = Įrašyti dalį kaip…
ui-inspector-copy = Kopijuoti
ui-inspector-copied = Nukopijuota
ui-inspector-parts = Dalys
ui-inspector-content = Pasirinktos dalies turinys
ui-save-messages-in = Pasirinkti aplanką laiškams įrašyti
ui-save-message-as = Įrašyti laišką kaip
ui-import-choose-folder = Pirmiausia pasirinkite aplanką, į kurį importuoti laiškus.
ui-add-account-title = Pridėti pašto paskyrą
ui-accounts-title = Paskyros
ui-security-none = Nėra (nešifruota)
ui-field-required = Laukas „{ $field }“ privalomas.
ui-email-invalid = El. pašto adresas netinkamas.
ui-ports-invalid = Prievadų numeriai turi būti nuo 1 iki 65535.
ui-looking-up = Ieškoma domeno { $domain } nustatymų...
ui-found-none = Įveskite paskyros duomenis, kuriuos pateikė jūsų el. pašto paslaugų teikėjas.
ui-found-change = Pakeiskite šiuos nustatymus, jei paslaugų teikėjas pateikė kitokius.
ui-found-guess = Šiam adresui nustatymų nerasta. Siūlomi serverių adresai yra tik spėjimai. Patikrinkite juos pagal paslaugų teikėjo nurodymus.
ui-found-mx = Inbox Classic atpažino jūsų el. pašto paslaugų teikėją ir parinko jo serverių nustatymus.
ui-found-srv = Šie nustatymai rasti jūsų domeno DNS įrašuose.
ui-found-autodiscover = Šie nustatymai rasti naudojant Microsoft Autodiscover (Exchange).
ui-found-other = Šiam adresui rasti šie nustatymai.
ui-app-password-needed = Paslaugos teikėjas: { $provider }. Jei paskyra palaiko programų slaptažodžius, sukurkite tokį slaptažodį jos saugumo nuostatose ir kitame lange įveskite jį į lauką „Slaptažodis“. Kitu atveju prisijunkite naršyklėje, jei ši galimybė prieinama.
ui-app-password-open = Atidaryti naršyklėje instrukcijas, kurias pateikia { $provider }?
ui-plain-warning = Be šifravimo bet kas, perimantis jūsų tinklo srautą, gali perskaityti jūsų slaptažodį ir laiškus. Tęskite tik jei ryšys apsaugotas kitu būdu; vien vietinis tinklas šifravimo nesuteikia.
ui-continue-ask = Tęsti?
ui-add-sign-in-app = Pridėti prisijungimo programą...
ui-turned-off = Šiame kompiuteryje parinktis „{ $name }“ išjungta.
ui-off-here = Šiame kompiuteryje išjungta.
ui-why = Kodėl?
ui-more-sign-in = Daugiau prisijungimo būdų...
ui-other-account = Norėdami pridėti kitą el. pašto paskyrą, įveskite savo el. pašto adresą ir vardą, kurį turi matyti gavėjai. Tada bus ieškoma serverio nustatymų.
ui-field-account-name = Paskyros pavadinimas:
ui-field-name = Rodomas vardas:
ui-field-email = El. pašto adresas:
ui-field-user = Naudotojo vardas:
ui-field-password = Slaptažodis:
ui-field-imap-host = Gaunamųjų laiškų (IMAP) serveris:
ui-field-imap-port = IMAP prievadas:
ui-field-imap-security = IMAP sauga:
ui-field-smtp-host = Siunčiamųjų laiškų (SMTP) serveris:
ui-field-smtp-port = SMTP prievadas:
ui-field-smtp-security = SMTP sauga:
ui-field-other-addresses = Kiti adresai, iš kurių siunčiate:
ui-sign-in-not-started = Nepavyko pradėti prisijungimo per naršyklę.
ui-sign-in-in-browser = Prisijunkite prie paskyros { $account } atsidariusiame naršyklės lange, tada grįžkite čia.
ui-sign-in-failed = Nepavyko prisijungti: { $reason }
ui-account-not-saved = Paskyros įrašyti nepavyko.
ui-start-intro = Gmail, Google Workspace, Outlook.com ir Microsoft 365 paskyras pridėkite prisijungę svetainėje, kurią valdo Google arba Microsoft. Slaptažodį įvesite ten; Inbox Classic jo negaus.
ui-start-intro-apps = Prisijunkite per naršyklę naudodami vieną iš savo prisijungimo programų (parinktis „Daugiau prisijungimo būdų“) arba toliau pridėkite el. pašto paskyrą, įvedę savo vardą ir el. pašto adresą.
ui-use-app-password = Naudoti programos slaptažodį
ui-the-provider = paslaugų teikėjas
ui-provider-intro = Prisijunkite prie paskyros { $email } svetainėje, kurią valdo { $provider }. Inbox Classic negaus jūsų slaptažodžio. Jei jūsų paskyroje leidžiama naudoti programos slaptažodį paštui, galite jį sukurti paskyros saugos nustatymuose. Prie Outlook.com ir Microsoft 365 paskyrų čia prisijungiama tik per naršyklę.
ui-provider-intro-apps = Prisijunkite prie paskyros { $email } svetainėje, kurią valdo { $provider }, naudodami vieną iš savo prisijungimo programų (parinktis „Daugiau prisijungimo būdų“). Jei jūsų paskyroje leidžiama naudoti programos slaptažodį paštui, galite jį sukurti paskyros saugos nustatymuose. Prie Outlook.com ir Microsoft 365 paskyrų čia prisijungiama tik per naršyklę.
ui-finish = Baigti
ui-logon = Prisijungimas
ui-enter-password = Įveskite paskyros { $account } slaptažodį.
ui-signs-in-with = Prisijungimo programa: { $app }. Prisijungiama naršyklėje, o paskyra naudoja šios programos serverius.
ui-keep-password = Palikite slaptažodžio lauką tuščią, kad liktų dabartinis slaptažodis.
ui-remove-account = Pašalinti paskyrą
ui-remove-account-ask = Pašalinti šią paskyrą iš Inbox Classic? Jos vietiniai laiškai ir įrašyti prisijungimo duomenys bus pašalinti. Serveryje esantys laiškai liks, tačiau tik šiame kompiuteryje laikomi laiškai bus prarasti.
ui-col-email = El. pašto adresas
ui-col-incoming = Gaunamųjų laiškų serveris
ui-type-email = Įveskite savo el. pašto adresą, vardas@example.com.
ui-ai-agent = DI agentas
ui-ai-agent-access = DI agento prieiga
ui-ai-agents = DI agentai
ui-program-path = Programa: { $path }
ui-it-may = Leidžiami veiksmai:
ui-accounts-it-may-use = Leidžiamos paskyros:
ui-send-message-ask = Siųsti laišką?
ui-col-name = Pavadinimas
ui-never = Niekada
ui-connect-agent = Prijungti DI agentą
ui-connect-agent-intro = Įtraukite šias eilutes į agento MCP serverių nustatymus (Claude Desktop: Settings > Developer > Edit Config):
ui-col-program = Programa
ui-col-may = Teisės
ui-col-last-used = Paskutinį kartą naudota
ui-col-when = Kada
ui-col-what = Veiksmas
ui-sign-in-app = Prisijungimo programa
ui-sign-in-apps = Prisijungimo programos
ui-add-sign-in-app-title = Pridėti prisijungimo programą
ui-preset-app-name = Prisijungimo programa: { $provider }
ui-issuer-not-checked = išdavėjo patikrinti negalima
ui-checking-issuer = Tikrinamas išdavėjas: { $issuer }...
ui-issuer-unusable = Išdavėjo naudoti negalima: { $reason }
ui-issuer-usable = Išdavėją galima naudoti.
ui-sign-in-app-not-saved = Prisijungimo programos įrašyti nepavyko: { $reason }
ui-check = &Tikrinti
ui-fill-in-for = Naudoti nustatymus:
ui-app-name = Pavadinimas:
ui-issuer = Išdavėjas:
ui-client-id = Kliento ID:
ui-client-secret = Kliento paslaptis:
ui-scopes = Teisės (scopes):
ui-imap-server = IMAP serveris:
ui-smtp-server = SMTP serveris:
ui-redirect-uri = Peradresavimo URI:
ui-sign-in-app-intro = Prisijungimo programa yra OAuth klientas, kurį užregistruojate pas savo paslaugų teikėją, kad galėtumėte prisijungti per naršyklę. Pasirinkite paslaugų teikėją, kad būtų užpildyti jo nustatymai, tada įveskite kliento ID ir kliento paslaptį, jei paslaugų teikėjas ją pateikė.
ui-remove-secret = Kliento paslaptis įrašyta. Įveskite naują, kad ją pakeistumėte, arba pašalinkite įrašytą paslaptį
ui-register-it = Užregistruokite programą pas savo paslaugų teikėją
ui-built-in-note = Programa { $name } yra įtaisyta į Inbox Classic. Galite pasirinkti tik tai, ar ji siūloma naujoms paskyroms.
ui-client-with-secret = Kliento ID: { $client }. Kliento paslaptis įrašyta.
ui-client-public = Viešasis klientas be paslapties. Kliento ID: { $client }.
ui-no-accounts = Paskyrų nėra
ui-remove-sign-in-app = Pašalinti prisijungimo programą
ui-remove-sign-in-app-ask = Pašalinti prisijungimo programą { $name } ir jos įrašytą kliento paslaptį?
ui-sign-in-app-not-removed = Prisijungimo programa nepašalinta. { $reason }
ui-sign-in-apps-intro = Prisijungimo programos leidžia paskyroms prisijungti per naršyklę. Nepažymėta programa naujoms paskyroms nesiūloma; ją jau naudojančios paskyros veikia toliau.
ui-col-issuer = Išdavėjas
ui-col-used-by = Naudoja
ui-options-system-default = Sistemos kalba ({ $language })
ui-settings-general = Bendra
ui-settings-reading = Skaitymas
ui-settings-new-mail = Nauji laiškai
ui-settings-sending = Siuntimas
ui-settings-default-apps = Numatytosios programos
ui-settings-message-list = Laiškų sąrašas
ui-settings-messages = Laiškai
ui-settings-encryption = Šifravimas
ui-settings-language = Kalba
ui-settings-label = { $label }:
ui-apply = &Taikyti
ui-settings-sync = Sinchronizavimas
ui-sync-note = Sinchronizuokite paskyras, raktus, adresų knygelę, taisykles ir nustatymus tarp savo kompiuterių per jums priklausantį aplanką ar saugyklą. Sinchronizuojami duomenys prieš išsiunčiant iš šio kompiuterio užšifruojami jūsų sinchronizavimo slaptafraze.
ui-sync-place = Sinchronizuojama per:
ui-sync-status = Būsena:
ui-sync-set-up = &Nustatyti sinchronizavimą…
ui-sync-now = &Sinchronizuoti dabar
ui-sync-computers = &Kompiuteriai…
ui-sync-history = &Istorija…
ui-sync-turn-off = Išj&ungti sinchronizavimą…
ui-sync-what = Ką sinchronizuoti
ui-sync-what-note = Slaptažodžiai, prisijungimo duomenys ir privatieji raktai perduodami tik užšifruoti. Praleiskite tai, kas turi likti tik šiame kompiuteryje.
ui-sync-accounts = &Paskyros
ui-sync-passwords = Sl&aptažodžiai
ui-sync-sign-ins = &Google, Microsoft ir prisijungimo programų prisijungimo duomenys
ui-sync-sign-in-apps = Prisijungimo pr&ogramos
ui-sync-app-secrets = Prisijungimo programų paslapt&ys
ui-sync-contacts = A&dresų knygelė
ui-sync-keys = &Raktai
ui-sync-private-keys = Jūsų pri&vatieji raktai
ui-sync-rules = Taisyk&lės
ui-sync-trusted = Patikimi siuntė&jai
ui-sync-settings = Nustaty&mai
ui-sync-preferences = Išdėstymas ir vai&zdas
ui-sync-everything = Viskas
ui-sync-some-left-out = Kai kas praleista
ui-sync-where = Kur laikyti duomenis
ui-sync-folder = Aplankas
ui-sync-folder-note = Dropbox, OneDrive, iCloud Drive, Google Drive, Nextcloud arba Syncthing jį nukopijuoja į kitus jūsų kompiuterius.
ui-sync-bucket = Su S3 suderinama saugykla
ui-sync-bucket-note = Amazon S3, Cloudflare R2, Backblaze B2, MinIO ar kita saugykla, veikianti kaip S3.
ui-sync-folder-label = Aplan&kas:
ui-sync-folder-none = Dar nepasirinktas
ui-sync-choose-folder = P&asirinkti…
ui-sync-choose-folder-title = Pasirinkite sinchronizavimo aplanką
ui-sync-endpoint = &Galinis taškas:
ui-sync-region = &Regionas:
ui-sync-bucket-name = Talp&ykla:
ui-sync-prefix = Aplankas talpykl&oje:
ui-sync-access-key = &Prieigos rakto ID:
ui-sync-secret-key = &Slaptasis prieigos raktas:
ui-sync-next = &Toliau
ui-sync-join-title = Prisijungti prie sinchronizavimo
ui-sync-join-note = Šioje vietoje jau yra sinchronizuotų duomenų. Įveskite sinchronizavimo slaptafrazę, kurią pasirinkote pirmajame kompiuteryje.
ui-sync-start-title = Pradėti sinchronizavimą
ui-sync-start-note = Pasirinkite sinchronizavimo slaptafrazę. Ją įvesite po vieną kartą kiekviename pridedamame kompiuteryje. Laikykite ją saugioje vietoje: be jos joks kitas kompiuteris negalės prisijungti.
ui-sync-name = Šio kompiuterio pavadi&nimas:
ui-sync-merge-note = Šio kompiuterio duomenys sujungiami su sinchronizuotais duomenimis. Sutampantys paskyrų ir kontaktų įrašai sujungiami į vieną.
ui-sync-turn-on = Įj&ungti sinchronizavimą
ui-sync-on = Sinchronizavimas įjungtas.
ui-sync-turn-off-ask = Išjungti sinchronizavimą šiame kompiuteryje? Viskas liks kaip yra, čia ir kituose jūsų kompiuteriuose. Šis kompiuteris tiesiog nebesisinchronizuos.
ui-sync-turn-off-button = Išjungti
ui-sync-computers-title = Kompiuteriai
ui-sync-computers-note = Kompiuteriai, sinchronizuojami per šią vietą. Pašalinkite nebenaudojamą kompiuterį, kad jis nustotų sinchronizuotis. Jo sinchronizuoti duomenys lieka.
ui-sync-this-computer = Šis kompiuteris
ui-sync-seen = Paskutinį kartą sinchronizuota: { $when }
ui-sync-remove-ask = Pašalinti kompiuterį „{ $name }“ iš sinchronizavimo? Jis nustos sinchronizuotis, kai kitą kartą bandys. Norėdami vėl jį sinchronizuoti, dar kartą nustatykite jame sinchronizavimą.
ui-sync-loading = Skaitoma…
ui-sync-history-title = Istorija
ui-sync-history-note = Kai pakeitimai prieštarauja vienas kitam, išlaikoma viena versija, o pakeistos reikšmės išsaugomos čia. Galite jas atkurti. Slaptažodžiai, prisijungimo duomenys ir privatieji raktai šioje istorijoje nesaugomi.
ui-sync-history-empty = Nė vienas pakeitimas nebuvo pakeistas kitu.
ui-sync-history-row = Šaltinis: { $source }, { $when }
ui-sync-restore = &Atkurti
ui-sync-restore-points = Atkūrimo taškai
ui-sync-restore-points-note = Prieš sinchronizavimui pašalinant duomenis šiame kompiuteryje, išsaugoma atsarginė sąrankos kopija. Atidarykite atkūrimo tašką ir pasirinkite, ką atkurti.
ui-sync-restore-points-empty = Dar nėra.
ui-sync-open-point = Atida&ryti…
# Set Up Sync on Windows: back from its second step to the first, as a wizard's Back button
win-sync-back = A&tgal
ui-language-label = &Kalba:
ui-restart-note = Paleiskite Inbox Classic iš naujo, kad pasikeistų kalba.
ui-restart-ask = Pasirinkta kalba: { $language }. Ji įsigalios paleidus Inbox Classic iš naujo. Paleisti iš naujo dabar?
ui-notify-new-mail = &Pranešti, kai gaunami nauji laiškai
ui-new-folder-title = Naujas aplankas
ui-rename-folder-title = Pervardyti aplanką
ui-delete-folder-question = Panaikinti aplanką „{ $folder }“ su jo laiškais ir jame esančiais aplankais? Jis bus panaikintas ir serveryje.
ui-properties = &Ypatybės
ui-account-sync = Siųsti ir &gauti
ui-account-properties = &Ypatybės...
ui-account-properties-of = Paskyros &ypatybės...
ui-account-move-up = Perkelti &aukštyn
ui-account-move-down = Perkelti ž&emyn
ui-menu-open = Ati&daryti
ui-menu-flag = V&ėliavėlė
ui-menu-view-source = Rodyti &šaltinį
# Context menu: the same action as cmd-unsubscribe, with its own access key.
ui-menu-unsubscribe = Atsisa&kyti sąrašo prenumeratos...
ui-save-attachments = Įrašyti priedus
ui-attachment-open = Atidaryti
ui-attachment-save-as = Įrašyti kaip...
ui-attachment-save-all = Įrašyti visus...
ui-attachment-show-in-message = Rodyti laiške
ui-attachments-strip = Priedai
ui-attachment-note-title = Šio failo atidarymas
ui-attachment-program-tip = Šio tipo failų atidarymas čia išjungtas, nes jie gali paleisti programas. Jei norite atidaryti failą patys, pirmiausia jį įrašykite.
ui-clear-flag = &Nuimti vėliavėlę
ui-button-move = &Perkelti
ui-button-copy = &Kopijuoti
ui-find-folder = Ieškoti aplanko
ui-new-folder-in = Naujas aplankas bus sukurtas aplanke „{ $folder }“.
ui-outbox-send-all = &Siųsti visus dabar
ui-yes = Taip
ui-no = Ne
ui-try-again = Bandyti dar kartą
ui-remove = Pa&šalinti
ui-signature-of = Parašo tekstas: { $account }
ui-sign-in-with = Prisijungti naudojant { $provider }
ui-sign-in-in-browser-yours = Prisijunkite prie savo paskyros atsidariusiame naršyklės lange, tada grįžkite čia.
ui-browser-sign-in-server = { $server } (prisijungimas naršyklėje)
ui-dont-allow = Neleisti
ui-allow = &Leisti
ui-dont-send = Nesiųsti
ui-dont-unsubscribe = Neatsisakyti prenumeratos
ui-edit-first = &Pirmiausia redaguoti
ui-new-address = Naujas adresas
ui-turn-away = &Atmesti
ui-clear-agent-log = Išvalyti agentų veiklos istoriją?
ui-clear-agent-log-detail = Agentų atlikti pakeitimai nebus atšaukti.
ui-let-agents-connect = &Leisti DI agentams jungtis prie Inbox Classic
ui-change-button = Keisti…
ui-undo-button = Atšaukti
# Tools > AI Agents: takes back everything the selected program did in a span the user picks
ui-undo-since-button = Atšaukti pakeitimus…
ui-undo-since-span = Atšaukti šios programos pakeitimus:
ui-take-back = Atšaukti pakeitimus
ui-rules-title = Laiškų taisyklės
ui-rules-intro = Kol Inbox Classic veikia, taisyklės taikomos naujiems laiškams aplanke „Gauti laiškai“. Laišką atitinkančios taisyklės vykdomos iš eilės. Jei taisyklė perkelia laišką iš šio aplanko, kitos taisyklės jam nebetaikomos.
ui-rules-none = Taisyklių dar nėra. Norėdami sukurti taisyklę, spustelėkite mygtuką „Nauja“.
ui-rule-new = &Nauja...
ui-rule-edit = &Keisti...
ui-rule-delete-button = &Panaikinti
ui-rule-title = Laiškų taisyklė
ui-rule-name = Pavadinimas:
ui-rule-account = Paskyra:
ui-rule-all-accounts = Visos paskyros
ui-rule-query = Paieškos kriterijai:
ui-rule-query-hint = Naudokite paieškos žodžius, pavyzdžiui, from:ann@example.com, subject:sąskaita arba list:news.example.com, kaip ir paieškos laukelyje.
ui-rule-count = { $count ->
    [one] Šiuos kriterijus dabar atitinka { $count } laiškas aplanke „Gauti laiškai“.
    [few] Šiuos kriterijus dabar atitinka { $count } laiškai aplanke „Gauti laiškai“.
   *[other] Šiuos kriterijus dabar atitinka { $count } laiškų aplanke „Gauti laiškai“.
}
ui-rule-show = &Rodyti
ui-rule-actions = Veiksmai:
ui-rule-move = &Perkelti į:
ui-rule-mark-read = Žymėti kaip &skaitytą
ui-rule-flag = Žymėti &vėliavėle
ui-rule-archive = &Archyvuoti
ui-rule-junk = Perkelti į aplanką „&Nepageidaujami laiškai“
ui-rule-delete = Panaikin&ti
ui-rule-quiet = Nepranešti &man apie jį
ui-rule-apply-now = Taip pat taikyti laiškams, jau esantiems aplanke „&Gauti laiškai“
ui-rule-delete-ask = Panaikinti taisyklę „{ $name }“?
ui-create-rule = Kurti taisyklę...
ui-rules-applied = { $count ->
    [one] Jūsų taisyklės apdorojo { $count } laišką
    [few] Jūsų taisyklės apdorojo { $count } laiškus
   *[other] Jūsų taisyklės apdorojo { $count } laiškų
}
ui-col-rule-matches = Kriterijai
ui-clear-button = &Išvalyti
ui-how-to-connect = Kaip prijungti agentą…
ui-agent-programs = Programos, kurių agentai paprašė prieigos prie jūsų pašto
ui-what-agents-did = Agentų veikla
ui-restart-now = &Paleisti iš naujo dabar
ui-restart-later = &Vėliau

## The Address Book (Tools > Address Book), Contact and Group Properties, Select Recipients

ui-tb-new-contact = Naujas kontaktas
ui-tb-new-group = Nauja grupė
ui-tb-properties = Ypatybės
ui-tb-write-to = Rašyti
ui-menu-new-contact = Naujas &kontaktas...
ui-menu-new-group = Nauja &grupė...
ui-menu-write-to = &Rašyti
ui-menu-delete = &Panaikinti
ui-book-find-hint = Įveskite vardą arba el. pašto adresą
ui-book-all-contacts = Visi kontaktai
ui-col-phone = Telefonas
ui-book-empty = Adresų knygelė tuščia. Spustelėkite mygtuką „Naujas kontaktas“ arba importuokite kontaktus iš vCard ar CSV failo.
ui-book-no-match = Nėra kontaktų, atitinkančių „{ $words }“.
ui-book-delete-ask = { $count ->
    [one] Panaikinti { $count } kontaktą iš adresų knygelės?
    [few] Panaikinti { $count } kontaktus iš adresų knygelės?
   *[other] Panaikinti { $count } kontaktų iš adresų knygelės?
}
ui-group-delete-ask = Panaikinti grupę „{ $name }“? Jos nariai lieka adresų knygelėje.
ui-book-no-address = El. pašto adresas nenurodytas: { $name }.
ui-new-contact-title = Naujas kontaktas
ui-contact-title = Ypatybės: { $name }
ui-contact-first = Vardas:
ui-contact-last = Pavardė:
ui-contact-display = Rodomas vardas:
ui-contact-nickname = Slapyvardis:
ui-contact-company = Įmonė:
ui-contact-addresses = El. pašto adresai:
ui-contact-address-hint = Įveskite el. pašto adresą
ui-contact-add = &Pridėti
ui-contact-set-default = Nustatyti kaip &numatytąjį
ui-contact-default = { $address } (numatytasis)
ui-contact-phones = Telefono numeriai:
ui-phone-home = Namų
ui-phone-work = Darbo
ui-phone-mobile = Mobilusis
ui-phone-other = Kitas
ui-contact-notes = Pastabos:
ui-contact-name-needed = Įveskite kontakto vardą arba el. pašto adresą.
ui-contact-address-invalid = „{ $address }“ nėra tinkamas el. pašto adresas.
ui-contact-not-saved = Kontakto įrašyti nepavyko: { $reason }
ui-new-group-title = Nauja grupė
ui-group-title = Ypatybės: { $name }
ui-group-name = Grupės pavadinimas:
ui-group-members = Nariai:
ui-group-select-members = Pa&sirinkti narius...
ui-group-new-member = Pridėti el. pašto adresą, kurio nėra adresų knygelėje:
ui-group-name-needed = Įveskite grupės pavadinimą.
ui-group-not-saved = Grupės įrašyti nepavyko: { $reason }
ui-group-members-count = { $count ->
    [one] { $count } narys
    [few] { $count } nariai
   *[other] { $count } narių
}
ui-select-recipients = Pasirinkti gavėjus
ui-select-members = Pasirinkti grupės narius
ui-pick-intro = Įveskite vardą arba pasirinkite jį iš sąrašo:
ui-pick-recipients = Laiško gavėjai:
ui-pick-members = Grupės nariai:
ui-pick-to = &Kam →
ui-pick-cc = K&opija →
ui-pick-bcc = &Slapta kopija →
ui-pick-add = &Pridėti →
ui-pick-tip = Pasirinkti gavėjus iš adresų knygelės
ui-filter-address-books = Adresų knygelės (vCard, CSV)
ui-filter-vcard = vCard failai
ui-book-export-name = Adresų knygelė
ui-book-imported = Pridėta: { $added ->
    [one] { $added } kontaktas
    [few] { $added } kontaktai
   *[other] { $added } kontaktų
}. Praleista, nes jau yra adresų knygelėje: { $skipped ->
    [one] { $skipped } kontaktas.
    [few] { $skipped } kontaktai.
   *[other] { $skipped } kontaktų.
}
ui-book-not-imported = Adresų knygelės importuoti nepavyko: { $reason }
ui-book-exported = { $count ->
    [one] Įrašytas { $count } kontaktas. Failas: { $file }.
    [few] Įrašyti { $count } kontaktai. Failas: { $file }.
   *[other] Įrašyta { $count } kontaktų. Failas: { $file }.
}
ui-book-not-exported = Adresų knygelės įrašyti nepavyko: { $reason }
ui-code-copied = Kodas nukopijuotas
ui-codes-in-notifications = &Rodyti prisijungimo kodus pranešimuose apie naujus laiškus
# review: new
ui-check-updates-automatically = Automatiškai ieškoti &naujinių
ui-tool-unread-only = Neskaityti
ui-no-unread = Čia neskaitytų laiškų nėra.
ui-pictures-always-sender = Visada atsisiųsti šio siuntėjo paveikslėlius: { $sender }
ui-pictures-always-domain = Visada atsisiųsti visų šio domeno siuntėjų paveikslėlius: { $domain }
ui-pictures-unconfirmed = Siuntėjo domeno ({ $domain }) patvirtinti nepavyko, todėl šio laiško paveikslėliai automatiškai neatsisiunčiami.
ui-pictures-always-option = &Atsisiųsti paveikslėlius visuose laiškuose
ui-pictures-always-warning = Atsisiunčiant paveikslėlius, siuntėjai gali sužinoti, kada atveriate jų laiškus.
ui-protection-details = &Išsamiau...
ui-protection-details-title = Saugos informacija
ui-download-heading = Atsisiuntimas
ui-download-ahead = &Atsisiųsti laiškus iš anksto:
ui-download-ahead-recent = Naujausius laiškus, ne didesnius kaip 1 MB
ui-download-ahead-all = Visus laiškus
ui-download-ahead-never = Tik atidarant
ui-download-limit = &Saugyklos riba kiekvienai paskyrai:
ui-send-delay = &Delsa prieš siunčiant:
ui-send-delay-note = Kol vyksta atgalinė siuntimo atskaita, laiško siuntimą galite atšaukti komanda „Atšaukti“.
ui-settings-appearance = Šviesusis ir tamsusis režimas
ui-appearance-label = &Išvaizda:
ui-appearance-system = Sistemos numatytoji
ui-appearance-light = Šviesi
ui-appearance-dark = Tamsi
ui-dark-messages = Rodyti &laiškus tamsiame fone tamsiuoju režimu
ui-preview-show = Rodyti prie&dus laiškuose
ui-preview-show-note = Po laiško tekstu rodomi paveikslėliai ir pirmieji PDF failų puslapiai. Inbox Classic parengia šias peržiūras nevykdydama failuose esančių scenarijų.
ui-preview-pdfs = Rodyti PDF &failus laiškuose
ui-sending-in = Laiškas { $subject } bus siunčiamas po { $count ->
    [one] { $count } sekundės
   *[other] { $count } sekundžių
}
ui-send-undone = Laiškas { $subject } neišsiųstas. Jis vėl atidarytas redaguoti.
ui-send-too-late = Laiško { $subject } siuntimo atšaukti nebegalima.
ui-outbox-status-undo = Siuntimas nuo { $time }
ui-download-note = Iš anksto atsisiųsti laiškai atsidaro greičiau. Viršijus ribą, seniausios atsisiųstų laiškų kopijos gali būti pašalintos. Atidarius tokį laišką, jį reikia atsisiųsti iš serverio dar kartą. Juodraščiai ir nuo paskutinio Inbox Classic paleidimo atidaryti laiškai nešalinami.
ui-attachment-downloading = Šis laiškas dar neatsisiųstas iki galo. Bandykite dar kartą, kai atsisiuntimas baigsis.
ui-trusted-senders-button = &Patikimi siuntėjai...
ui-trusted-senders-title = Patikimi siuntėjai
ui-trusted-senders-note = Šių siuntėjų laiškų paveikslėliai atsisiunčiami automatiškai, kai jūsų pašto paslaugų teikėjas patvirtina siuntėjo domeną.
ui-trusted-everyone-at = Visi šio domeno siuntėjai: { $domain }
ui-trusted-senders-empty = Patikimų siuntėjų dar nepridėta.
ui-search-encrypted = Ieškoti &užšifruotuose laiškuose
ui-search-encrypted-note = Kai atsisiųstą ar atidarytą laišką pavyksta iššifruoti šiame kompiuteryje, galima ieškoti jo teksto, o sąraše rodoma tikroji tema. Paieškos indeksas nešifruotas. DI agentai iššifruoto turinio neieško. Išjungus šią parinktį, iššifruotas turinys pašalinamas iš indekso.
ui-pgp-keyserver = I&eškoti raktų keys.openpgp.org
ui-pgp-keyserver-note = Ieškant rakto pagal el. pašto adresą, pirmiausia kreipiamasi į to adreso domeną. Jei rakto nerandama, el. pašto adresas perduodamas keys.openpgp.org. Šioje svetainėje taip pat ieškoma raktų pagal jų kontrolinį kodą arba identifikatorių.
ui-eml-default = &Atidaryti .eml failus su Inbox Classic
ui-eml-default-done = Dabar .eml failus atidaro Inbox Classic.
ui-eml-default-failed = Nepavyko nustatyti Inbox Classic kaip numatytosios .eml failų programos: { $reason }
ui-folders = Aplankai
ui-sorted-by = Rikiuota pagal: { $field }
ui-layout-label = &Išdėstymas:
ui-columns-note = Langas pakankamai platus stulpelių išdėstymui. Kitą išdėstymą galite pasirinkti meniu „Išdėstymas“.
ui-row-unread = Neskaitytas
ui-row-flagged = Su vėliavėle
ui-row-attachments = Yra priedų
ui-row-encrypted = Užšifruotas
ui-row-signed = Pasirašytas
ui-row-messages = { $count ->
    [one] { $count } laiškas
    [few] { $count } laiškai
   *[other] { $count } laiškų
}
ui-list-pictures = &Rodyti siuntėjų paveikslėlius laiškų sąraše
ui-list-pictures-note = Kai pašto paslaugų teikėjas patvirtina siuntėjo domeną, stulpelių išdėstyme rodomi logotipai arba adresų knygelės paveikslėliai. Jei paveikslėlio nėra, rodomi inicialai. Atsisiųsti logotipai saugomi ir naudojami kituose laiškuose; prireikus jie atnaujinami.
ui-card-picture = Paveikslėlis:
ui-card-picture-choose = Pa&sirinkti...
ui-picture-not-picture = Nepavyko perskaityti paveikslėlio. Pasirinkite tinkamą PNG arba JPEG failą.
ui-picture-too-large = Šis paveikslėlis per didelis. Pasirinkite ne didesnį kaip 10 MB paveikslėlį, kurio plotis ir aukštis neviršija 8000 pikselių.

## Encryption keys (Tools > Encryption Keys, Account Properties > Security, a contact's key)
ui-keys-title = Šifravimo raktai
ui-keys-intro = Savo raktais galite pasirašyti laiškus ir skaityti jums užšifruotus laiškus. Kontaktų raktais galima tikrinti jų parašus ir šifruoti jiems siunčiamus laiškus.
ui-keys-empty = Raktų dar nėra. Spustelėkite mygtuką „Naujas raktas“, kad sukurtumėte savo raktą, arba mygtuką „Importuoti“, kad pridėtumėte jau turimą raktą.
ui-keys-col-name = Vardas
ui-keys-col-address = Adresas
ui-keys-col-kind = Rūšis
ui-keys-col-status = Būsena
ui-keys-kind-own = Jūsų raktas
ui-keys-kind-contact = Kontaktas
ui-keys-status-verified = { $status }, savininkas patikrintas
ui-keys-new = &Naujas raktas...
ui-keys-import = &Importuoti...
ui-keys-export = &Eksportuoti...
ui-keys-backup = &Atsarginė kopija...
ui-keys-verify = Pa&tikrinti...
ui-keys-new-title = Naujas raktas
ui-keys-new-for = Sukurti raktą:
ui-keys-new-make = &Sukurti raktą
ui-keys-no-account = Pirmiausia pridėkite pašto paskyrą: raktas kuriamas paskyros adresams.
ui-keys-memory-only = Slaptažodžiai laikomi tik atmintyje. Iš naujo paleidus Inbox Classic, dabar sukurto ar importuoto privačiojo rakto naudoti nebebus galima.
ui-keys-backup-offer = Jūsų naujas raktas paruoštas. Įrašyti jo atsarginę kopiją dabar? Jei prarasite kompiuterį arba jo duomenis, raktą galėsite atkurti iš atsarginės kopijos.
ui-keys-backup-now = Į&rašyti atsarginę kopiją...
ui-keys-later = &Vėliau
ui-keys-backup-title = Rakto atsarginė kopija
ui-keys-backup-intro = Atsarginė kopija apsaugota slaptafraze. Laikykite failą ir slaptafrazę skirtingose saugiose vietose: raktui susigrąžinti reikės abiejų.
ui-keys-passphrase = &Slaptafrazė:
ui-keys-passphrase-again = Įveskite &dar kartą:
ui-keys-passphrase-differ = Slaptafrazės nesutampa.
ui-keys-passphrase-short = Naudokite bent 8 simbolių slaptafrazę.
ui-keys-backup-saved = Atsarginė kopija įrašyta.
ui-keys-import-title = Importuoti raktą
ui-keys-import-passphrase = Šis privatusis raktas apsaugotas slaptafraze. Įveskite ją, kad importuotumėte raktą:
ui-keys-file-filter = OpenPGP raktai
ui-keys-use-for = Naudoti šį raktą šiems adresams: { $addresses }? Juo galėsite pasirašyti iš šių adresų siunčiamus laiškus ir skaityti šiuo raktu užšifruotus laiškus.
ui-keys-use = &Naudoti
ui-keys-not-now = Ne &dabar
ui-keys-remove-own = Pašalinti savo raktą { $fingerprint }? Be jo nebegalėsite iššifruoti šiuo raktu užšifruotų laiškų, nebent atkursite raktą iš atsarginės kopijos.
ui-keys-remove-contact = Pašalinti raktą „{ $name }“? Šis raktas nebebus naudojamas parašams tikrinti ar laiškams šifruoti. Prireikus jį galėsite pridėti iš naujo.
ui-key-properties-title = Rakto ypatybės
ui-key-names = Vardai:
ui-key-fingerprint = Kontrolinis kodas:
ui-key-status = Būsena:
ui-key-created = Sukurtas:
ui-key-expires = Galioja iki:
ui-key-never = Neribotai
ui-key-algorithm = Algoritmas:
ui-key-source = Šaltinis:
ui-key-addresses = Adresai:
ui-key-address-verified = { $address } (rakto savininkas patikrintas)
ui-key-address-not-verified = { $address } (rakto savininkas nepatikrintas)
ui-verify-title = Patikrinti raktą
ui-verify-intro = Paprašykite, kad { $name } perskaitytų savo rakto kontrolinį kodą iš savo programos. Palyginkite kodus susitikę asmeniškai arba kalbėdamiesi telefonu. Nelyginkite su el. paštu atsiųstu kodu: galintis pakeisti raktą asmuo galėtų pakeisti ir atsiųstą kodą.
ui-verify-fingerprint = Jūsų turimo rakto kontrolinis kodas:
ui-verify-marks = { $count ->
    [0] Šiame rakte nėra el. pašto adresų. Rakto savininko patikrinimo rezultatas nebus išsaugotas.
    [1] Jei kontroliniai kodai sutampa, raktas bus pažymėtas kaip priklausantis šiam asmeniui. Adresas: { $addresses }. Jei adresas nepriklauso tam asmeniui, spustelėkite mygtuką „Nesutampa“.
   *[other] Jei kontroliniai kodai sutampa, raktas bus pažymėtas kaip priklausantis šiam asmeniui. Adresai: { $addresses }. Jei bent vienas adresas nepriklauso tam asmeniui, spustelėkite mygtuką „Nesutampa“.
}
ui-verify-match = &Sutampa
ui-verify-differ = &Nesutampa
ui-verify-differs = Jūsų turimas raktas nėra tas, kurį turi { $name }. Pašalinkite jį ir dar kartą paprašykite rakto.
ui-verify-unmark = Atšaukti pa&tikrinimą
ui-account-security = Sauga
ui-account-security-intro = Turint raktą, jūsų laiškus galima pasirašyti, o žmonės gali siųsti jums užšifruotus laiškus.
ui-account-key = Šios paskyros &raktas:
ui-account-key-none = Nėra
ui-account-key-new = &Naujas raktas...
ui-account-autocrypt = &Siųsti savo viešąjį raktą su laiškais (Autocrypt)
ui-contact-key = Šifravimo raktai:
ui-contact-key-use-new = Naudoti na&ująjį raktą
ui-contact-key-keep = Palikti &dabartinį
ui-recipient-keys-title = Gavėjų raktai
ui-recipient-col-recipient = Gavėjas
ui-recipient-col-key = Raktas
ui-recipient-find-key = &Rasti raktą
ui-recipient-remove = Pašalinti iš &laiško
ui-send-unencrypted = Siųsti neši&fruotą
ui-compose-make-key = &Sukurti raktą...
ui-compose-show-keys = Šifravimo ra&ktai...
ui-compose-encrypt-off = &Išjungti šifravimą
ui-compose-keep-encrypted = &Palikti šifravimą
ui-setup-export-title = Eksportuoti nustatymus ir paskyras
ui-setup-import-title = Importuoti nustatymus ir paskyras
ui-setup-export-intro = Pasirinkite, ką perkelti į kitą kompiuterį. Laiškai į šį failą neįtraukiami. Kitame kompiuteryje bus galima atsisiųsti tik serveryje esančius laiškus.
ui-setup-use-passphrase = &Apsaugoti failą slaptafraze
ui-setup-passphrase-note = Slaptafraze failas užšifruojamas; į jį įtraukiami prieinami išsaugoti slaptažodžiai, kiti prisijungimo duomenys ir privatieji raktai. Neapsaugoję failo, kitame kompiuteryje prie paskyrų turėsite prisijungti iš naujo.
ui-setup-export-button = &Eksportuoti...
ui-setup-file-filter = Inbox Classic nustatymai ir paskyros
ui-setup-ask-passphrase = Šis failas apsaugotas slaptafraze. Įveskite ją, kad pamatytumėte, kas yra faile:
ui-setup-import-intro = Pasirinkite, ką importuoti. Šiame kompiuteryje jau esančios paskyros nekeičiamos.
ui-setup-from = Įrašė Inbox Classic { $version }, { $date }.
ui-setup-import-button = &Importuoti
ui-setup-done = Atlikta
ui-setup-first-run = Importuoti nustatymus ir paskyras iš kito kompiuterio...
ui-first-run-other = Jau naudojate Inbox Classic kitame kompiuteryje? Perkelkite jo paskyras ir nustatymus čia.
ui-first-run-sync = Prisijungti prie sinchronizavimo…
ui-first-run-import = Importuoti iš failo…

ui-field-verifiers = Serveriai, kurių siuntėjo patikromis pasitikima:
ui-attachment-import-key = Importuoti raktą...
ui-book-key-known = Turi šifravimo raktą
ui-book-key-verified = Turi šifravimo raktą, kurio savininkas patikrintas
ui-keys-publish = &Skelbti...
ui-keys-publish-ask = Skelbti jūsų viešąjį raktą svetainėje keys.openpgp.org, kad kiti galėtų jį rasti? Rakto adresai: { $addresses }. Prieš įtraukiant kiekvieną adresą, jį reikia patvirtinti tam adresui išsiųsta nuoroda.
ui-keys-publish-now = Skelbti
ui-keys-paste = Importuoti iš iš&karpinės
ui-keys-paste-none = Iškarpinėje nėra OpenPGP rakto.
ui-contact-find-key = &Rasti raktą
ui-reactions-label = Reakcijos:
ui-reaction-open-email = Atidaryti reakcijos laišką
ui-reaction-show-as-email = Rodyti kaip laišką
ui-reaction-when = Reakcija: { $when }

cmd-sign-in-again = Prisi&jungti iš naujo...
