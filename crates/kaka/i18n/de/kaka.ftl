# KaKa UI strings (de). Placeholders: { $name }. Converted from the Flutter ARB files.

title = KaKa Trainer Starter
launch = Starten
storageBlocked = Laden fehlgeschlagen: { $files }. Speichern ist dafür deaktiviert. Prüfe die Dateien und Zugriffsrechte und starte KaKa neu.
libraryEmpty =
    Noch keine Trainer.
    Klicke auf +, um einen Trainer (.exe) für eines deiner Spiele hinzuzufügen.
addTrainer = Trainer hinzufügen
editTrainer = Trainer bearbeiten
edit = Bearbeiten
gameName = Spielname
trainerFile = Trainer (.exe)
gameCover = Coverbild (optional)
steamAppId = Steam-AppID (optional)
steamAppIdHelp = Nur nötig, wenn mehrere Spiele gleichzeitig laufen: wählt das richtige aus.
select = Auswählen
change = Ändern
save = Speichern
reviewSummary = Zusammenfassung prüfen
summaryPrivacy = Nur die folgende Zeile wird kopiert. Sie enthält keine Namen, Pfade, IDs oder Protokolle. Nichts wird gesendet. Die Zwischenablage kann eine Kopie im Verlauf speichern.
copySummary = Zusammenfassung kopieren
cancel = Abbrechen
remove = Entfernen
removeTrainerConfirm =
    "{ $name }" aus der Bibliothek entfernen?

    Die Trainer-Datei selbst wird nicht gelöscht.
trainerAdded = Trainer hinzugefügt
trainerUpdated = Trainer aktualisiert
trainerRequired = Wähle die Trainer-Datei (.exe).
nameRequired = Gib den Spielnamen ein.
invalidAppId = Die Steam-AppID muss eine positive Zahl sein.
setting = Einstellungen
language = Sprache
steamPath = Steam-Pfad
steamPathAuto = Automatisch
set = Festlegen
reset = Zurücksetzen
steamPathSet = Steam-Pfad festgelegt
cheatEnginePath = Cheat Engine (cheatengine-x86_64.exe)
cheatEngineUnset = Noch nicht festgelegt: dein erster Tabellen-Eintrag legt es fest
cheatEngineSet = Cheat Engine festgelegt
cheatEngineWrongFile = Wähle cheatengine-x86_64.exe aus dem Cheat-Engine-Ordner (nicht „Cheat Engine.exe“).
ok = OK
launchFail = Start fehlgeschlagen
launched = Trainer gestartet: { $name }
trainerPathNotFound =
    Trainer-Datei nicht gefunden.

    Pfad: { $trainerPath }
gameNotRunning =
    Kein laufendes Proton-Spiel gefunden.

    Starte zuerst das Spiel (Steam, Heroic, Lutris oder ein anderer Proton-Launcher) und dann den Trainer.
searchLibrary = Spielname oder AppID
noMatches = Keine passenden Trainer
checkSetup = Einrichtung prüfen
setupReady =
    Spiel: { $game }
    Präfix: { $prefix }
    Proton: { $proton }

    Startdateien gefunden. Es wurde nichts gestartet. Die Kompatibilität mit der Spielversion lässt sich so nicht prüfen.
setupBlocked = Einrichtung überprüfen
wrongGame =
    Das Spiel mit der AppID { $expected } läuft nicht.

    Erkannt:
    { $games }

    Starte das gewünschte Spiel oder prüfe die Steam-AppID unter „Bearbeiten“.
ambiguousGame = { $count } aktive Proton-Präfixe passen zur AppID { $expected }. Schließe die anderen Instanzen und prüfe erneut.
conflictingAppIds = Prozesse im selben Proton-Präfix melden unterschiedliche AppIDs. Schließe die Spiele in diesem Präfix und starte nur das gewünschte Spiel neu.
multipleGamesRunning =
    Mehrere Proton-Spiele laufen:

    { $games }

    Lege die Steam-AppID für diesen Trainer fest, um eines auszuwählen.
gameStarting =
    Das Spiel startet noch (das Proton-Präfix ist noch nicht bereit).

    Versuche es in ein paar Sekunden erneut.
protonPathNotFound =
    Proton-Installation für dieses Spiel nicht gefunden.

    Präfix: { $prefix }
trainerExited =
    Der Trainer wurde sofort beendet (Exit-Code { $code }).

    { $output }

    Vollständiges Protokoll: { $logPath }
