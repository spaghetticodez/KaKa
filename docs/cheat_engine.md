# Cheat Engine tables (.CT)

KaKa opens a Cheat Engine table in the game you are playing, using **your own** copy of Cheat Engine.
KaKa never downloads Cheat Engine or tables, and never reads or writes game memory itself.

## Setup

1. Download Cheat Engine **for Windows** from cheatengine.org (GitHub has no binaries). Use the Windows
   build even on Linux: KaKa runs it inside the game's Proton prefix, where Wine lets it read the game's
   memory without changing any system security setting. The native Linux build of Cheat Engine is not
   supported: it needs `kernel.yama.ptrace_scope=0` or root to read game memory. If the site only offers
   the newest version for Linux and Mac, the Windows build is on Cheat Engine's Patreon or follows later.
   The installer offers extra software: decline it. Some download buttons hand out a third-party
   "download manager" instead of the real installer: the real one is about 35 MB and signed by
   "Cheat Engine EZ". Installing with networking switched off keeps any bundled offers from
   downloading. Install it with Proton into any spare prefix, for example:

   ```sh
   mkdir -p ~/.local/share/kaka-ce
   unshare --user --map-current-user --net -- env \
     STEAM_COMPAT_DATA_PATH=~/.local/share/kaka-ce \
     STEAM_COMPAT_CLIENT_INSTALL_PATH=~/.local/share/Steam \
     ~/.local/share/Steam/steamapps/common/"Proton - Experimental"/proton run ~/Downloads/CheatEngine*.exe \
     /VERYSILENT /SUPPRESSMSGBOXES /NORESTART
   ```

   Cheat Engine is then in
   `~/.local/share/kaka-ce/pfx/drive_c/Program Files/Cheat Engine/cheatengine-x86_64.exe`.

2. In KaKa, click **+**, pick the table under **Cheat Engine table**, and choose `cheatengine-x86_64.exe`
   from the Cheat Engine folder as the trainer (not `Cheat Engine.exe`, which only starts the other one
   and exits). KaKa remembers that Cheat Engine: from then on, picking a table fills it in as the
   trainer. To set it in advance or change it, use **Settings → Cheat Engine**. KaKa shows how many
   values and scripts the table has before you save it.
3. Start the game, then click **Launch**. Cheat Engine first asks **"Execute this lua script?"** and
   shows KaKa's companion script (it starts with `KAKA = {`). Answer **Yes** and leave "Future
   reference" at *Only when signed, else ask*. The companion then attaches Cheat Engine to the game,
   loads your table and keeps KaKa informed about the table's entries. If your table has its own Lua
   script, Cheat Engine asks about that one as well. Ctrl+S in Cheat Engine saves your table, not
   the companion.
4. KaKa opens **Cheats**, a panel with your table's entries (later: **⋮ → Cheats** on the card):
   - groups are expandable rows; a script with entries under it gets its own switch,
   - scripts are switches,
   - values show the current value, a field with ✓ (or Enter) to set a new value, and a switch to
     freeze the value,
   - values with a list of choices become a dropdown.

   Press **Ctrl+F** in **Cheats** to search entry names, not values. A matching group includes
   its children. For a matching entry, KaKa opens the groups leading to it. If a parent script is
   off, KaKa shows a matching path under its name and leaves the switch alone. Press **Esc** to
   clear the search and restore the previous expansion state. The search lasts only for this dialog.

   The **Active only** switch beside the search keeps just the entries that are on, with the
   groups leading to them, and counts how many are on. It combines with the search, never changes
   a switch and lasts only for this dialog. Expand a group as usual to see the active entries
   inside it. The counter counts entries that are on; a group shown only as the path to one is
   not counted. Switching an entry off while the view is on removes it from the view — turn the
   view off, or use Cheat Engine, to switch it back on.

   **Favourites** — click the star on a row to bookmark it, or star a group to include its
   contents. The star beside **Active only** filters the list. Combine it with search and
   **Active only** to narrow the results. Starring never activates a cheat or saves a value.

   KaKa remembers favourites locally in `favourites.json` in its data folder, by table file
   path, row names and types, including parent groups. Renumbering records is fine. If a row
   disappears or its path becomes ambiguous, KaKa lists it as unavailable instead of guessing.
   Moving the table to a different file path starts a separate set of favourites.

   **Expand all** and **Collapse all** open or close every group that can open. A group whose
   script is off stays closed, and neither button changes a switch or sends a command. A search
   still opens the groups that lead to a match; clearing it keeps the expansion these buttons set.

   The header says which process Cheat Engine is attached to. If the companion stops sending updates,
   KaKa pauses the controls until fresh data arrives. Actions you try while disconnected are not queued.
   If a switch fails (for example after a game update), KaKa shows Cheat Engine's reason and the
   switch goes back off. Some entries are actions that switch themselves off again right after they
   run; that is not an error.
