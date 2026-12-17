# Hrvatski. Nacrt, čeka pregled izvornog govornika (vidi core/locales/GLOSSARY.md).

## The menus

menu-file = &Datoteka
menu-edit = &Uređivanje
menu-view = &Prikaz
menu-tools = &Alati
menu-message = Po&ruka
menu-help = Po&moć
menu-layout = &Raspored
menu-sort-by = &Sortiraj po
menu-text-size = &Veličina teksta
menu-folder = &Mapa
menu-advanced = Napr&edno
menu-insert = Um&etni

## The commands of the menus, the toolbar and the tray (core/commands.toml)

cmd-new-account = &Novi račun...
cmd-exit = Iz&laz
cmd-sync = Pošalji i primi &sve
cmd-mark-read = Označi kao p&ročitano
cmd-mark-unread = Označi kao &nepročitano
cmd-pictures = Preuzmi s&like
cmd-about = &O programu Inbox Classic
cmd-new-mail = &Nova poruka
cmd-reply = &Odgovori pošiljatelju
cmd-reply-all = Odgovori &svima
cmd-forward = &Proslijedi
cmd-help = &Sadržaj
cmd-delete = &Izbriši poruku
cmd-move = Pre&mjesti u mapu...
cmd-flag = Označi zasta&vicom
cmd-new-folder = Nova &mapa...
cmd-rename-folder = Pr&eimenuj mapu...
cmd-delete-folder = Iz&briši mapu
cmd-empty-folder = Ispra&zni mapu
ui-empty-button = Isprazni
cmd-accounts = &Računi...
cmd-find = &Traži poruku
cmd-save-as = &Spremi kao...
cmd-print = Ispi&ši...
cmd-print-conversation = Ispiši raz&govor...
cmd-import = &Uvezi poruke...
cmd-outbox = &Izlazna pošta...
cmd-properties = Svo&jstva
cmd-mark-all-read = Označi &sve kao pročitano
cmd-junk = Ozna&či kao neželjenu poštu
cmd-not-junk = Označi kao pože&ljnu poštu
cmd-archive = Ar&hiviraj
cmd-watch-conversation = Pra&ti razgovor
cmd-ignore-conversation = Zanemari raz&govor
cmd-next-message = Sl&jedeća poruka
cmd-previous-message = &Prethodna poruka
cmd-next-unread = Sljedeća &nepročitana poruka
cmd-go-to-folder = &Idi u mapu...
cmd-find-in-message = Traži u o&voj poruci...
ui-go-to-prompt = Odaberite mapu:
ui-find-in-message-hint = Traži u ovoj poruci
ui-find-not-found = „{ $words }“ nije u ovoj poruci
cmd-next-in-conversation = Slje&deća poruka u razgovoru
cmd-previous-in-conversation = Pret&hodna poruka u razgovoru
cmd-open-all-messages = O&tvori sve poruke
cmd-fold-all-messages = Sažmi sve por&uke
ui-group-by-conversation = &Grupiraj poruke po razgovoru
ui-conversation-order = Redoslijed poru&ka u razgovoru:
ui-conversation-oldest-first = Najstarije prvo
ui-conversation-newest-first = Najnovije prvo
ui-thread-count = { $new ->
    [0] ({ $count })
    [one] ({ $count }, { $new } nova)
    [few] ({ $count }, { $new } nove)
   *[other] ({ $count }, { $new } novih)
}
ui-conversation-to = za { $people }
ui-conversation-draft = Skica
ui-conversation-downloading = Preuzimanje…
ui-conversation-you = Ja
ui-conversation-messages = { $count ->
    [one] { $count } poruka
    [few] { $count } poruke
   *[other] { $count } poruka
}
ui-conversation-unread = { $count ->
    [one] { $count } nepročitana
    [few] { $count } nepročitane
   *[other] { $count } nepročitanih
}
ui-conversation-found-in = Pronađeno u mapi { $folder }
ui-conversation-hidden = { $count ->
    [one] Još { $count } poruka
    [few] Još { $count } poruke
   *[other] Još { $count } poruka
}
ui-conversation-open-message = Otvori poruku
ui-conversation-fold-message = Sažmi poruku
ui-conversation-show-details = Prikaži pojedinosti
ui-conversation-hide-details = Sakrij pojedinosti
ui-conversation-more = Više
ui-conversation-edit = Uredi
ui-conversation-elsewhere = { $count ->
    [one] Ovaj razgovor ima i { $count } poruku u drugoj mapi.
    [few] Ovaj razgovor ima i { $count } poruke u drugim mapama.
   *[other] Ovaj razgovor ima i { $count } poruka u drugim mapama.
}
ui-conversation-this-folder = Samo &ova mapa
ui-conversation-whole = &Cijeli razgovor
cmd-folder-list = Popis &mapa
cmd-layout-automatic = &Automatski
cmd-layout-classic = &Klasični
cmd-layout-columns = &Stupci
cmd-sort-date = &Datum
cmd-sort-from = P&ošiljatelj
cmd-sort-subject = P&redmet
cmd-sort-size = &Veličina
cmd-sort-ascending = &Uzlazno
cmd-sort-descending = &Silazno
cmd-text-size-largest = &Najveća
cmd-text-size-larger = &Veća
cmd-text-size-medium = &Srednja
cmd-text-size-smaller = &Manja
cmd-text-size-smallest = Najm&anja
cmd-hide-ignored = Sakrij zan&emarene razgovore
cmd-hide-read = Sakrij pr&očitane poruke
cmd-notify = O&bavijesti o novoj pošti
cmd-open = &Otvori Inbox Classic
cmd-default-app = Postavi kao &zadanu aplikaciju za poštu...
cmd-view-source = Izvorni &kod poruke
cmd-inspect-message = &Pregledaj poruku
cmd-copy-bodystructure = Kopiraj &BODYSTRUCTURE
cmd-copy-message-location = Kopiraj &lokaciju poruke
cmd-download-again = P&onovno preuzmi poruku
cmd-ai-agents = &AI agenti...
cmd-options = &Mogućnosti...
cmd-message-rules = &Pravila za poruke...
cmd-encryption-keys = &Ključevi za šifriranje...
cmd-create-rule-from-message = Stvori pravilo iz por&uke...
cmd-unsubscribe = Ot&kaži pretplatu na listu...
cmd-select-all = &Odaberi sve
cmd-undo = Poni&šti
cmd-copy = &Kopiraj u mapu...
cmd-address-book = Adr&esar...
cmd-add-sender-to-book = &Dodaj pošiljatelja u adresar
cmd-import-address-book = Uvezi &adresar...
cmd-export-address-book = Iz&vezi adresar...
cmd-export-setup = Izvezi &postavke i račune...
cmd-import-setup = Uvezi pos&tavke i račune...
cmd-compose-sign = &Digitalno potpiši
cmd-compose-encrypt = Ši&friraj
cmd-attach-my-key = Priloži moj &javni ključ

## The tray icon's menu

tray-check = &Provjeri ima li nove pošte
tray-no-accounts = Još nema računa

## Words the windows of more than one platform share

