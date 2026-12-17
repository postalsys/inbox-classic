# Les mots des fenêtres de l'application Windows (app/src), identifiants commençant par win-. L'application remplit les
# éléments entre { $accolades } ; un & marque la lettre d'un élément de menu ou d'un bouton (&& est une esperluette).

## La fenêtre principale

win-still-running-detail = Inbox Classic continue de relever le courrier en arrière-plan. Cliquez sur son icône pour l'ouvrir. Pour quitter l'application, ouvrez le menu de l'icône avec le bouton droit.
win-default-app-not-installed = Inbox Classic n'est pas installé et ne figure donc pas dans la liste des applications de messagerie de Windows. Installez-le pour le choisir comme application par défaut.
win-default-app-settings = Windows ouvre les paramètres des applications par défaut. Choisissez Inbox Classic pour ouvrir les liens MAILTO.
win-no-unread = Aucun message non lu
win-unread-messages = { $count ->
    [one] { $count } message non lu
   *[other] { $count } messages non lus
}
win-print-failed = Le message n'a pas pu être imprimé.
win-print-title-of = Imprimer : { $subject }
win-no-bodies = Le contenu des messages ne peut pas être affiché.
win-webview-failed = La création du WebView2 a échoué.
win-webview-missing = Le runtime WebView2 n'est pas disponible.
win-list-loading = Chargement...

## Boutons et mots de plusieurs fenêtres

win-delete-button = &Supprimer
win-find-label = &Rechercher :
win-save-as-button = Enregistrer so&us...
win-too-many-files = Trop de fichiers à la fois : choisissez-en moins.

## La fenêtre de rédaction

win-editor-failed = Les messages ne peuvent pas être rédigés.
win-ctrl-click-to-open = ({ $ctrl }+clic pour ouvrir)
win-format-bold = Gras ({ $ctrl }+B)
win-format-italic = Italique ({ $ctrl }+I)
win-format-underline = Souligné ({ $ctrl }+U)
win-format-link = Lien hypertexte ({ $ctrl }+K)
win-show-cc = &Cc
win-show-bcc = Cc&i
win-signature-title = Signature : { $account }

## Les dossiers, la liste des messages et le volet de lecture

win-search-found-all = { $count ->
    [0] Aucun résultat pour « { $words } » dans tous les dossiers
    [one] { $count } résultat pour « { $words } » dans tous les dossiers
   *[other] { $count } résultats pour « { $words } » dans tous les dossiers
}
win-search-found-in = { $count ->
    [0] Aucun résultat pour « { $words } » dans { $folder }
    [one] { $count } résultat pour « { $words } » dans { $folder }
   *[other] { $count } résultats pour « { $words } » dans { $folder }
}
win-search-indexing = { $count ->
    [one] indexation du texte de { $count } message en cours
   *[other] indexation du texte de { $count } messages en cours
}
win-no-match-indexing = { $count ->
    [one] Le texte de { $count } message est encore en cours d'indexation, d'autres résultats peuvent donc apparaître bientôt.
   *[other] Le texte de { $count } messages est encore en cours d'indexation, d'autres résultats peuvent donc apparaître bientôt.
}
win-files = { $count ->
    [one] { $count } fichier
   *[other] { $count } fichiers
}
win-save-attachments = &Enregistrer les pièces jointes...
win-files-not-saved = Fichiers non enregistrés : { $failed } sur { $count }.
win-new-folder-in-highlighted = Le nouveau dossier sera créé dans le dossier sélectionné.
win-delete-folder-ask = Supprimer le dossier « { $folder } », tous ses messages et ses sous-dossiers ? Ils seront également supprimés du serveur.
win-rename = &Renommer...
win-messages-not-saved = Les messages n'ont pas pu être enregistrés.
win-messages-not-forwarded = Les messages n'ont pas pu être transférés.

