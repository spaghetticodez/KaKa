<div align="center">
  <img src="data/icons/io.github.spaghetticodez.kaka.png" width="120" alt="KaKa logo">
  <h1>KaKa Trainer Launcher</h1>
  <p>Run Windows trainers and Cheat Engine tables alongside your Proton games on Linux.</p>
  <p>
    <a href="https://github.com/spaghetticodez/KaKa/releases/latest"><strong>Download for Linux x86_64</strong></a> ·
    <a href="#build-and-install">Install</a> ·
    <a href="docs/cheat_engine.md">Cheat Engine guide</a> ·
    <a href="#troubleshooting">Troubleshooting</a>
  </p>
</div>

**Start the game first.** KaKa finds its Proton build and Wine prefix, so you don't have to
hunt through Steam library folders or set up a separate prefix for each trainer. Bring your own
files: KaKa works offline, with no catalogue, downloads, update checks or telemetry.

| What you have | What to do in KaKa |
| --- | --- |
| A Windows trainer (`.exe`) | Add the file, choose **Use running game**, then **Launch**. |
| A Cheat Engine table (`.CT`) | Select your Windows copy of Cheat Engine and the table. Use KaKa's Cheats panel or open the table directly in Cheat Engine. |
| Several games running | Set the Steam AppID on the card. Use **Check setup** to confirm the target without launching anything. |
| A growing library | Press **Ctrl+F** to search names and AppIDs. **EXE** and **CT** badges distinguish entries for the same game. |