5. When you are done, click **Stop** in KaKa. Cheat Engine closes; the game keeps running.

If KaKa reports an incomplete or invalid command file, it has not sent your new action.
Click **Stop**, wait for Cheat Engine to close, then relaunch the table from KaKa.
This starts a fresh command file. Check the current values before trying the action again;
KaKa does not retry it automatically.

**Direct mode.** Switch off **KaKa cheat panel** in the entry to give Cheat Engine only your table,
without the companion and without the panel. Then attach yourself: switch on the table's own "attach" entry if it has one,
or click the computer icon in Cheat Engine and pick the game's process. Cheat Engine asks **"Keep
the current address list/code list?"**: answer **Yes**. "No" empties the table (close Cheat Engine
and launch again to get it back).

The companion only reads switches and values from KaKa's own folder
(`~/.local/state/kaka/ce/<entry>`, readable only by you) and never runs text from it as code.

## Troubleshooting

- **The mouse is stuck in one window.** Games confine the cursor to their window, and Cheat Engine
  shares the game's Wine session. Pause the game before you switch to Cheat Engine; if the cursor is
  still stuck, switch workspaces with the keyboard.
- **A blank white window.** Under Wine, Cheat Engine's application window (the one behind its
  taskbar button) shows up as an empty white window. KaKa's companion hides it as soon as you have
  allowed its script. In direct mode, ignore it or close it: Cheat Engine keeps running.
- **A blank dialog that blocks Cheat Engine.** Under Wine a question can come up without its text or
  buttons. Usually it is the "Keep the current address list" question (direct mode, above): focus it and press
  **Y**.
- **CEShare.** On its first start Cheat Engine asks whether to use CEShare table lookups. That
  service is online; answer **No** if you only use your own tables.

## Known issues

- **"Library Injection failed or invalid module" on the first Mono activation.** The first time a
  table switches on Mono support after the game started (e.g. an "Attach to game (also activates
  Mono)" entry), Cheat Engine's Lua window shows this message and KaKa reports the entry as failed.
  Cheat Engine has loaded its Mono helper into the game, but under Wine it does not see the
  helper's functions in time. **Workaround:** close the Lua window and switch the entry on again;
  the second try works. This comes from Cheat Engine's own Mono script, not from KaKa or the
  table; KaKa does not retry by itself because that would run the table's script a second time
  without you asking.

## Safety

- Single-player games only. Using Cheat Engine with online games or anti-cheat (EasyAntiCheat,
  BattlEye) can get your account banned.
- Tables are programs. Auto Assembler and Lua scripts run with your user rights, and Wine maps your
  whole filesystem as drive `Z:`: it is not a sandbox. Use tables from sources you trust.
- Cheat Engine asks before it runs a table's Lua script (unless the table is signed). **Do not choose
  "always execute"** in that question: it applies to every table you open later.
- A `{$lua}` block inside an Auto Assembler script runs as soon as you switch that script on, without
  a question.
- Cheat Engine also loads `.lua` files from the table's folder: keep each table in its own folder.
- Tables are made for one game version. After a game update, entries can show `??` until the table
  author updates the table.
