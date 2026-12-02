"""Génère crates/rusty_core/lang/<stem>.toml : textes communs du kit (section [kit]).

Source unique des traductions des composants et fenêtres communes. CH_fr = FR,
CH_it = IT, CH_de = DE avec « ss » au lieu de « ß ». Charte 05 : pas de tiret cadratin.
Usage : python tools/gen_kit_lang.py
"""
import pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "crates" / "rusty_core" / "lang"

NAMES = {
    "EN_en": "English", "FR_fr": "Français (France)", "CH_fr": "Français (Suisse)",
    "DE_de": "Deutsch (Deutschland)", "CH_de": "Deutsch (Schweiz)",
    "IT_it": "Italiano (Italia)", "CH_it": "Italiano (Svizzera)",
}

# (clé, EN, FR, DE, IT)
KIT = [
    ("copied", "Copied", "Copié", "Kopiert", "Copiato"),
    ("path_copied", "Path copied", "Chemin copié", "Pfad kopiert", "Percorso copiato"),
    ("copy", "Copy", "Copier", "Kopieren", "Copia"),
    ("browse", "Browse...", "Parcourir...", "Durchsuchen...", "Sfoglia..."),
    ("show_more", "Show more", "Afficher plus", "Mehr anzeigen", "Mostra di più"),
    ("show_less", "Show less", "Réduire", "Weniger anzeigen", "Riduci"),
    ("close", "Close", "Fermer", "Schließen", "Chiudi"),
    ("drop_here", "Drop a file here or click to browse", "Déposer un fichier ici ou cliquer pour parcourir", "Datei hier ablegen oder klicken zum Durchsuchen", "Trascina un file qui o fai clic per sfogliare"),
    ("drop_release", "Release to load", "Relâcher pour charger", "Loslassen zum Laden", "Rilascia per caricare"),
    ("remove", "Remove", "Retirer", "Entfernen", "Rimuovi"),
    ("language", "Language", "Langue", "Sprache", "Lingua"),
    ("settings", "Settings", "Paramètres", "Einstellungen", "Impostazioni"),
    ("about", "About", "À propos", "Über", "Informazioni"),
    ("online", "Online", "En ligne", "Online", "Online"),
    ("offline", "Offline - local languages used", "Hors ligne - langues locales utilisées", "Offline - lokale Sprachen verwendet", "Offline - lingue locali in uso"),
    ("update_available", "Update {version} available", "Mise à jour {version} disponible", "Update {version} verfügbar", "Aggiornamento {version} disponibile"),
    ("collapse_menu", "Collapse menu", "Réduire le menu", "Menü einklappen", "Comprimi il menu"),
    ("expand_menu", "Expand menu", "Agrandir le menu", "Menü ausklappen", "Espandi il menu"),
    ("show_password", "Hold to show the password", "Maintenir pour afficher le mot de passe", "Gedrückt halten, um das Passwort anzuzeigen", "Tieni premuto per mostrare la password"),
    ("keyboard_help", "Keyboard shortcuts", "Raccourcis clavier", "Tastenkürzel", "Scorciatoie da tastiera"),
    ("zone_menu", "Menu", "Menu", "Menü", "Menu"),
    ("zone_toolbar", "Toolbar", "Barre d'outils", "Werkzeugleiste", "Barra degli strumenti"),
    ("zone_content", "Content", "Contenu", "Inhalt", "Contenuto"),
    ("zone_status", "Status bar", "Barre d'état", "Statusleiste", "Barra di stato"),
    ("zone_notify", "Notifications", "Notifications", "Benachrichtigungen", "Notifiche"),
    ("languages_count", "{count} languages", "{count} langues", "{count} Sprachen", "{count} lingue"),
    ("checking_network", "Checking the network...", "Vérification du réseau...", "Netzwerk wird geprüft...", "Verifica della rete..."),
    # Aide F1, signature et journal (kit 0.8)
    ("help_hold", "Tip: hold F1 and point at a button to see its shortcut.", "Astuce : maintenez F1 et survolez un bouton pour voir son raccourci.", "Tipp: F1 gedrückt halten und auf eine Schaltfläche zeigen, um ihr Tastenkürzel zu sehen.", "Suggerimento: tieni premuto F1 e passa su un pulsante per vederne la scorciatoia."),
    ("about_signed", "Signed by Rusty Suite", "Signé par Rusty Suite", "Von Rusty Suite signiert", "Firmato da Rusty Suite"),
    ("about_signed_by", "Certificate: {signer}", "Certificat : {signer}", "Zertifikat: {signer}", "Certificato: {signer}"),
    ("about_no_timestamp", "No timestamp", "Sans horodatage", "Ohne Zeitstempel", "Senza marca temporale"),
    ("about_not_signed", "This copy is not signed by Rusty Suite", "Cette copie n'est pas signée par Rusty Suite", "Diese Kopie ist nicht von Rusty Suite signiert", "Questa copia non è firmata da Rusty Suite"),
    ("about_signature_checking", "Checking the signature...", "Vérification de la signature...", "Signatur wird geprüft...", "Verifica della firma..."),
    ("about_signature_unsupported", "Digital signature: Windows only (checksum verified)", "Signature numérique : Windows seulement (somme de contrôle vérifiée)", "Digitale Signatur: nur Windows (Prüfsumme kontrolliert)", "Firma digitale: solo Windows (checksum verificato)"),
    ("about_export_log", "Export the log", "Exporter le journal", "Protokoll exportieren", "Esporta il registro"),
    ("log_exported", "Log exported", "Journal exporté", "Protokoll exportiert", "Registro esportato"),
    ("update_unsigned", "The update is not signed by Rusty Suite: it was not installed.", "La mise à jour n'est pas signée par Rusty Suite : elle n'a pas été installée.", "Das Update ist nicht von Rusty Suite signiert: Es wurde nicht installiert.", "L'aggiornamento non è firmato da Rusty Suite: non è stato installato."),
    # Fenêtre Langue
    ("lang_title", "Language", "Langue", "Sprache", "Lingua"),
    ("lang_active", "Active", "Active", "Aktiv", "Attiva"),
    ("lang_folder", "Local language folder", "Dossier local des langues", "Lokaler Sprachordner", "Cartella locale delle lingue"),
    ("lang_open_folder", "Open folder", "Ouvrir le dossier", "Ordner öffnen", "Apri la cartella"),
    # Fenêtre À propos
    ("about_version", "Version", "Version", "Version", "Versione"),
    ("about_license", "License", "Licence", "Lizenz", "Licenza"),
    ("about_repository", "Repository", "Dépôt", "Repository", "Repository"),
    ("about_authors", "Authors", "Auteurs", "Autoren", "Autori"),
    # Mise à jour (charte, 06)
    ("check_updates", "Check for updates", "Rechercher les mises à jour", "Nach Aktualisierungen suchen", "Cerca aggiornamenti"),
    ("check_updates_help", "Checks for a new version at startup (no data is sent beyond the request to GitHub).", "Vérifie au démarrage si une nouvelle version existe (seule la requête vers GitHub est envoyée).", "Prüft beim Start, ob eine neue Version existiert (nur die Anfrage an GitHub wird gesendet).", "Controlla all'avvio se esiste una nuova versione (viene inviata solo la richiesta a GitHub)."),
    ("update_on", "On", "Activé", "Ein", "Attivo"),
    ("update_off", "Off", "Désactivé", "Aus", "Disattivato"),
    ("update_title", "Update", "Mise à jour", "Aktualisierung", "Aggiornamento"),
    ("update_text", "Version {version} is available. The current version is kept as a backup and restored automatically if the new one fails to start.", "La version {version} est disponible. La version actuelle est conservée en sauvegarde et restaurée automatiquement si la nouvelle ne démarre pas.", "Version {version} ist verfügbar. Die aktuelle Version wird gesichert und automatisch wiederhergestellt, falls die neue nicht startet.", "La versione {version} è disponibile. La versione attuale viene conservata come backup e ripristinata automaticamente se la nuova non si avvia."),
    ("update_install", "Install and restart", "Installer et redémarrer", "Installieren und neu starten", "Installa e riavvia"),
    ("update_installing", "Installing...", "Installation...", "Installation...", "Installazione..."),
    ("update_later", "Later", "Plus tard", "Später", "Più tardi"),
    ("update_failed", "Update failed", "Échec de la mise à jour", "Aktualisierung fehlgeschlagen", "Aggiornamento non riuscito"),
    ("update_restored", "Previous version restored", "Version précédente restaurée", "Vorherige Version wiederhergestellt", "Versione precedente ripristinata"),
    ("update_restored_text", "The new version did not start correctly. Version {version} has been restored.", "La nouvelle version n'a pas démarré correctement. La version {version} a été restaurée.", "Die neue Version ist nicht korrekt gestartet. Version {version} wurde wiederhergestellt.", "La nuova versione non si è avviata correttamente. È stata ripristinata la versione {version}."),
    ("update_checksum", "The downloaded file is damaged (SHA-256 mismatch).", "Le fichier téléchargé est endommagé (SHA-256 différent).", "Die heruntergeladene Datei ist beschädigt (SHA-256 stimmt nicht).", "Il file scaricato è danneggiato (SHA-256 non corrispondente)."),
    ("update_rate_limited", "GitHub is limiting requests. The update check is paused, try again later.", "GitHub limite les requêtes. La recherche de mise à jour est suspendue, réessayez plus tard.", "GitHub begrenzt die Anfragen. Die Updatesuche ist pausiert, bitte später erneut versuchen.", "GitHub sta limitando le richieste. La ricerca di aggiornamenti è sospesa, riprova più tardi."),
    ("update_check_now", "Check now", "Vérifier maintenant", "Jetzt prüfen", "Controlla ora"),
    ("update_up_to_date", "You are up to date.", "Vous êtes à jour.", "Sie sind auf dem neuesten Stand.", "Sei aggiornato."),
    ("open_log", "Log", "Journal", "Protokoll", "Registro"),
    ("retry", "Retry", "Réessayer", "Erneut versuchen", "Riprova"),
]

