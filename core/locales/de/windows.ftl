# Die Wörter der Fenster der Windows-App (app/src), Kennungen mit win- am Anfang. Platzhalter in { $Klammern } füllt die
# App; ein & markiert den Buchstaben eines Menüpunkts oder einer Schaltfläche (&& ist ein kaufmännisches Und).

## Das Hauptfenster

win-still-running-detail = Inbox Classic prüft im Hintergrund auf neue E-Mails. Klicken Sie zum Öffnen auf das Symbol. Zum Beenden öffnen Sie mit der rechten Maustaste das Symbolmenü.
win-default-app-not-installed = Inbox Classic ist nicht installiert und wird deshalb von Windows nicht als E-Mail-Programm aufgeführt. Installieren Sie Inbox Classic, um es als Standard auszuwählen.
win-default-app-settings = Windows öffnet die Einstellungen für Standard-Apps. Legen Sie dort Inbox Classic zum Öffnen von MAILTO-Links fest.
win-no-unread = Keine ungelesenen Nachrichten
win-unread-messages = { $count ->
    [one] { $count } ungelesene Nachricht
   *[other] { $count } ungelesene Nachrichten
}
win-print-failed = Die Nachricht konnte nicht gedruckt werden.
win-print-title-of = Drucken: { $subject }
win-no-bodies = Nachrichtentexte können nicht angezeigt werden.
win-webview-failed = WebView2 konnte nicht erstellt werden.
win-webview-missing = Die WebView2-Laufzeit ist nicht verfügbar.
win-list-loading = Wird geladen...

## Schaltflächen und Wörter vieler Fenster

win-delete-button = &Löschen
win-find-label = &Suchen:
win-save-as-button = S&peichern unter...
win-too-many-files = Zu viele Dateien auf einmal: Wählen Sie weniger aus.

## Das Fenster zum Schreiben

win-editor-failed = Nachrichten können nicht geschrieben werden.
win-ctrl-click-to-open = ({ $ctrl }+Klick zum Öffnen)
win-format-bold = Fett ({ $ctrl }+B)
win-format-italic = Kursiv ({ $ctrl }+I)
win-format-underline = Unterstrichen ({ $ctrl }+U)
win-format-link = Hyperlink ({ $ctrl }+K)
win-show-cc = &Cc
win-show-bcc = &Bcc
win-signature-title = Signatur: { $account }

## Die Ordner, die Nachrichtenliste und der Lesebereich

win-search-found-all = { $count ->
    [0] Keine Ergebnisse für „{ $words }“ in allen Ordnern
    [one] { $count } Ergebnis für „{ $words }“ in allen Ordnern
   *[other] { $count } Ergebnisse für „{ $words }“ in allen Ordnern
}
win-search-found-in = { $count ->
    [0] Keine Ergebnisse für „{ $words }“ in { $folder }
    [one] { $count } Ergebnis für „{ $words }“ in { $folder }
   *[other] { $count } Ergebnisse für „{ $words }“ in { $folder }
}
win-search-indexing = { $count ->
    [one] der Text von { $count } Nachricht wird noch indiziert
   *[other] der Text von { $count } Nachrichten wird noch indiziert
}
win-no-match-indexing = { $count ->
    [one] Der Text einer Nachricht wird noch indiziert. Weitere Suchergebnisse können hinzukommen.
   *[other] Die Texte von { $count } Nachrichten werden noch indiziert. Weitere Suchergebnisse können hinzukommen.
}
win-files = { $count ->
    [one] { $count } Datei
   *[other] { $count } Dateien
}
win-save-attachments = Anlagen &speichern...
win-files-not-saved = Nicht gespeicherte Dateien: { $failed } von { $count }.
win-new-folder-in-highlighted = Der neue Ordner wird im ausgewählten Ordner angelegt.
win-delete-folder-ask = Den Ordner „{ $folder }“ mit allen Nachrichten und Unterordnern löschen? Diese werden auch auf dem Server gelöscht.
win-rename = &Umbenennen...
win-messages-not-saved = Die Nachrichten konnten nicht gespeichert werden.
win-messages-not-forwarded = Die Nachrichten konnten nicht weitergeleitet werden.

## The Message Inspector (Message > Advanced > Inspect Message): the headings of its outline's columns, and the
## words in its Source tab's find box before anything is typed

