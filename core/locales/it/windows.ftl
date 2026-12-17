# The words of the Windows app's own windows (app/src), ids starting with win-. Placeables in { $braces } are filled in
# by the app; an & marks a menu or button letter (&& is an ampersand).

## The main window

win-still-running-detail = Inbox Classic continua a verificare la presenza di nuova posta in background. Fai clic sull’icona per aprirlo. Per uscire, fai clic con il pulsante destro sull’icona e usa il menu.
win-default-app-not-installed = Questa copia di Inbox Classic non è stata installata, quindi Windows non la elenca tra le app di posta. Installala per poterla scegliere.
win-default-app-settings = Windows aprirà le impostazioni App predefinite. Scegli Inbox Classic per aprire i collegamenti MAILTO.
win-no-unread = Nessun messaggio da leggere
win-unread-messages = { $count ->
    [one] 1 messaggio da leggere
   *[other] { $count } messaggi da leggere
}
win-print-failed = Non è stato possibile stampare il messaggio.
win-print-title-of = Stampa: { $subject }
win-no-bodies = Non è possibile mostrare il testo dei messaggi.
win-webview-failed = Non è stato possibile inizializzare WebView2.
win-webview-missing = Il runtime WebView2 non è disponibile.
win-list-loading = Caricamento...

## Buttons and words used in many windows

win-delete-button = &Elimina
win-find-label = &Trova:
win-save-as-button = Salva su &file...
win-too-many-files = Troppi file in una volta: scegline meno.

## The compose window

win-editor-failed = Non è possibile scrivere messaggi.
win-ctrl-click-to-open = ({ $ctrl }+clic per aprire)
win-format-bold = Grassetto ({ $ctrl }+B)
win-format-italic = Corsivo ({ $ctrl }+I)
win-format-underline = Sottolineato ({ $ctrl }+U)
win-format-link = Collegamento ipertestuale ({ $ctrl }+K)
win-show-cc = &Cc
win-show-bcc = Cc&n
win-signature-title = Firma: { $account }

## The folders, the message list and the reading pane

win-search-found-all = { $count ->
    [0] Nessun risultato per “{ $words }” in tutte le cartelle
    [one] { $count } risultato per “{ $words }” in tutte le cartelle
   *[other] { $count } risultati per “{ $words }” in tutte le cartelle
}
win-search-found-in = { $count ->
    [0] Nessun risultato per “{ $words }” in { $folder }
    [one] { $count } risultato per “{ $words }” in { $folder }
   *[other] { $count } risultati per “{ $words }” in { $folder }
}
win-search-indexing = { $count ->
    [one] indicizzazione del testo di { $count } messaggio in corso
   *[other] indicizzazione del testo di { $count } messaggi in corso
}
win-no-match-indexing = { $count ->
    [one] Il testo di { $count } messaggio è ancora in fase di indicizzazione, quindi presto potrebbero comparire altri risultati.
   *[other] Il testo di { $count } messaggi è ancora in fase di indicizzazione, quindi presto potrebbero comparire altri risultati.
}
win-files = { $count ->
    [one] { $count } file
   *[other] { $count } file
}
win-save-attachments = &Salva allegati...
win-files-not-saved = File non salvati: { $failed } su { $count }.
win-new-folder-in-highlighted = La nuova cartella verrà creata all’interno della cartella selezionata.
win-delete-folder-ask = Eliminare la cartella “{ $folder }” con i suoi messaggi e le cartelle che contiene? Verrà eliminata anche sul server.
win-rename = &Rinomina...
win-messages-not-saved = Non è stato possibile salvare i messaggi.
win-messages-not-forwarded = Non è stato possibile inoltrare i messaggi.

## The Message Inspector (Message > Advanced > Inspect Message): the headings of its outline's columns, and the
## words in its Source tab's find box before anything is typed