# Aide F1 : (clé, touches EN, desc EN, touches FR, desc FR, touches DE, desc DE, touches IT, desc IT)
HELP = [
    ("zones", "F6 / Shift+F6", "Next / previous zone", "F6 / Maj+F6", "Zone suivante / précédente", "F6 / Umschalt+F6", "Nächster / vorheriger Bereich", "F6 / Maiusc+F6", "Zona successiva / precedente"),
    ("tab", "Tab / Shift+Tab", "Next / previous element", "Tab / Maj+Tab", "Élément suivant / précédent", "Tab / Umschalt+Tab", "Nächstes / vorheriges Element", "Tab / Maiusc+Tab", "Elemento successivo / precedente"),
    ("escape", "Esc", "Leave the element or close the window", "Échap", "Quitter l'élément ou fermer la fenêtre", "Esc", "Element verlassen oder Fenster schließen", "Esc", "Esci dall'elemento o chiudi la finestra"),
    ("enter", "Enter", "Activate", "Entrée", "Activer", "Eingabe", "Aktivieren", "Invio", "Attiva"),
    ("space", "Space", "Toggle a slider, hold on the eye to show a password", "Espace", "Basculer un slider, maintenir sur l'œil pour voir le mot de passe", "Leertaste", "Schalter umlegen, auf dem Auge halten zeigt das Passwort", "Spazio", "Cambia un selettore, tieni premuto sull'occhio per vedere la password"),
    ("main", "Ctrl+Enter", "Main action of the page", "Ctrl+Entrée", "Action principale de la page", "Strg+Eingabe", "Hauptaktion der Seite", "Ctrl+Invio", "Azione principale della pagina"),
    ("settings", "Ctrl+,", "Settings", "Ctrl+,", "Paramètres", "Strg+,", "Einstellungen", "Ctrl+,", "Impostazioni"),
    ("copy", "Ctrl+C", "Copy the selected element", "Ctrl+C", "Copier l'élément sélectionné", "Strg+C", "Ausgewähltes Element kopieren", "Ctrl+C", "Copia l'elemento selezionato"),
    ("edit", "F2", "Edit the selected path", "F2", "Éditer le chemin sélectionné", "F2", "Ausgewählten Pfad bearbeiten", "F2", "Modifica il percorso selezionato"),
    ("refresh", "F5", "Refresh", "F5", "Actualiser", "F5", "Aktualisieren", "F5", "Aggiorna"),
    ("help", "F1", "Show this help", "F1", "Afficher cette aide", "F1", "Diese Hilfe anzeigen", "F1", "Mostra questa guida"),
]

COL = {"EN_en": 0, "FR_fr": 1, "CH_fr": 1, "DE_de": 2, "CH_de": 2, "IT_it": 3, "CH_it": 3}


def q(s: str) -> str:
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    for stem, col in COL.items():
        swiss = stem == "CH_de"
        fix = (lambda s: s.replace("ß", "ss")) if swiss else (lambda s: s)
        lines = [f"# Textes communs du kit Rusty Suite - {NAMES[stem]}",
                 "# Généré par tools/gen_kit_lang.py : modifier le script, pas ce fichier.",
                 f"lang_name = {q(NAMES[stem])}", "", "[kit]"]
        for key, *vals in KIT:
            assert "—" not in vals[col], key
            lines.append(f"{key} = {q(fix(vals[col]))}")
        lines += ["", "[kit.help]"]
        for key, *vals in HELP:
            keys, desc = vals[2 * col], vals[2 * col + 1]
            lines.append(f"{key}_keys = {q(fix(keys))}")
            lines.append(f"{key} = {q(fix(desc))}")
        (OUT / f"{stem}.toml").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print("ok")


if __name__ == "__main__":
    main()
