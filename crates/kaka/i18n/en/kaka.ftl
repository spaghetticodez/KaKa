# KaKa UI strings (en). Placeholders: { $name }. Converted from the Flutter ARB files.

title = KaKa Trainer Launcher
launch = Launch
storageBlocked = Cannot load { $files }. Saving to these files is disabled. Check the files and permissions, then restart KaKa.
libraryEmpty =
    No trainers yet.
    Click + to add a trainer (.exe) for one of your games.
addTrainer = Add Trainer
editTrainer = Edit Trainer
edit = Edit
gameName = Game name
trainerFile = Trainer (.exe)
gameCover = Cover image (optional)
steamAppId = Steam AppID (optional)
steamAppIdHelp = Only needed when several games run at once: picks the right one.
select = Select
change = Change
save = Save
cancel = Cancel
remove = Remove
removeTrainerConfirm =
    Remove "{ $name }" from the library?

    The trainer file itself is not deleted.
trainerAdded = Trainer added
trainerUpdated = Trainer updated
trainerRequired = Pick the trainer file (.exe).
nameRequired = Enter the game name.
invalidAppId = Steam AppID must be a positive number.
setting = Settings
language = Language
steamPath = Steam path
steamPathAuto = Auto-detect
set = Set
reset = Reset
steamPathSet = Steam path set
cheatEnginePath = Cheat Engine (cheatengine-x86_64.exe)
cheatEngineUnset = Not set yet: saving your first table entry sets it
cheatEngineSet = Cheat Engine set
cheatEngineWrongFile = Pick cheatengine-x86_64.exe from the Cheat Engine folder (not "Cheat Engine.exe").
ok = OK
launchFail = Launch failed
launched = Trainer started: { $name }
trainerPathNotFound =
    Trainer file not found.

    Path: { $trainerPath }
gameNotRunning =
    No running Proton game found.

    Start the game first (Steam, Heroic, Lutris or another Proton launcher), then launch the trainer.
searchLibrary = Game name or AppID
noMatches = No matching trainers
reviewSummary = Review summary
summaryPrivacy = Only the line below will be copied. It excludes names, paths, IDs and logs. Nothing is sent. Clipboard managers may keep a copy.
copySummary = Copy summary
checkSetup = Check setup
setupReady =
    Game: { $game }
    Prefix: { $prefix }
    Proton: { $proton }

    Launch files found. Nothing was started. This check cannot confirm game version compatibility.
setupBlocked = Setup needs attention
wrongGame =
    AppID { $expected } is not running.

    Detected:
    { $games }

    Start the intended game or check the Steam AppID under Edit.
ambiguousGame = { $count } running Proton prefixes match AppID { $expected }. Close the other instances and check again.
conflictingAppIds = Processes in one Proton prefix report conflicting AppIDs. Close the games using that prefix, then restart only the intended game.
multipleGamesRunning =
    Several Proton games are running:

    { $games }

    Set the Steam AppID on this trainer to choose one.
gameStarting =
    The game is still starting (its Proton prefix is not ready yet).

    Try again in a few seconds.
protonPathNotFound =
    Proton installation for this game not found.

    Prefix: { $prefix }
trainerExited =
    The trainer exited right away (exit code { $code }).

    { $output }

    Full log: { $logPath }
sourceCode = Source
basedOn = Based on LaLa
openLog = Open log
trainerLogs = Trainer logs
openFolder = Open folder
resetTrainerData = Reset trainer data
resetTrainerDataConfirm =
    For FLiNG trainers that report "previous trainer instance did not exit properly".

    Close the game and the trainer first. KaKa then deletes the FLiNGTrainer folder and empties the Temp folder of the game prefix:

    { $paths }

    Nothing else is changed.
resetTrainerDataDone = Trainer data reset ({ $count } items removed)
prefixInUse = The game or a trainer is still running in this prefix. Close them first, then try again.
cleanupOutsidePrefix = Not reset: the AppData folder of this prefix points outside the prefix.
running = Running
stop = Stop
trainerAlreadyRunning = { $name } is already running.
trainerStopped = Trainer stopped: { $name }
trainerStopFailed = { $name } did not exit yet. Close it from its own window.
useRunningGame = Use running game
chooseGame = Which game?
quit = Quit
about = About KaKa
aboutDescription = Run your own Windows trainers and Cheat Engine tables in the Proton prefix of a running game. KaKa works offline on Linux and never downloads trainers or collects telemetry.
moreActions = More actions
cheatTable = Cheat Engine table (.CT, optional)
cheatTableHelp = To use a table, pick Cheat Engine's cheatengine-x86_64.exe as the trainer: KaKa opens the table in it. Tables can contain Lua and Auto Assembler scripts that run with your user rights. Only use tables you trust.
tableNotFound =
    Cheat table not found or not a .CT file.

    Path: { $tablePath }
tableNeedsCheatEngine = A table only works with Cheat Engine: pick cheatengine-x86_64.exe from the Cheat Engine folder as the trainer (not "Cheat Engine.exe", which only starts the other and exits).
tableStats = { $addresses } values · { $scripts } scripts · { $groups } groups
tableHasScripts = This table contains { $count } script(s). Cheat Engine runs them with your user rights; Wine is not a sandbox.
tableParseFailed = Could not read the table: { $error }
tableCompanion = KaKa cheat panel
tableCompanionHelp = Attaches Cheat Engine to the game and lets you switch the table's cheats in KaKa. Cheat Engine asks on each launch whether to run KaKa's companion script.
cheats = Cheats
searchCheats = Search cheats
noMatchingCheats = No matching cheats
activeOnly = Active only
favourites = Favourites
favouriteRow = Favourite { $name }
noFavourites = No favourites yet
missingFavourites = Unavailable favourites: { $names }
ambiguousFavourite = Identical names and types at this path — cannot mark a unique favourite.
favouritesError = Could not read or save favourites. Check favourites.json.
expandAll = Expand all
collapseAll = Collapse all
activeCount = { $count } active
noActiveCheats = No active cheats
emptyCheats = This table has no entries
inactiveCheatPath = Script is off. Match: { $path }
invalidCheatTree = This table has invalid groups or duplicate entries.
cheatsWaiting = Waiting for Cheat Engine. When it asks whether to run a Lua script, allow the one that starts with "KAKA =": that is KaKa's companion.
cheatsHistoryInvalid = The command file is incomplete or invalid. Stop Cheat Engine and relaunch this table from KaKa.
cheatsDisconnected = Connection to Cheat Engine lost. Controls are paused until it reconnects.
cheatsNotAttached = Cheat Engine is not attached to the game. Pick the game's process in Cheat Engine.
attachedTo = Attached to { $process }
freeze = Freeze
setValue = New value
cheatFailed = { $name }: { $error }