win-inspector-column-part = Parte
win-inspector-column-type = Tipo
win-inspector-column-encoding = Codifica
win-inspector-column-size = Dimensione
win-inspector-column-details = Dettagli
win-inspector-find-cue = Trova nell’origine

## Accounts

win-sign-in-google = Accedi con Google
win-sign-in-microsoft = Accedi con Microsoft
win-next = &Avanti
win-your-account = il tuo account
win-browser-sign-in = (accesso dal browser)
win-add = A&ggiungi...
win-properties-button = &Proprietà...
win-signature-button = &Firma...
win-sign-in-apps-button = &App di accesso...

## AI agents

win-dont-allow = &Non consentire
win-col-address = Indirizzo
win-never-written-to = Nessun messaggio inviato
win-book-find-label = Digita un nome o un indirizzo e-mail:
win-send = &Invia
win-dont-send = &Non inviare
win-unsubscribe = &Annulla iscrizione
win-dont-unsubscribe = &Non annullare l’iscrizione
win-forget-program-ask = Rimuovere questo programma dall’elenco, insieme alle sue autorizzazioni e alla cronologia delle attività dei suoi agenti? Alla prossima connessione ti verrà chiesta di nuovo l’autorizzazione.
win-clear-log-ask = Cancellare la cronologia delle attività degli agenti? Le modifiche fatte dagli agenti non verranno annullate.
win-agent-programs = &Programmi i cui agenti hanno chiesto l’accesso alla tua posta:
win-change = &Modifica...
# Tools > AI Agents: takes back everything the selected program did in a span the user picks
win-undo-since = Annulla mo&difiche del periodo...
win-take-back = Annulla &modifiche
win-what-agents-did = At&tività degli agenti:
win-agent-reads = Cosa è stato letto dalle { $from } alle { $to }:
win-agent-reads-hint = Seleziona una riga del registro delle letture qui sopra per vedere i dettagli.

## Sign-in apps

win-built-in = (integrata)
win-edit = &Modifica...

## The installer

# the installer's own words (installer/inbox-classic.nsi), made into installer/languages.nsh by the build;
# { $version } and { $installed } are version numbers, 0.18.0
win-installer-start = Avvia Inbox Classic
win-installer-welcome-new =
    Verrà installato Inbox Classic { $version }, un programma di posta elettronica.

    Non servono privilegi di amministratore: il programma verrà installato solo per il tuo account utente di Windows.
win-installer-welcome-same =
    Inbox Classic { $version } è già installato. Verrà installato di nuovo.

    I tuoi account e la tua posta verranno conservati.
win-installer-welcome-update =
    Inbox Classic { $installed } verrà aggiornato alla versione { $version }.

    Se è in esecuzione, verrà prima chiuso. I tuoi account e la tua posta verranno conservati.
win-installer-older-ask = È installato Inbox Classic { $installed }, più recente di { $version }. Installare comunque la versione precedente?
win-installer-still-running = Inbox Classic è ancora in esecuzione. Chiudilo e riprova.
win-installer-remove-mail-ask = Rimuovere tutti i dati locali di Inbox Classic, inclusi account, messaggi in Posta in uscita, posta scaricata, contatti, chiavi e impostazioni? La posta sui server verrà conservata. Le voci in Gestione credenziali di Windows non verranno eliminate.

## Updates (the installer's copy; the Microsoft Store and the other platforms update themselves)

# review: new
win-check-updates = &Controlla aggiornamenti...
# review: new
win-update-available-title = Inbox Classic { $version } è disponibile
# review: new
win-update-available = Hai la versione { $current }. Per aggiornare, scarica il programma di installazione dalla pagina della versione ed eseguilo. La posta e le impostazioni vengono mantenute.
# review: new
win-update-notify = Fai clic per scaricarlo.
# review: new
win-update-download = &Scarica
# review: new
win-update-current = Hai la versione più recente, Inbox Classic { $version }.
# review: new
win-update-failed = Impossibile cercare aggiornamenti. Controlla la connessione a Internet e riprova.