sourceCode = Quellcode
basedOn = Basiert auf LaLa
openLog = Protokoll öffnen
trainerLogs = Trainer-Protokolle
openFolder = Ordner öffnen
resetTrainerData = Trainer-Daten zurücksetzen
resetTrainerDataConfirm =
    Für FLiNG-Trainer, die "previous trainer instance did not exit properly" melden.

    Schließe zuerst Spiel und Trainer. KaKa löscht dann den Ordner FLiNGTrainer und leert den Temp-Ordner im Präfix des Spiels:

    { $paths }

    Sonst wird nichts verändert.
resetTrainerDataDone = Trainer-Daten zurückgesetzt ({ $count } Einträge entfernt)
prefixInUse = Im Präfix laufen noch das Spiel oder ein Trainer. Schließe sie und versuche es erneut.
cleanupOutsidePrefix = Nicht zurückgesetzt: Der AppData-Ordner dieses Präfixes zeigt aus dem Präfix heraus.
running = Läuft
stop = Beenden
trainerAlreadyRunning = { $name } läuft bereits.
trainerStopped = Trainer beendet: { $name }
trainerStopFailed = { $name } wurde noch nicht beendet. Schließe ihn über sein eigenes Fenster.
useRunningGame = Laufendes Spiel übernehmen
chooseGame = Welches Spiel?
quit = Beenden
about = Über KaKa
aboutDescription = Starte eigene Windows-Trainer und Cheat-Engine-Tabellen im Proton-Präfix eines laufenden Spiels. KaKa arbeitet unter Linux offline, lädt keine Trainer herunter und erfasst keine Telemetriedaten.
moreActions = Weitere Aktionen
cheatTable = Cheat-Engine-Tabelle (.CT, optional)
cheatTableHelp = Für eine Tabelle wähle die cheatengine-x86_64.exe von Cheat Engine als Trainer: KaKa öffnet die Tabelle darin. Tabellen können Lua- und Auto-Assembler-Skripte enthalten, die mit deinen Benutzerrechten laufen. Nutze nur Tabellen, denen du vertraust.
tableNotFound =
    Cheat-Tabelle nicht gefunden oder keine .CT-Datei.

    Pfad: { $tablePath }
tableNeedsCheatEngine = Eine Tabelle funktioniert nur mit Cheat Engine: Wähle cheatengine-x86_64.exe aus dem Cheat-Engine-Ordner als Trainer (nicht „Cheat Engine.exe“, das nur die andere startet und sich beendet).
tableStats = { $addresses } Werte · { $scripts } Skripte · { $groups } Gruppen
tableHasScripts = Diese Tabelle enthält { $count } Skript(e). Cheat Engine führt sie mit deinen Benutzerrechten aus; Wine ist keine Sandbox.
tableParseFailed = Tabelle konnte nicht gelesen werden: { $error }
tableCompanion = KaKa-Cheat-Panel
tableCompanionHelp = Verbindet Cheat Engine mit dem Spiel und lässt dich die Cheats der Tabelle in KaKa schalten. Cheat Engine fragt bei jedem Start, ob KaKas Begleitskript laufen darf.
cheats = Cheats
searchCheats = Cheats suchen
noMatchingCheats = Keine passenden Cheats
activeOnly = Nur aktive
favourites = Favoriten
favouriteRow = Favorit: { $name }
noFavourites = Noch keine Favoriten
missingFavourites = Nicht verfügbare Favoriten: { $names }
ambiguousFavourite = Identische Namen und Typen unter diesem Pfad – kein eindeutiger Favorit möglich.
favouritesError = Favoriten konnten nicht gelesen oder gespeichert werden. Prüfe favourites.json.
expandAll = Alle aufklappen
collapseAll = Alle zuklappen
activeCount = { $count} aktiv
noActiveCheats = Keine aktiven Cheats
emptyCheats = Diese Tabelle hat keine Einträge
inactiveCheatPath = Skript ist aus. Treffer: { $path }
invalidCheatTree = Diese Tabelle enthält ungültige Gruppen oder doppelte Einträge.
cheatsWaiting = Warte auf Cheat Engine. Wenn es fragt, ob ein Lua-Skript laufen soll, erlaube das, das mit „KAKA =“ beginnt: das ist KaKas Begleitskript.
cheatsHistoryInvalid = Die Befehlsdatei ist unvollständig oder ungültig. Beende Cheat Engine und starte diese Tabelle erneut über KaKa.
cheatsDisconnected = Verbindung zu Cheat Engine verloren. Die Steuerelemente bleiben bis zur erneuten Verbindung deaktiviert.
cheatsNotAttached = Cheat Engine ist nicht mit dem Spiel verbunden. Wähle den Prozess des Spiels in Cheat Engine.
attachedTo = Verbunden mit { $process }
freeze = Einfrieren
setValue = Neuer Wert
cheatFailed = { $name }: { $error }