win-inspector-column-part = Teil
win-inspector-column-type = Typ
win-inspector-column-encoding = Kodierung
win-inspector-column-size = Größe
win-inspector-column-details = Details
win-inspector-find-cue = Im Quelltext suchen

## Konten

win-sign-in-google = Mit Google anmelden
win-sign-in-microsoft = Mit Microsoft anmelden
win-next = &Weiter
win-your-account = Ihr Konto
win-browser-sign-in = (Anmeldung im Browser)
win-add = &Hinzufügen...
win-properties-button = &Eigenschaften...
win-signature-button = &Signatur...
win-sign-in-apps-button = &Anmelde-Apps...

## KI-Agenten

win-dont-allow = &Nicht erlauben
win-col-address = Adresse
win-never-written-to = Nie angeschrieben
win-book-find-label = Namen oder E-Mail-Adresse eingeben:
win-send = &Senden
win-dont-send = &Nicht senden
win-unsubscribe = &Abbestellen
win-dont-unsubscribe = &Nicht abbestellen
win-forget-program-ask = Gespeicherte Zugriffsrechte dieses Programms und den Aktivitätsverlauf seiner Agenten entfernen? Bei der nächsten Verbindung wird erneut um Erlaubnis gefragt. Das Programm selbst bleibt installiert.
win-clear-log-ask = Aktivitätsverlauf der Agenten löschen? Die vorgenommenen Änderungen werden dadurch nicht rückgängig gemacht.
win-agent-programs = &Programme, deren Agenten Zugriff auf Ihre E-Mails angefordert haben:
win-change = Ä&ndern...
# Tools > AI Agents: takes back everything the selected program did in a span the user picks
win-undo-since = Änderungen &zurücknehmen...
win-take-back = &Zurücknehmen
win-what-agents-did = &Aktivitätsverlauf der Agenten:
win-agent-reads = Lesezugriffe von { $from } bis { $to }:
win-agent-reads-hint = Wählen Sie oben einen Eintrag mit Lesezugriffen aus, um die Details anzuzeigen.

## Anmelde-Apps

win-built-in = (integriert)
win-edit = &Bearbeiten...

## The installer

win-installer-start = Inbox Classic starten
win-installer-welcome-new =
    Das E-Mail-Programm Inbox Classic { $version } wird installiert.

    Die Installation gilt nur für Ihr Benutzerkonto. Administratorrechte sind nicht erforderlich.
win-installer-welcome-same =
    Inbox Classic { $version } ist bereits installiert und wird erneut installiert.

    Ihre Konten und E-Mails bleiben erhalten.
win-installer-welcome-update =
    Inbox Classic wird von Version { $installed } auf Version { $version } aktualisiert.

    Falls das Programm geöffnet ist, wird es vorher geschlossen. Ihre Konten und E-Mails bleiben erhalten.
win-installer-older-ask = Inbox Classic { $installed } ist installiert und neuer als { $version }. Die ältere Version trotzdem installieren?
win-installer-still-running = Inbox Classic läuft noch. Schließen Sie es und versuchen Sie es erneut.
win-installer-remove-mail-ask = Auch alle lokalen Daten von Inbox Classic entfernen, einschließlich Konten, Nachrichten, Einstellungen, Kontakte und Schlüssel? Nachrichten auf den Servern und Einträge in der Windows-Anmeldeinformationsverwaltung bleiben erhalten.

## Updates (the installer's copy; the Microsoft Store and the other platforms update themselves)

# review: new
win-check-updates = &Nach Updates suchen...
# review: new
win-update-available-title = Inbox Classic { $version } ist verfügbar
# review: new
win-update-available = Sie haben Version { $current }. Laden Sie zum Aktualisieren das Installationsprogramm von der Seite der Version herunter und führen Sie es aus. Ihre E-Mails und Einstellungen bleiben erhalten.
# review: new
win-update-notify = Zum Herunterladen klicken.
# review: new
win-update-download = &Herunterladen
# review: new
win-update-current = Sie haben die neueste Version, Inbox Classic { $version }.
# review: new
win-update-failed = Es konnte nicht nach Updates gesucht werden. Prüfen Sie Ihre Internetverbindung und versuchen Sie es erneut.