> [!WARNING]
> Use only trusted files in offline, single-player games without anti-cheat. Trainers and table
> scripts run with your user permissions. [Read the safety notes](#safety).

KaKa is a Linux-only fork of [LaLa Trainers Launcher](https://github.com/wyyadd/LaLa).
Since 2.0 it uses Rust, GTK4 and libadwaita. Libraries and settings from the Flutter version carry over.

## How it works

1. Start your game (Steam, Heroic, Lutris, umu-launcher — anything that runs it with Proton).
2. In KaKa, click **+**, pick the trainer `.exe`, and click **Use running game**: KaKa fills in the game's
   name, Steam AppID and cover from local Steam data (the game's `appmanifest_*.acf` and Steam's artwork
   cache; nothing is downloaded). You can also type a name and pick a cover yourself.
3. Click **Launch** on the trainer's card (or its cover). KaKa:
   - finds the running game through its `STEAM_COMPAT_DATA_PATH` (works for any library drive and
     non-Steam shortcuts),
   - uses the same Proton build the game was started with (or the one recorded in the prefix's `config_info`),
   - runs the trainer with `proton runinprefix` (Wine directly in the game's prefix, joining the game's
     wineserver — also when Steam runs the game inside the Steam Linux Runtime container), from the
     trainer's own folder. Older Proton builds without `runinprefix` fall back to `proton run`,
   - writes a log to `~/.local/state/kaka/logs/` and shows the error output if the trainer exits immediately.
4. A running trainer shows a **Running** badge; **Stop** ends it (only that trainer — the game keeps running).

**Find a trainer** — press **Ctrl+F** to search by game name or part of a Steam AppID. Press
**Esc** in the search field to clear the filter. **EXE** marks standalone trainers and **CT** marks
Cheat Engine tables. Filtering does not change library order.

**Find a cheat** — inside **Cheats**, press **Ctrl+F** to search entry names. Matching groups
show their contents. Star a row or group to save it for that table. The **Favourites** star beside
**Active only** filters your bookmarks. Neither starring nor searching activates a cheat.
Press **Esc** to clear the search.
**Active only** beside the search keeps just the entries that are on and counts them; it
combines with the search and never changes a switch.

**Check setup** — choose **⋮ → Check setup** on a card to see the running game, prefix and Proton
script, or the first problem to fix. This does not start anything, generate a companion, write a log
or reorder the library. It cannot verify that a trainer is safe or matches your game version.
Launch checks the current state again.

**Steam AppID (optional, per trainer)** — set it to target a specific game, especially when several
Proton games are running. KaKa prefers the AppID reported by the launcher. If no reported ID matches,
it can use a matching prefix folder name only for a game that reports no ID (for example, a shortcut).
If several prefixes match, close the other instances and run **Check setup** again. If processes in one
prefix report conflicting IDs, restart only the intended game in that prefix. KaKa won't guess which
instance to use. See [how to find the AppID](docs/how_to_get_appid.md).

Always start the game first. A trainer started before the game keeps the prefix's Wine server alive,
and Steam waits for that server to exit before it starts the game — the game would hang until the
trainer closes. KaKa therefore refuses to launch a trainer when its game is not running.

When KaKa is closed, it stops the trainers it started (only those — the game and its Wine services keep running).

## Cheat Engine tables

KaKa can also open a Cheat Engine table (`.CT`) in the running game, with your own Cheat Engine: pick
`cheatengine-x86_64.exe` as the trainer and the table under **Cheat Engine table**. KaKa shows what the
table contains before you save it. Setup, safety notes and known issues: [Cheat Engine tables](docs/cheat_engine.md).

## Build and install

Needs Rust (via [rustup](https://rustup.rs); the toolchain is pinned in `rust-toolchain.toml`), a C
toolchain with pkg-config, and the GTK 4.14+ / libadwaita 1.5+ development files:

| Distribution | Packages |
|---|---|
| Arch | `base-devel gtk4 libadwaita` |
| Debian 13 / Ubuntu 24.04+ | `build-essential pkg-config libgtk-4-dev libadwaita-1-dev` |
| Fedora | `gcc pkgconf-pkg-config gtk4-devel libadwaita-devel` |

```sh
cargo build --release --locked
./target/release/kaka
```

Install for your user (menu entry and icon included; `--uninstall` removes them, `--prefix /usr/local`
with `sudo` installs system-wide):

```sh
./packaging/install.sh
```

**Release tarball:** each release on GitHub has `kaka-<version>-linux-x86_64.tar.gz` (built on
Ubuntu 24.04; runs where GTK 4.14+, libadwaita 1.5+ and glibc 2.39+ are installed). Unpack it and
run `./install.sh`.

**Arch Linux:** `packaging/arch/PKGBUILD` builds the tagged release:

```sh
cd packaging/arch && makepkg -si
```

A Flatpak is not planned: its sandbox cannot see or join the running game's processes.

## Data

| What | Where |
|---|---|
| Library and settings | `$XDG_DATA_HOME/io.github.spaghetticodez.kaka/` (`~/.local/share/...`) |
| Launch logs (last 20) | `$XDG_STATE_HOME/kaka/logs/` (`~/.local/state/...`) |

If KaKa cannot read `library.json` or `config.json`, it disables saving to the affected file for
that session. Check the file and its permissions, then restart KaKa. Malformed JSON is moved to
`<filename>.corrupt-<timestamp>` in the same folder before KaKa starts with defaults. If that move
fails, saving stays disabled and the original is left in place.

On first start, custom trainers from an existing LaLa install (`~/.cache/com.aironheart.lala/config`)
are imported once. LaLa online-catalogue entries are skipped. The LaLa files are not modified.

## Troubleshooting

- **"No running Proton game found"** — start the game first and [make sure it uses Proton](docs/enable_proton.md).
- **Trainer says "game not detected"** — the trainer probably does not match the game version.
  Try a trainer build for your game version.
- **"The game is still starting"** — the game is still setting up its Proton prefix (first start or after a
  Proton update). Wait a few seconds and launch again.
- **Steam path in Settings** — normally leave it on auto-detect. It is only used when the game's launcher
  did not tell KaKa where Steam is; KaKa checks `~/.steam/root`, `~/.local/share/Steam`, `~/.steam/steam`,
  Debian, Flatpak and Snap Steam locations automatically.
- **Some trainers will not start** — often a .NET issue in the prefix, see [reinstalling dotnet40](docs/reinstall_dotnet40.md).
- **Trainer window flickers** — Wayland issue; use X11 or [enable a Wine virtual desktop](docs/enable_virtual_desktop.md).
- **"Previous instance did not exit properly"** (FLiNG trainers) — close the game and the trainer, open the
  card's **⋮** menu and choose **Reset trainer data** (shown once the trainer has run). KaKa deletes
  `AppData/Local/FLiNGTrainer/` and empties `AppData/Local/Temp/` in the prefix the trainer last ran in,
  after showing the exact paths, and refuses while anything still runs in that prefix.
  Do not delete Proton's `pfx.lock` for this; it is a lock, not a stale marker.
- **"Library Injection failed or invalid module" when a Cheat Engine table first activates Mono** —
  a Cheat Engine timing issue under Wine, not KaKa's: the first try fails, so close Cheat Engine's
  Lua window and switch the entry on again. [Details](docs/cheat_engine.md#known-issues).

### Reporting a problem

In **Check setup** or a launch error dialog, choose **Review summary**. Check the preview, then
choose **Copy summary** and paste it into a [bug report](https://github.com/spaghetticodez/KaKa/issues/new/choose).
For example: `KaKa 2.4.0 | setup | ct-panel | ambiguous_target`.

The summary contains the KaKa version, action, entry type and result code. A successful setup check
also shows the Proton command when known. It excludes names, paths, IDs and log output. Nothing is
sent automatically. **Cancel** leaves your clipboard unchanged; clipboard managers may retain copies.

For local details, use **Open log** or the log folder in Settings. If someone asks for a log excerpt,
review it first and remove personal information. Report security issues [privately](SECURITY.md).

## Safety

Trainers are Windows programs that modify game memory. KaKa runs whatever `.exe` you add, with your
user's permissions (Wine maps your whole filesystem as drive `Z:`). Only add trainers from sources you
trust, and never use them in online or anti-cheat protected games.
Cheat Engine tables are programs too: their scripts run with your user rights.

## License and credits

AGPL-3.0, see [LICENSE](LICENSE). Based on [wyyadd/LaLa](https://github.com/wyyadd/LaLa) by wyyadd.