ui-tb-create-mail = Nova poruka
ui-tb-reply = Odgovori
ui-tb-reply-all = Odgovori svima
ui-tb-forward = Proslijedi
ui-tb-print = Ispiši
ui-tb-delete = Izbriši
ui-tb-junk = Neželjena pošta
ui-tb-not-junk = Poželjna pošta
ui-tb-archive = Arhiviraj
ui-tb-previous = Prethodna
ui-tb-next = Sljedeća
ui-previous-tip = Prethodna poruka
ui-next-tip = Sljedeća poruka
ui-tb-sync = Pošalji/primi
ui-tb-mark-read = Pročitano
ui-tb-mark-unread = Nepročitano
ui-still-running = Inbox Classic i dalje radi
ui-no-subject = (bez predmeta)
ui-quoted = „{ $subject }“
ui-newest-from = Najnovija poruka: { $subject } (pošiljatelj: { $sender })
ui-new-messages = { $count ->
    [one] { $count } nova poruka
    [few] { $count } nove poruke
   *[other] { $count } novih poruka
}
ui-outbox-waiting = { $count ->
    [one] { $count } poruka u mapi Izlazna pošta
    [few] { $count } poruke u mapi Izlazna pošta
   *[other] { $count } poruka u mapi Izlazna pošta
}
ui-outbox-waits = { $subject } čeka u mapi Izlazna pošta
ui-outbox-sending = Slanje: { $subject }...
ui-from-account = S računa { $account }
ui-sign-in-refused = Prijava na račun { $account } odbijena je ili je sesija istekla.
ui-sign-in-again-ask = Ponovno se prijaviti u pregledniku?
ui-sign-in-again-failed = Ponovna prijava nije uspjela: { $reason }
ui-unknown-reason = nepoznat razlog
ui-checking = Provjera novih poruka na računu { $account }...
ui-done = Gotovo
ui-sent-at = Poruka { $subject } poslana je u { $time }
ui-draft-saved = Poruka je spremljena u Skice
ui-draft-not-saved = Poruka nije spremljena u Skice: { $reason }
ui-about-core = Jezgra { $version }
ui-add-account-first = Najprije dodajte račun e-pošte.
ui-add-account-first-link = Najprije dodajte račun e-pošte, a zatim ponovno kliknite poveznicu e-pošte.
ui-default-app-is = Inbox Classic vaša je zadana aplikacija za poštu: poveznice e-pošte ovdje otvaraju novu poruku.
ui-select-message-first = Najprije odaberite poruku.
ui-store-not-opened = Otvaranje baze pošte nije uspjelo.
ui-store-or-cert-not-opened = Otvaranje baze pošte ili datoteke certifikata nije uspjelo.
ui-help-title = Pomoć za Inbox Classic
ui-help-missing = U ovoj kopiji programa Inbox Classic nedostaje pomoć.
ui-ok = U redu
ui-cancel = Odustani
ui-close = Zatvori
ui-col-subject = Predmet
ui-col-from = Od
ui-col-to = Za
ui-col-received = Primljeno
ui-watched-conversation = Praćeni razgovor
ui-col-sent = Poslano
ui-col-size = Veličina
ui-col-folder = Mapa
ui-col-account = Račun
ui-col-queued = Dodano u red
ui-col-status = Stanje
ui-outbox-title = Izlazna pošta
ui-outbox-status-waiting = Čeka
ui-outbox-status-not-sent = Nije poslano: { $reason }
# This message is still queued, during the grace period before an agent’s send.
ui-outbox-status-agent = Dodao AI agent; slanje u { $time }
ui-outbox-delete-ask = Izbrisati ovu poruku bez slanja?
ui-open-link = Otvori poveznicu
ui-edit-link = Uredi poveznicu...
ui-remove-link = Ukloni poveznicu
ui-insert-attachment = Umetni privitak
ui-insert-picture = Umetni sliku
ui-filter-all = Sve datoteke
ui-filter-pictures = Slike
ui-filter-messages = Poruke e-pošte
ui-save-attachment-as = Spremi privitak kao
ui-not-sent = Poruku nije moguće poslati.
ui-attachment-forgotten = Napisali ste „{ $word }“, ali nije priložena nijedna datoteka. Ipak poslati poruku?
ui-send-anyway = Ipak pošalji
ui-go-back = Natrag
ui-not-saved = Poruku nije moguće spremiti.
ui-saving-draft = Spremanje u Skice...
ui-compose-saved-at = Spremljeno u Skice u { $time }
ui-compose-restored = Vraćeno nakon neočekivanog zatvaranja programa Inbox Classic
ui-compose-not-saved = Nije spremljeno u Skice: { $reason }
ui-save-changes-ask = Želite li spremiti promjene ove poruke u Skice?
ui-new-message-title = Nova poruka
ui-link-invalid = Upišite web-adresu (https://...) ili poveznicu e-pošte (mailto:...).
ui-link-address = Adresa:
ui-hyperlink = Hiperveza
ui-hyperlink-intro = Adresa na koju vodi odabrani tekst.
ui-edit-hyperlink = Uređivanje hiperveze
ui-edit-hyperlink-intro = Odredišna adresa poveznice. Izbrišite adresu da biste uklonili poveznicu i zadržali tekst.
ui-not-a-picture = Datoteku nije moguće pročitati, nije slika u formatu PNG, JPEG, GIF ili WebP ili je veća od 10 MB.
ui-format-color = Boja fonta
ui-format-numbers = Numerirani popis
ui-format-bullets = Popis s grafičkim oznakama
ui-format-outdent = Smanji uvlaku
ui-format-indent = Povećaj uvlaku
ui-format-left = Poravnaj lijevo
ui-format-center = Centriraj
ui-format-right = Poravnaj desno
ui-format-line = Umetni vodoravnu crtu
ui-tb-send = Pošalji
ui-tb-save = Spremi
ui-tb-attach = Priloži
ui-tb-sign = Potpiši
ui-tb-encrypt = Šifriraj
ui-field-keys = Ključevi:
ui-field-from = Od:
ui-field-to = Za:
ui-field-cc = Kopija:
ui-field-bcc = Skrivena kopija:
ui-field-subject = Predmet:
ui-field-attach = Privici:
ui-signature = Potpis
ui-signature-hint = Dodaje se novim porukama, odgovorima i proslijeđenim porukama s ovog računa.
ui-signature-not-saved = Potpis nije moguće spremiti.
ui-all-inboxes = Sva ulazna pošta
ui-all-sent = Sve poslano
ui-all-drafts = Sve skice
ui-flagged-folder = Označeno zastavicom
ui-all-folders = Sve mape
ui-the-account = račun
ui-folder-name = Naziv mape:
ui-find-hint = Pretraži poštu
ui-find-tip = Pretražuje predmete, pošiljatelje, primatelje, nazive privitaka i tekst poruka.
ui-clear-search = Očisti pretraživanje
ui-no-match = Nijedna poruka ne odgovara upitu „{ $words }“.
ui-no-match-all = Pretraživanje obuhvaća predmete, pošiljatelje, primatelje, nazive privitaka i tekst poruka u svim mapama. Provjerite pravopis ili pokušajte s manje riječi.
ui-no-match-in = Pretraživanje u mapi { $folder } obuhvaća predmete, pošiljatelje, primatelje, nazive privitaka i tekst poruka. Provjerite pravopis ili pokušajte s manje riječi.
ui-no-items = U ovom prikazu nema stavki.
ui-choose-folder = Odaberite mapu da biste vidjeli njezine poruke.
ui-unsubscribe = Otkaži pretplatu
ui-open-in-calendar = Otvori u kalendaru
ui-pictures-blocked = Neke su slike blokirane kako bi se pošiljatelju otežalo praćenje.
ui-not-shown = Poruku nije moguće prikazati.
ui-attachment-not-read = Privitak nije moguće pročitati.
ui-attachment-not-saved = Privitak nije moguće spremiti.
ui-not-downloaded = Poruka još nije preuzeta.
ui-leave-list = Otkazati pretplatu na ovu listu e-pošte?
ui-leave-one-click = Inbox Classic poslat će zahtjev za otkazivanje pretplate na { $target }. Neće se otvoriti nijedna web-stranica niti će se poslati poruka e-pošte.
ui-leave-mail = Da biste otkazali pretplatu, pošaljite poruku e-pošte na { $target }. Inbox Classic pripremit će je za vas. Pošaljite poruku kao potvrdu.
ui-leave-web = U pregledniku će se otvoriti stranica za otkazivanje pretplate na listu e-pošte ({ $target }).
ui-unsubscribing = Otkazivanje pretplate: { $target }...
ui-cannot-unsubscribe = Ova poruka ne nudi mogućnost otkazivanja pretplate.
ui-unsubscribed = Zahtjev za otkazivanje pretplate je prihvaćen. Može proći neko vrijeme prije nego što lista e-pošte prestane slati poruke.
ui-not-unsubscribed = Otkazivanje pretplate nije uspjelo: { $reason }
ui-list-bar = Ova je poruka s liste e-pošte ({ $domain }).
ui-list-bar-plain = Ova je poruka s liste e-pošte.
ui-list-bar-asked = Zatražili ste otkazivanje pretplate na ovu listu dana { $date }.
ui-list-bar-came-after = Zatražili ste otkazivanje pretplate dana { $date }, ali ova je poruka stigla više od dva dana poslije.
ui-list-bar-opened = Otvorili ste stranicu za otkazivanje pretplate na ovu listu dana { $date }.
ui-list-bar-failed = Zahtjev za otkazivanje pretplate nije uspio: { $reason }
ui-unsubscribe-ask = Otkaži pretplatu…
ui-unsubscribe-again = Ponovno otkaži pretplatu…
ui-event-span = { $start } do { $end }
ui-event-floating = { $when } (bez pretvorbe vremenske zone)
ui-invitation = Pozivnica: { $title }
ui-invitation-updated = Ažurirana pozivnica: { $title }
ui-invitation-canceled = Otkazano: { $title }
ui-invitation-answer = Odgovor na pozivnicu: { $title }
ui-no-title = (bez naslova)
ui-organizer = Organizator: { $name }
ui-invitation-not-read = Pozivnicu nije moguće pročitati.
ui-no-calendar = Pozivnicu (datoteku .ics) nije moguće otvoriti u aplikaciji kalendara. Provjerite je li instalirana aplikacija za tu vrstu datoteke.
ui-messages-not-changed = Poruke nije moguće promijeniti.
ui-new-folder-in-selected = Nova će se mapa stvoriti unutar odabrane mape.
ui-new-folder-at-top = Nova će se mapa stvoriti na najvišoj razini računa.
ui-folder-not-created = Mapu nije moguće stvoriti.
ui-folder-not-renamed = Mapu nije moguće preimenovati.
ui-folder-not-deleted = Mapu nije moguće izbrisati.
ui-rename-folder-intro = Unesite novi naziv za mapu „{ $folder }“.
ui-properties-of = Svojstva: { $subject }
ui-internet-headers = Internetska zaglavlja ove poruke:
ui-properties-general = Općenito
ui-properties-details = Detalji
ui-properties-source-button = Izvorni &kod poruke...
# the Message Inspector (Message > Advanced > Inspect Message, and View > Message Source): its tabs, the two views of
# its Structure tab, and the buttons of the strip under them that tells about the selected part
ui-inspector-structure = Struktura
ui-inspector-headers = Zaglavlja
ui-inspector-source = Izvorni kod
ui-inspector-outline = Stablo
ui-inspector-wire = Poslužitelj
# shows the names of the BODYSTRUCTURE's fields in Wire (not part of what the server sent)
ui-inspector-hints = Oznake
ui-inspector-copy-bodystructure = Kopiraj BODYSTRUCTURE
ui-inspector-raw = Izvorno
ui-inspector-decoded = Dekodirano
ui-inspector-save-part = Spremi dio kao…
ui-inspector-copy = Kopiraj
ui-inspector-copied = Kopirano
ui-inspector-parts = Dijelovi
ui-inspector-content = Sadržaj odabranog dijela
ui-save-messages-in = Spremi poruke u
ui-save-message-as = Spremi poruku kao
ui-import-choose-folder = Najprije odaberite mapu u koju želite uvesti poruke.
ui-add-account-title = Dodavanje računa e-pošte
ui-accounts-title = Računi
ui-security-none = Nema (nešifrirano)
ui-field-required = Polje { $field } je obavezno.
ui-email-invalid = Adresa e-pošte nije valjana.
ui-ports-invalid = Priključci su brojevi od 1 do 65535.
ui-looking-up = Traženje postavki za { $domain }...
ui-found-none = Unesite podatke o računu koje vam je dao davatelj usluge e-pošte.
ui-found-change = Promijenite ove postavke ako vam je davatelj usluge dao drukčije.
ui-found-guess = Za ovu adresu nisu pronađene postavke. Predloženi nazivi poslužitelja samo su pretpostavke. Provjerite ih kod davatelja usluge.
ui-found-mx = Inbox Classic prepoznao je vašeg davatelja usluge e-pošte i ispunio postavke njegovih poslužitelja.
ui-found-srv = Ove su postavke pronađene u DNS zapisima vaše domene.
ui-found-autodiscover = Ove je postavke pronašao Microsoft Autodiscover (Exchange).
ui-found-other = Za ovu su adresu pronađene ove postavke.
ui-app-password-needed = Pružatelj usluge: { $provider }. Ako vaš račun podržava lozinke za aplikacije, stvorite jednu u sigurnosnim postavkama računa i upišite je u polje Lozinka sljedećeg obrasca. U suprotnom se prijavite putem preglednika ako je ta mogućnost dostupna.
ui-app-password-open = Otvoriti upute ({ $provider }) u pregledniku?
ui-plain-warning = Bez šifriranja svatko tko presretne vaš mrežni promet može pročitati vašu lozinku i poruke. Nastavite samo ako je veza zaštićena na drugi način; sama lokalna mreža ne pruža šifriranje.
ui-continue-ask = Nastaviti?
ui-add-sign-in-app = Dodaj aplikaciju za prijavu...
ui-turned-off = Aplikacija { $name } isključena je na ovom računalu.
ui-off-here = Isključeno na ovom računalu.
ui-why = Zašto?
ui-more-sign-in = Još mogućnosti prijave...
ui-other-account = Da biste dodali drugi račun e-pošte, unesite svoju adresu e-pošte i ime koje primatelji trebaju vidjeti. Postavke poslužitelja potražit će se u sljedećem koraku.
ui-field-account-name = Naziv računa:
ui-field-name = Ime za prikaz:
ui-field-email = Adresa e-pošte:
ui-field-user = Korisničko ime:
ui-field-password = Lozinka:
ui-field-imap-host = Poslužitelj dolazne pošte (IMAP):
ui-field-imap-port = IMAP priključak:
ui-field-imap-security = Sigurnost IMAP veze:
ui-field-smtp-host = Poslužitelj odlazne pošte (SMTP):
ui-field-smtp-port = SMTP priključak:
ui-field-smtp-security = Sigurnost SMTP veze:
ui-field-other-addresses = Druge adrese s kojih šaljete:
ui-sign-in-not-started = Prijavu putem preglednika nije moguće pokrenuti.
ui-sign-in-in-browser = Prijavite se na račun { $account } u prozoru preglednika koji se otvorio, a zatim se vratite ovamo.
ui-sign-in-failed = Prijava nije uspjela: { $reason }
ui-account-not-saved = Račun nije moguće spremiti.
ui-start-intro = Gmail, Google Workspace, Outlook.com i Microsoft 365: prijavite se na Googleovoj ili Microsoftovoj stranici. Lozinku upisujete ondje, nikad u Inbox Classic.
ui-start-intro-apps = Prijavite se putem preglednika nekom od svojih aplikacija za prijavu (Još mogućnosti prijave) ili u nastavku dodajte bilo koji račun e-pošte svojim imenom i adresom.
ui-use-app-password = Koristi lozinku za aplikaciju
ui-the-provider = davatelj usluge
ui-provider-intro = Prijavite se na račun { $email } u pregledniku ({ $provider }). Vaša se lozinka ne dijeli s programom Inbox Classic. Ako vaš račun podržava lozinke za aplikacije, izradite takvu lozinku u sigurnosnim postavkama računa. Za Outlook.com i Microsoft 365 koristite prijavu putem preglednika.
ui-provider-intro-apps = Prijavite se na račun { $email } u pregledniku ({ $provider }) putem jedne od svojih aplikacija za prijavu (Još mogućnosti prijave). Ako vaš račun podržava lozinke za aplikacije, izradite takvu lozinku u sigurnosnim postavkama računa. Za Outlook.com i Microsoft 365 koristite prijavu putem preglednika.
ui-finish = Završi
ui-logon = Prijava
ui-enter-password = Unesite lozinku za račun { $account }.
ui-signs-in-with = Aplikacija za prijavu: { $app }. Prijava se obavlja u pregledniku, a račun koristi poslužitelje ove aplikacije.
ui-keep-password = Ostavite polje lozinke prazno da biste zadržali trenutačnu lozinku.
ui-remove-account = Ukloni račun
ui-remove-account-ask = Ukloniti ovaj račun iz programa Inbox Classic? Pošta ostaje na poslužitelju. Lokalne kopije, poruke tog računa u mapi Izlazna pošta i spremljeni podaci za prijavu bit će uklonjeni.
ui-col-email = Adresa e-pošte
ui-col-incoming = Poslužitelj dolazne pošte
ui-type-email = Upišite svoju adresu e-pošte, npr. ime@example.com.
ui-ai-agent = AI agent
ui-ai-agent-access = Pristup AI agenta
ui-ai-agents = AI agenti
ui-program-path = Program: { $path }
ui-it-may = Dopuštene radnje:
ui-accounts-it-may-use = Dopušteni računi:
ui-send-message-ask = Poslati poruku?
ui-col-name = Naziv
ui-never = Nikad
ui-connect-agent = Povezivanje AI agenta
ui-connect-agent-intro = Dodajte ovo među MCP poslužitelje svojeg agenta (Claude Desktop: Settings > Developer > Edit Config):
ui-col-program = Program
ui-col-may = Dozvole
ui-col-last-used = Zadnje korišteno
ui-col-when = Kada
ui-col-what = Radnja
ui-sign-in-app = Aplikacija za prijavu
ui-sign-in-apps = Aplikacije za prijavu
ui-add-sign-in-app-title = Dodavanje aplikacije za prijavu
ui-preset-app-name = Aplikacija za prijavu: { $provider }
ui-issuer-not-checked = izdavatelja nije moguće provjeriti
ui-checking-issuer = Provjera izdavatelja { $issuer }...
ui-issuer-unusable = Izdavatelj se ne može koristiti: { $reason }
ui-issuer-usable = Izdavatelj se može koristiti.
ui-sign-in-app-not-saved = Aplikaciju za prijavu nije moguće spremiti: { $reason }
ui-check = Pro&vjeri
ui-fill-in-for = Koristi postavke za:
ui-app-name = Naziv:
ui-issuer = Izdavatelj:
ui-client-id = ID klijenta:
ui-client-secret = Tajna klijenta:
ui-scopes = Dozvole (scopes):
ui-imap-server = IMAP poslužitelj:
ui-smtp-server = SMTP poslužitelj:
ui-redirect-uri = URI za preusmjeravanje:
ui-sign-in-app-intro = Aplikacija za prijavu služi za prijavu putem preglednika. Registrirate je kod svojeg davatelja usluge kao OAuth klijenta. Odaberite davatelja usluge kako biste popunili postavke, a zatim unesite ID klijenta i tajnu klijenta ako ste je dobili.
ui-remove-secret = Tajna klijenta je spremljena. Unesite novu da biste je zamijenili ili uklonite spremljenu tajnu
ui-register-it = Registrirajte aplikaciju kod svojeg davatelja usluge
ui-built-in-note = Aplikacija { $name } je ugrađena. Možete samo promijeniti nudi li se za nove račune.
ui-client-with-secret = ID klijenta: { $client }, s tajnom klijenta.
ui-client-public = ID klijenta: { $client }, javni klijent (bez tajne).
ui-no-accounts = Nema računa
ui-remove-sign-in-app = Ukloni aplikaciju za prijavu
ui-remove-sign-in-app-ask = Ukloniti aplikaciju za prijavu { $name } i njezinu spremljenu tajnu klijenta?
ui-sign-in-app-not-removed = Aplikacija za prijavu nije uklonjena. { $reason }
ui-sign-in-apps-intro = Aplikacije za prijavu omogućuju računima prijavu putem preglednika. Aplikacija koja nije označena ne nudi se za nove račune; računi koji je već koriste i dalje rade.
ui-col-issuer = Izdavatelj
ui-col-used-by = Računi
ui-options-system-default = Zadano u sustavu ({ $language })
ui-settings-general = Općenito
ui-settings-reading = Čitanje
ui-settings-new-mail = Nova pošta
ui-settings-sending = Slanje
ui-settings-default-apps = Zadane aplikacije
ui-settings-message-list = Popis poruka
ui-settings-messages = Poruke
ui-settings-encryption = Šifriranje
ui-settings-language = Jezik
ui-settings-label = { $label }:
ui-apply = &Primijeni
ui-settings-sync = Sinkronizacija
ui-sync-note = Neka vaši računi, ključevi, Adresar, pravila i postavke budu isti na svakom računalu, putem mape ili pohrane koja je vaša. Sve se šifrira vašom pristupnom frazom za sinkronizaciju prije nego što napusti ovo računalo.
ui-sync-place = Sinkronizira se putem:
ui-sync-status = Stanje:
ui-sync-set-up = P&ostavi sinkronizaciju…
ui-sync-now = Sinkroniziraj od&mah
ui-sync-computers = &Računala…
ui-sync-history = Po&vijest…
ui-sync-turn-off = &Isključi sinkronizaciju…
ui-sync-what = Što sinkronizirati
ui-sync-what-note = Lozinke, prijave i privatni ključevi putuju samo šifrirani. Izostavite ono što treba ostati na ovom računalu.
ui-sync-accounts = Ra&čuni
ui-sync-passwords = Lo&zinke
ui-sync-sign-ins = Prijave putem &Googlea, Microsofta i aplikacija za prijavu
ui-sync-sign-in-apps = &Aplikacije za prijavu
ui-sync-app-secrets = &Tajne aplikacija za prijavu
ui-sync-contacts = A&dresar
ui-sync-keys = &Ključevi
ui-sync-private-keys = Vaši privatni kl&jučevi
ui-sync-rules = Pravi&la
ui-sync-trusted = Po&uzdani pošiljatelji
ui-sync-settings = Po&stavke
ui-sync-preferences = Raspor&ed i prikaz
ui-sync-everything = Sve
ui-sync-some-left-out = Nešto je izostavljeno
ui-sync-where = Gdje ih čuvati
ui-sync-folder = Mapa
ui-sync-folder-note = Dropbox, OneDrive, iCloud Drive, Google Drive, Nextcloud ili Syncthing kopira je na vaša druga računala.
ui-sync-bucket = Pohrana kompatibilna sa S3
ui-sync-bucket-note = Amazon S3, Cloudflare R2, Backblaze B2, MinIO ili druga pohrana koja radi kao S3.
ui-sync-folder-label = &Mapa:
ui-sync-folder-none = Još nije odabrana
ui-sync-choose-folder = &Odaberi…
ui-sync-choose-folder-title = Odaberite mapu za sinkronizaciju
ui-sync-endpoint = &Krajnja točka:
ui-sync-region = &Regija:
ui-sync-bucket-name = &Spremnik:
ui-sync-prefix = Mapa u spremn&iku:
ui-sync-access-key = ID &pristupnog ključa:
ui-sync-secret-key = &Tajni pristupni ključ:
ui-sync-next = &Dalje
ui-sync-join-title = Pridruživanje sinkronizaciji
ui-sync-join-note = Ova lokacija već sadrži sinkronizirane podatke. Upišite pristupnu frazu za sinkronizaciju koju ste odabrali na prvom računalu.
ui-sync-start-title = Pokretanje sinkronizacije
ui-sync-start-note = Odaberite pristupnu frazu za sinkronizaciju. Upisujete je jednom na svakom računalu koje dodate. Čuvajte je na sigurnom mjestu: bez nje se nijedno drugo računalo ne može pridružiti.
ui-sync-name = Naz&iv ovog računala:
ui-sync-merge-note = Podaci ovog računala spajaju se sa sinkroniziranim podacima. Podudarni računi i kontakti spajaju se u jedan zapis.
ui-sync-turn-on = Uključi sink&ronizaciju
ui-sync-on = Sinkronizacija je uključena.
ui-sync-turn-off-ask = Isključiti sinkronizaciju na ovom računalu? Sve ostaje kako jest, ovdje i na vašim drugim računalima. Ovo računalo samo prestaje sinkronizirati.
ui-sync-turn-off-button = Isključi
ui-sync-computers-title = Računala
ui-sync-computers-note = Ova se računala sinkroniziraju putem iste lokacije. Uklonite računalo koje više ne koristite da biste zaustavili njegovu sinkronizaciju. Njegovi sinkronizirani podaci ostaju sačuvani.
ui-sync-this-computer = Ovo računalo
ui-sync-seen = Posljednja sinkronizacija: { $when }
ui-sync-remove-ask = Ukloniti računalo „{ $name }“ iz sinkronizacije? Prestat će sinkronizirati pri sljedećem pokušaju. Da biste ga ponovno sinkronizirali, na njemu još jednom postavite sinkronizaciju.
ui-sync-loading = Čitanje…
ui-sync-history-title = Povijest
ui-sync-history-note = Kad su promjene s različitih računala u sukobu, sinkronizacija zadržava jednu verziju. Zamijenjene vrijednosti prikazuju se ovdje; vratite neku da biste je ponovno koristili. Lozinke, podaci za prijavu i privatni ključevi ovdje se ne čuvaju.
ui-sync-history-empty = Nijedna promjena nije zamijenjena.
ui-sync-history-row = Izvor: { $source }, { $when }
ui-sync-restore = &Vrati
ui-sync-restore-points = Točke vraćanja
ui-sync-restore-points-note = Točke vraćanja spremaju vaše račune i postavke prije nego što sinkronizacija ukloni stavke s ovog računala. Otvorite točku da biste odabrali što vratiti.
ui-sync-restore-points-empty = Još ih nema.
ui-sync-open-point = &Otvori…
# Set Up Sync on Windows: back from its second step to the first, as a wizard's Back button
win-sync-back = &Natrag
ui-language-label = &Jezik:
ui-restart-note = Ponovno pokrenite Inbox Classic da biste promijenili jezik.
ui-restart-ask = Odabrani jezik ({ $language }) primijenit će se nakon ponovnog pokretanja programa Inbox Classic. Želite li sada ponovno pokrenuti program?
ui-notify-new-mail = &Obavijesti me kad stigne nova pošta
ui-new-folder-title = Nova mapa
ui-rename-folder-title = Preimenovanje mape
ui-delete-folder-question = Izbrisati mapu „{ $folder }“ s njezinim porukama i mapama u njoj? Briše se i na poslužitelju.
ui-properties = Svo&jstva
ui-account-sync = Pošalji i p&rimi
ui-account-properties = Svo&jstva...
ui-account-properties-of = Svojstva ra&čuna...
ui-account-move-up = Premjesti &gore
ui-account-move-down = Premjesti &dolje
ui-menu-open = Ot&vori
ui-menu-flag = &Zastavica
ui-menu-view-source = Prika&ži izvorni kod
# Context menu: the same action as cmd-unsubscribe, with its own access key.
ui-menu-unsubscribe = Otkaži pretp&latu na listu...
ui-save-attachments = Spremi privitke
ui-attachment-open = Otvori
ui-attachment-save-as = Spremi kao...
ui-attachment-save-all = Spremi sve...
ui-attachment-show-in-message = Prikaži u poruci
ui-attachments-strip = Privici
ui-attachment-note-title = Otvaranje ove datoteke
ui-attachment-program-tip = Otvaranje je isključeno za ovu vrstu datoteke: može pokretati programe. Spremite je pa je sami otvorite.
ui-clear-flag = &Ukloni zastavicu
ui-button-move = &Premjesti
ui-button-copy = &Kopiraj
ui-find-folder = Pronađi mapu
ui-new-folder-in = Nova će se mapa stvoriti unutar mape { $folder }.
ui-outbox-send-all = Pošalji &sve sada
ui-yes = Da
ui-no = Ne
ui-try-again = Pokušaj ponovno
ui-remove = Uk&loni
ui-signature-of = Potpis: { $account }
ui-sign-in-with = Prijava putem usluge { $provider }
ui-sign-in-in-browser-yours = Prijavite se na svoj račun u prozoru preglednika koji se otvorio, a zatim se vratite ovamo.
ui-browser-sign-in-server = { $server } (prijava putem preglednika)
ui-dont-allow = Nemoj dopustiti
ui-allow = &Dopusti
ui-dont-send = Nemoj poslati
ui-dont-unsubscribe = Nemoj otkazati pretplatu
ui-edit-first = Najprije &uredi
ui-new-address = Nova adresa
ui-turn-away = &Odbij
ui-clear-agent-log = Očistiti povijest aktivnosti agenata?
ui-clear-agent-log-detail = Time se neće poništiti promjene koje su agenti napravili.
ui-let-agents-connect = &Dopusti AI agentima povezivanje s programom Inbox Classic
ui-change-button = Promijeni…
ui-undo-button = Poništi
# Tools > AI Agents: takes back everything the selected program did in a span the user picks
ui-undo-since-button = Poništi promjene iz razdoblja…
ui-undo-since-span = Poništi ono što je ovaj program napravio:
ui-take-back = Poništi
ui-rules-title = Pravila za poruke
ui-rules-intro = Pravila obrađuju nove poruke u mapi Ulazna pošta dok Inbox Classic radi. Pravila čije uvjete poruka ispunjava izvršavaju se redoslijedom na popisu. Kad pravilo premjesti poruku iz mape Ulazna pošta, na nju se više ne primjenjuju druga pravila.
ui-rules-none = Još nema pravila. Kliknite Novo da biste ga stvorili.
ui-rule-new = &Novo...
ui-rule-edit = &Uredi...
ui-rule-delete-button = Iz&briši
ui-rule-title = Pravilo za poruke
ui-rule-name = Naziv:
ui-rule-account = Račun:
ui-rule-all-accounts = Svi računi
ui-rule-query = Kriteriji pretraživanja:
ui-rule-query-hint = Koristite izraze za pretraživanje kao što su from:ana@example.com, subject:račun ili list:news.example.com, kao u okviru za pretraživanje.
ui-rule-count = { $count ->
    [one] { $count } poruka u mapi Ulazna pošta trenutačno odgovara ovim kriterijima.
    [few] { $count } poruke u mapi Ulazna pošta trenutačno odgovaraju ovim kriterijima.
   *[other] { $count } poruka u mapi Ulazna pošta trenutačno odgovara ovim kriterijima.
}
ui-rule-show = &Prikaži
ui-rule-actions = Radnje:
ui-rule-move = Pre&mjesti je u:
ui-rule-mark-read = Označi je kao p&ročitanu
ui-rule-flag = Označi je &zastavicom
ui-rule-archive = &Arhiviraj je
ui-rule-junk = Premjesti je u &Neželjenu e-poštu
ui-rule-delete = &Izbriši je
ui-rule-quiet = Nemoj me &obavijestiti o njoj
ui-rule-apply-now = Primijeni ga i na poruke koje su već u mapi &Ulazna pošta
ui-rule-delete-ask = Izbrisati pravilo „{ $name }“?
ui-create-rule = Stvori pravilo...
ui-rules-applied = { $count ->
    [one] Vaša su pravila obradila { $count } poruku
    [few] Vaša su pravila obradila { $count } poruke
   *[other] Vaša su pravila obradila { $count } poruka
}
ui-col-rule-matches = Kriteriji
ui-clear-button = Oči&sti
ui-how-to-connect = Kako povezati agenta…
ui-agent-programs = Programi čiji su agenti zatražili pristup vašoj pošti
ui-what-agents-did = Aktivnost agenata
ui-restart-now = &Ponovno pokreni sada
ui-restart-later = &Kasnije

## The Address Book (Tools > Address Book), Contact and Group Properties, Select Recipients

ui-tb-new-contact = Novi kontakt
ui-tb-new-group = Nova grupa
ui-tb-properties = Svojstva
ui-tb-write-to = Napiši poruku
ui-menu-new-contact = Novi &kontakt...
ui-menu-new-group = Nova &grupa...
ui-menu-write-to = &Napiši poruku
ui-menu-delete = &Izbriši
ui-book-find-hint = Upišite ime ili adresu e-pošte
ui-book-all-contacts = Svi kontakti
ui-col-phone = Telefon
ui-book-empty = Adresar je prazan. Kliknite Novi kontakt da biste nekoga dodali ili uvezite datoteku vCard ili CSV iz izbornika Datoteka.
ui-book-no-match = Nijedan kontakt ne odgovara upitu „{ $words }“.
ui-book-delete-ask = { $count ->
    [1] Izbrisati ovaj kontakt iz Adresara?
   *[other] Izbrisati ove kontakte ({ $count }) iz Adresara?
}
ui-group-delete-ask = Izbrisati grupu „{ $name }“? Osobe u njoj ostaju u Adresaru.
ui-book-no-address = Kontakt { $name } nema adresu e-pošte.
ui-new-contact-title = Novi kontakt
ui-contact-title = Svojstva: { $name }
ui-contact-first = Ime:
ui-contact-last = Prezime:
ui-contact-display = Ime za prikaz:
ui-contact-nickname = Nadimak:
ui-contact-company = Tvrtka:
ui-contact-addresses = Adrese e-pošte:
ui-contact-address-hint = Upišite adresu e-pošte
ui-contact-add = &Dodaj
ui-contact-set-default = Postavi kao &zadanu
ui-contact-default = { $address } (zadana)
ui-contact-phones = Telefonski brojevi:
ui-phone-home = Kućni
ui-phone-work = Poslovni
ui-phone-mobile = Mobilni
ui-phone-other = Drugi
ui-contact-notes = Bilješke:
ui-contact-name-needed = Upišite ime ili adresu e-pošte kontakta.
ui-contact-address-invalid = „{ $address }“ nije valjana adresa e-pošte.
ui-contact-not-saved = Kontakt nije moguće spremiti: { $reason }
ui-new-group-title = Nova grupa
ui-group-title = Svojstva: { $name }
ui-group-name = Naziv grupe:
ui-group-members = Članovi:
ui-group-select-members = &Odaberi članove...
ui-group-new-member = Dodajte adresu e-pošte koja nije u Adresaru:
ui-group-name-needed = Upišite naziv grupe.
ui-group-not-saved = Grupu nije moguće spremiti: { $reason }
ui-group-members-count = { $count ->
    [one] { $count } član
    [few] { $count } člana
   *[other] { $count } članova
}
ui-select-recipients = Odabir primatelja
ui-select-members = Odabir članova grupe
ui-pick-intro = Upišite ime ili ga odaberite s popisa:
ui-pick-recipients = Primatelji poruke:
ui-pick-members = Članovi grupe:
ui-pick-to = &Za →
ui-pick-cc = &Kopija →
ui-pick-bcc = &Skrivena kopija →
ui-pick-add = &Dodaj →
ui-pick-tip = Odaberite primatelje iz Adresara
ui-filter-address-books = Adresari (vCard, CSV)
ui-filter-vcard = Datoteke vCard
ui-book-export-name = Adresar
ui-book-imported = { $added ->
    [one] Dodan je { $added } kontakt
    [few] Dodana su { $added } kontakta
   *[other] Dodano je { $added } kontakata
}, { $skipped ->
    [one] preskočen je { $skipped } kontakt koji je već u Adresaru.
    [few] preskočena su { $skipped } kontakta koja su već u Adresaru.
   *[other] preskočeno je { $skipped } kontakata koji su već u Adresaru.
}
ui-book-not-imported = Adresar nije moguće uvesti: { $reason }
ui-book-exported = { $count ->
    [one] { $count } kontakt spremljen je u datoteku { $file }.
    [few] { $count } kontakta spremljena su u datoteku { $file }.
   *[other] { $count } kontakata spremljeno je u datoteku { $file }.
}
ui-book-not-exported = Adresar nije moguće spremiti: { $reason }
ui-code-copied = Kôd je kopiran
ui-codes-in-notifications = Pri&kaži kodove za prijavu u obavijestima o novoj pošti
# review: new
ui-check-updates-automatically = &Automatski traži ažuriranja
ui-tool-unread-only = Nepročitano
ui-no-unread = Ovdje nema nepročitanih poruka.
ui-pictures-always-sender = Uvijek preuzmi slike ovog pošiljatelja: { $sender }
ui-pictures-always-domain = Uvijek preuzmi slike od svih s domene { $domain }
ui-pictures-unconfirmed = Domenu pošiljatelja ({ $domain }) nije moguće potvrditi, pa se slike u ovoj poruci ne preuzimaju automatski.
ui-pictures-always-option = Pre&uzimaj slike u svim porukama
ui-pictures-always-warning = Pošiljatelji tada mogu vidjeti kada čitate njihove poruke.
ui-protection-details = &Pojedinosti...
ui-protection-details-title = Sigurnosne pojedinosti
ui-download-heading = Preuzimanje
ui-download-ahead = &Unaprijed preuzimaj poruke:
ui-download-ahead-recent = Poruke iz posljednjih 30 dana veličine do 1 MB
ui-download-ahead-all = Sve poruke
ui-download-ahead-never = Samo pri otvaranju
ui-download-limit = &Ograničenje pohrane po računu:
ui-send-delay = Odgoda prije &slanja:
ui-send-delay-note = Tijekom odbrojavanja slanje možete otkazati naredbom Poništi. Ta mogućnost prestaje kad odbrojavanje završi, čak i ako poruka još čeka na slanje.
ui-settings-appearance = Svijetli i tamni način
ui-appearance-label = &Izgled:
ui-appearance-system = Zadano u sustavu
ui-appearance-light = Svijetli
ui-appearance-dark = Tamni
ui-dark-messages = Prikazuj poruke &na tamnoj pozadini u tamnom načinu
ui-preview-show = Prikaži pr&ivitke u porukama
ui-preview-show-note = Prikazuje slike i prve stranice PDF datoteka nakon teksta poruke. Inbox Classic sam izrađuje preglede bez pokretanja skripti ili drugog aktivnog sadržaja iz datoteka.
ui-preview-pdfs = Prikaži PDF &datoteke u porukama
ui-sending-in = Poruka { $subject } šalje se za { $count ->
    [one] { $count } sekundu
    [few] { $count } sekunde
   *[other] { $count } sekundi
}
ui-send-undone = Poruka { $subject } nije poslana. Ponovno je otvorena za uređivanje.
ui-send-too-late = Slanje se više ne može poništiti: { $subject }.
ui-outbox-status-undo = Planirano slanje u { $time }
ui-download-note = Unaprijed preuzete poruke otvaraju se odmah. Kad se prekorači ograničenje pohrane, uklanjaju se najstarije lokalne kopije teksta poruka. Skice i poruke otvorene od pokretanja programa ostaju spremljene. Poruke na poslužitelju mogu se ponovno preuzeti kad ih otvorite.
ui-attachment-downloading = Preuzimanje ove poruke nije završeno. Pokušajte ponovno kad preuzimanje završi.
ui-trusted-senders-button = P&ouzdani pošiljatelji...
ui-trusted-senders-title = Pouzdani pošiljatelji
ui-trusted-senders-note = Slike u porukama ovih pošiljatelja preuzimaju se automatski kad vaš davatelj usluge e-pošte potvrdi domenu pošiljatelja.
ui-trusted-everyone-at = Svi s domene { $domain }
ui-trusted-senders-empty = Još nije dodan nijedan pouzdani pošiljatelj.
ui-search-encrypted = Pretraži &šifrirane poruke
ui-search-encrypted-note = Ako je dostupan odgovarajući privatni ključ, Inbox Classic može dešifrirati preuzete ili otvorene poruke na ovom računalu. Tada možete pretraživati tekst, a popis prikazuje početak teksta i predmet iz šifriranog dijela, ako je ondje naveden. Dešifrirani sadržaj sprema se nešifriran u lokalni indeks pretraživanja. AI agenti ne mogu pretraživati taj sadržaj. Isključivanjem ove postavke dešifrirani sadržaj uklanja se iz indeksa.
ui-pgp-keyserver = &Traži ključeve na keys.openpgp.org
ui-pgp-keyserver-note = Pri traženju ključa prema adresi e-pošte najprije se pretražuje domena te adrese. Po potrebi adresa se šalje na keys.openpgp.org. Ako tražite prema otisku ili identifikatoru ključa, šalje se taj identifikator umjesto adrese.
ui-eml-default = Otvaraj &datoteke .eml u programu Inbox Classic
ui-eml-default-done = Inbox Classic sada otvara datoteke .eml.
ui-eml-default-failed = Inbox Classic nije moguće postaviti kao zadanu aplikaciju za datoteke .eml: { $reason }
ui-folders = Mape
ui-sorted-by = Sortirano po: { $field }
ui-layout-label = &Raspored:
ui-columns-note = Prozor je dovoljno širok za raspored u stupcima. Raspored možete promijeniti u izborniku Prikaz > Raspored.
ui-row-unread = Nepročitano
ui-row-flagged = Označeno zastavicom
ui-row-attachments = Ima privitke
ui-row-encrypted = Šifrirano
ui-row-signed = Potpisano
ui-row-messages = { $count ->
    [one] { $count } poruka
    [few] { $count } poruke
   *[other] { $count } poruka
}
ui-list-pictures = Prikazuj &slike pošiljatelja na popisu poruka
ui-list-pictures-note = U rasporedu sa stupcima prikazuju se logotipi robnih marki ili slike iz Adresara ako je domena pošiljatelja potvrđena. Ako slika nije dostupna, prikazuju se inicijali. Preuzeti logotipi spremaju se i ponovno koriste za druge poruke.
ui-card-picture = Slika:
ui-card-picture-choose = &Odaberi...
ui-picture-not-picture = Datoteka mora biti slika u formatu PNG ili JPEG.
ui-picture-too-large = Ova je slika prevelika. Odaberite sliku od najviše 10 MB, širine i visine najviše 8000 piksela.

## Encryption keys (Tools > Encryption Keys, Account Properties > Security, a contact's key)
ui-keys-title = Ključevi za šifriranje
ui-keys-intro = Svojim ključevima digitalno potpisujete poruke i dešifrirate poštu poslanu vama. Ključevima kontakata provjeravate njihove digitalne potpise i šifrirate poruke koje im šaljete.
ui-keys-empty = Još nema ključeva. Kliknite Novi ključ da biste stvorili svoj ili Uvezi da biste dodali ključ koji već imate.
ui-keys-col-name = Ime
ui-keys-col-address = Adresa
ui-keys-col-kind = Vrsta
ui-keys-col-status = Stanje
ui-keys-kind-own = Vaš ključ
ui-keys-kind-contact = Ključ kontakta
ui-keys-status-verified = { $status }, vlasništvo potvrđeno
ui-keys-new = &Novi ključ...
ui-keys-import = &Uvezi...
ui-keys-export = &Izvezi...
ui-keys-backup = Sigurnosna &kopija...
ui-keys-verify = &Provjeri...
ui-keys-new-title = Novi ključ
ui-keys-new-for = Stvori ključ za:
ui-keys-new-make = &Stvori ključ
ui-keys-no-account = Najprije dodajte račun e-pošte: ključ se stvara za adrese računa.
ui-keys-memory-only = Lozinke se čuvaju samo u memoriji, pa se privatni ključ koji sada stvorite ili uvezete neće moći koristiti nakon zatvaranja programa Inbox Classic.
ui-keys-backup-offer = Vaš je novi ključ spreman. Spremiti sada njegovu sigurnosnu kopiju? Ako se ovo računalo izgubi ili vrati na tvorničke postavke, ključ se može vratiti samo iz sigurnosne kopije.
ui-keys-backup-now = &Spremi sigurnosnu kopiju...
ui-keys-later = &Kasnije
ui-keys-backup-title = Sigurnosna kopija ključa
ui-keys-backup-intro = Sigurnosna kopija zaštićena je pristupnom frazom. Datoteku i pristupnu frazu čuvajte na različitim sigurnim mjestima: za vraćanje ključa trebate oboje.
ui-keys-passphrase = &Pristupna fraza:
ui-keys-passphrase-again = &Upišite je ponovno:
ui-keys-passphrase-differ = Pristupne fraze nisu iste.
ui-keys-passphrase-short = Koristite pristupnu frazu od najmanje 8 znakova.
ui-keys-backup-saved = Sigurnosna kopija je spremljena.
ui-keys-import-title = Uvoz ključa
ui-keys-import-passphrase = Ovaj privatni ključ zaštićen je pristupnom frazom. Upišite je da biste uvezli ključ:
ui-keys-file-filter = Ključevi OpenPGP
ui-keys-use-for = Koristiti ovaj ključ za adrese { $addresses }? Njime ćete moći digitalno potpisivati poruke s tih adresa i ovdje čitati poštu šifriranu tim ključem.
ui-keys-use = &Koristi ga
ui-keys-not-now = &Ne sada
ui-keys-remove-own = Ukloniti svoj ključ { $fingerprint }? Za ponovno dešifriranje pošte potreban je odgovarajući privatni ključ. Sačuvajte sigurnosnu kopiju kako biste ga mogli ponovno uvesti. Već dešifrirani sadržaj u indeksu pretraživanja neće se ukloniti.
ui-keys-remove-contact = Ukloniti ključ { $name }? Dok ga ponovno ne dodate, nećete moći provjeravati potpise izrađene tim ključem ni koristiti ga za šifriranje poruka.
ui-key-properties-title = Svojstva ključa
ui-key-names = Imena:
ui-key-fingerprint = Otisak ključa:
ui-key-status = Stanje:
ui-key-created = Stvoren:
ui-key-expires = Istječe:
ui-key-never = Nikad
ui-key-algorithm = Algoritam:
ui-key-source = Izvor:
ui-key-addresses = Adrese:
ui-key-address-verified = { $address } (vlasništvo potvrđeno)
ui-key-address-not-verified = { $address } (vlasništvo nije potvrđeno)
ui-verify-title = Provjera ključa
ui-verify-intro = Provjeravate ključ { $name }. Zamolite njegova vlasnika da vam uživo ili telefonom pročita otisak ključa iz svoje aplikacije. Ne uspoređujte ga s otiskom poslanim e-poštom: tko može zamijeniti ključ, može zamijeniti i taj otisak.
ui-verify-fingerprint = Otisak ključa koji imate:
ui-verify-marks = { $count ->
    [0] Ovaj ključ nema adrese e-pošte. Možete usporediti otiske, ali potvrdu vlasništva nije moguće spremiti.
    [1] Najprije provjerite pripada li adresa { $addresses } toj osobi. Ako se otisci podudaraju i adresa je njezina, kliknite Podudaraju se da biste potvrdili vlasništvo ključa za tu adresu. Inače kliknite Razlikuju se.
   *[other] Najprije provjerite pripadaju li sve ove adrese toj osobi: { $addresses }. Ako se otisci podudaraju i sve su adrese njezine, kliknite Podudaraju se da biste potvrdili vlasništvo ključa za te adrese. Inače kliknite Razlikuju se.
}
ui-verify-match = &Podudaraju se
ui-verify-differ = &Razlikuju se
ui-verify-differs = Ključ { $name } koji imate razlikuje se od ključa te osobe. Uklonite ga i ponovno zatražite ključ od nje.
ui-verify-unmark = Označi kao &neprovjereno
ui-account-security = Sigurnost
ui-account-security-intro = Ključ vam omogućuje digitalno potpisivanje poruka i primanje šifrirane pošte.
ui-account-key = &Ključ za ovaj račun:
ui-account-key-none = Nema
ui-account-key-new = &Novi ključ...
ui-account-autocrypt = &Šalji moj javni ključ uz moje poruke (Autocrypt)
ui-contact-key = Ključevi za šifriranje:
ui-contact-key-use-new = Koristi &novi ključ
ui-contact-key-keep = Zadrži &trenutačni
ui-recipient-keys-title = Ključevi primatelja
ui-recipient-col-recipient = Primatelj
ui-recipient-col-key = Ključ
ui-recipient-find-key = &Pronađi ključ
ui-recipient-remove = &Ukloni iz poruke
ui-send-unencrypted = Pošalji &bez šifriranja
ui-compose-make-key = &Stvori ključ...
ui-compose-show-keys = &Ključevi za šifriranje...
ui-compose-encrypt-off = &Isključi šifriranje
ui-compose-keep-encrypted = &Zadrži šifriranje
ui-setup-export-title = Izvoz postavki i računa
ui-setup-import-title = Uvoz postavki i računa
ui-setup-export-intro = Odaberite što želite prenijeti na drugo računalo. Datoteka ne sadrži poruke, ni one iz mape Izlazna pošta. Na drugom računalu mogu se preuzeti samo poruke koje su još na poslužitelju.
ui-setup-use-passphrase = &Zaštiti datoteku pristupnom frazom
ui-setup-passphrase-note = Pristupna fraza šifrira datoteku i omogućuje uključivanje spremljenih podataka za prijavu i odabranih privatnih ključeva kojima program može pristupiti. Bez te zaštite morat ćete se ponovno prijaviti na račune na drugom računalu.
ui-setup-export-button = &Izvezi...
ui-setup-file-filter = Postavke i računi programa Inbox Classic
ui-setup-ask-passphrase = Ova je datoteka zaštićena pristupnom frazom. Upišite je da biste vidjeli što datoteka sadrži:
ui-setup-import-intro = Odaberite što želite uvesti. Računi koji su već na ovom računalu ostaju nepromijenjeni.
ui-setup-from = Spremio Inbox Classic { $version }, { $date }.
ui-setup-import-button = &Uvezi
ui-setup-done = Gotovo
ui-setup-first-run = Uvezi postavke i račune s drugog računala...
ui-first-run-other = Već koristite Inbox Classic na drugom računalu? Prenesite njegove račune i postavke ovamo.
ui-first-run-sync = Pridruži se sinkronizaciji…
ui-first-run-import = Uvezi iz datoteke…

ui-field-verifiers = Pouzdani izvori provjere pošiljatelja:
ui-attachment-import-key = Uvezi ključ...
ui-book-key-known = Ima ključ za šifriranje
ui-book-key-verified = Ima ključ za šifriranje s potvrđenim vlasništvom
ui-keys-publish = O&bjavi...
ui-keys-publish-ask = Želite li objaviti svoj javni ključ na keys.openpgp.org kako bi ga drugi mogli pronaći? Adrese u ključu: { $addresses }. Prije uvrštavanja u imenik svaku adresu treba potvrditi putem poveznice poslane na tu adresu.
ui-keys-publish-now = Objavi
ui-keys-paste = Uvezi iz &međuspremnika
ui-keys-paste-none = U međuspremniku nema ključa OpenPGP.
ui-contact-find-key = Pronađi &ključ
ui-reactions-label = Reakcije:
ui-reaction-open-email = Otvori poruku e-pošte s reakcijom
ui-reaction-show-as-email = Prikaži kao poruku e-pošte
ui-reaction-when = Reakcija: { $when }

cmd-sign-in-again = Pon&ovno se prijavi...