## The Message Inspector (Message > Advanced > Inspect Message): the headings of its outline's columns, and the
## words in its Source tab's find box before anything is typed

win-inspector-column-part = Partie
win-inspector-column-type = Type
win-inspector-column-encoding = Encodage
win-inspector-column-size = Taille
win-inspector-column-details = Détails
win-inspector-find-cue = Rechercher dans la source

## Comptes

win-sign-in-google = Se connecter avec Google
win-sign-in-microsoft = Se connecter avec Microsoft
win-next = &Suivant
win-your-account = votre compte
win-browser-sign-in = (connexion par le navigateur)
win-add = &Ajouter...
win-properties-button = &Propriétés...
win-signature-button = Si&gnature...
win-sign-in-apps-button = Applications de &connexion...

## Agents d'IA

win-dont-allow = &Ne pas autoriser
win-col-address = Adresse
win-never-written-to = Jamais écrit
win-book-find-label = Tapez un nom ou une adresse e-mail :
win-send = &Envoyer
win-dont-send = &Ne pas envoyer
win-unsubscribe = &Se désabonner
win-dont-unsubscribe = &Ne pas se désabonner
win-forget-program-ask = Supprimer ce programme de la liste, ses autorisations et l'historique de ses agents ? Une autorisation vous sera de nouveau demandée à la prochaine connexion.
win-clear-log-ask = Effacer l'historique des agents ? Les modifications effectuées ne seront pas annulées.
win-agent-programs = &Programmes dont les agents ont demandé à utiliser votre courrier :
win-change = &Modifier...
# Tools > AI Agents: takes back everything the selected program did in a span the user picks
win-undo-since = Annuler &depuis...
win-take-back = &Annuler
win-what-agents-did = &Historique des agents :
win-agent-reads = Ce qui a été lu de { $from } à { $to } :
win-agent-reads-hint = Sélectionnez ci-dessus une ligne de lectures pour voir ce qui a été lu.

## Applications de connexion

win-built-in = (intégrée)
win-edit = &Modifier...

## The installer

win-installer-start = Démarrer Inbox Classic
win-installer-welcome-new =
    Inbox Classic { $version }, un logiciel de messagerie, va être installé.

    L’installation concerne uniquement votre compte utilisateur. Aucun droit d’administrateur n’est nécessaire.
win-installer-welcome-same =
    Inbox Classic { $version } est déjà installé et va être réinstallé.

    Vos comptes et vos messages seront conservés.
win-installer-welcome-update =
    Inbox Classic va passer de la version { $installed } à la version { $version }.

    Si le logiciel est ouvert, il sera fermé avant la mise à jour. Vos comptes et vos messages seront conservés.
win-installer-older-ask = Inbox Classic { $installed } est installé et plus récent que { $version }. Installer quand même l'ancienne version ?
win-installer-still-running = Inbox Classic est toujours ouvert. Fermez-le et réessayez.
win-installer-remove-mail-ask = Supprimer également les données locales d’Inbox Classic : comptes, courrier téléchargé, messages en attente d’envoi, paramètres, contacts, règles et clés de chiffrement ? Les messages des serveurs et les données de connexion du gestionnaire d’identification seront conservés.

## Updates (the installer's copy; the Microsoft Store and the other platforms update themselves)

# review: new
win-check-updates = &Rechercher des mises à jour...
# review: new
win-update-available-title = Inbox Classic { $version } est disponible
# review: new
win-update-available = Vous avez la version { $current }. Pour la mettre à jour, téléchargez le programme d'installation depuis la page de la version et lancez-le. Vos messages et vos réglages sont conservés.
# review: new
win-update-notify = Cliquez pour le télécharger.
# review: new
win-update-download = &Télécharger
# review: new
win-update-current = Vous avez la version la plus récente, Inbox Classic { $version }.
# review: new
win-update-failed = Impossible de rechercher des mises à jour. Vérifiez votre connexion Internet et réessayez.
