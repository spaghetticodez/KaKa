#!/usr/bin/env python3
"""Opt-in Active-view check for the Cheats panel. Not run in CI.

Walks a seeded companion state through AT-SPI on Wayland and X11, and asserts
that filtering never appends a command byte. Needs a Hyprland session, wtype,
and Python Atspi (python-gobject). Uses isolated XDG directories and refuses
to start while another kaka process exists.

    tools/active_view_check.py <kaka-binary> [wayland] [x11]

One Escape is sent with wtype while the Cheats dialog is up; it can land in
whatever window is focused if KaKa does not have focus.
"""
import json
import os
import subprocess as s
import sys
import tempfile
import threading
import time
from pathlib import Path

from gi.repository import Gio, GLib

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import atspi as a  # noqa: E402


def run(binary, backend):
    assert s.run(["pgrep", "-x", "kaka"]).returncode == 1, "a real kaka is running"
    root = Path(tempfile.mkdtemp(prefix="kaka260_"))
    env = dict(os.environ, GDK_BACKEND=backend, LANG="C.UTF-8", LANGUAGE="en")
    for key in ["DATA", "STATE", "CONFIG", "CACHE"]:
        (root / key).mkdir()
        env["XDG_" + key + "_HOME"] = str(root / key)
    data = root / "DATA/io.github.spaghetticodez.kaka"
    data.mkdir()
    ce = root / "STATE/kaka/ce/abc123"
    ce.mkdir(parents=True)
    (data / "library.json").write_text(json.dumps([dict(
        id="abc123", name="Test", trainer_path=str(root / "Test.exe"),
        table_path=str(root / "Test.CT"), table_direct=False, cover_image_path="",
        steam_app_id=978654320, last_prefix="")]))
    cmd = ce / "commands.tsv"
    cmd.write_bytes(b"1\toff\t2\n")
    initial = cmd.read_bytes()

    def rec(i, name, parent, kind, active=0, value="100"):
        return f"rec\t{i}\t{parent}\t{kind}\t{active}\t0\t{value}\t{name}\n"

    # Player (group, collapsed) > Inf ammo (script, ON), Gold (value, off); Speed (script, off).
    # Locked is a script group that is off, so Expand all must not open Secret.
    locked = rec(5, 'Locked', -1, 11) + rec(6, 'Secret', 5, 11)
    base = rec(1, 'Player', -1, 14) + rec(2, 'Inf ammo', 1, 11, active=1) + rec(3, 'Gold', 1, 2) + rec(4, 'Speed', -1, 11) + locked
    on4 = rec(1, 'Player', -1, 14) + rec(2, 'Inf ammo', 1, 11, active=1) + rec(3, 'Gold', 1, 2) + rec(4, 'Speed', -1, 11, active=1) + locked
    alloff = rec(1, 'Player', -1, 14) + rec(2, 'Inf ammo', 1, 11) + rec(3, 'Gold', 1, 2) + rec(4, 'Speed', -1, 11) + locked

    def publish(body):
        tmp = ce / "new"
        tmp.write_text("KAKA-CE 1\nattached\t7\tTest.exe\nack\t1\n" + body + "END\n")
        tmp.replace(ce / "state.tsv")

    publish(base)
    running = threading.Event()

    def heartbeat():
        while not running.wait(0.3):
            os.utime(ce / "state.tsv", None)

    threading.Thread(target=heartbeat, daemon=True).start()
    app = s.Popen([str(binary)], env=env)
    pid = app.pid

    def drive(*args):
        return s.check_output(
            ["/usr/bin/python3", "-B", Path(a.__file__), str(pid), *args],
            text=True, timeout=8)

    def check(yes, no="ZZZ", expect=initial):
        time.sleep(0.43)
        tree = drive("dump")
        assert yes in tree and no not in tree, (yes, no, tree[:2200])
        assert cmd.read_bytes() == expect, cmd.read_bytes()

    def query(text):
        drive("text", "entry", "Search cheats", text)

    def key(*args):
        focused = json.loads(s.check_output(['hyprctl', 'activewindow', '-j']))
        assert focused.get('pid') == pid, 'Refusing to send keys to another window'
        s.run(["wtype", *args], check=True, env=env, timeout=4)
        time.sleep(0.35)

    try:
        time.sleep(1.3)
        win = next(w for w in json.loads(s.check_output(["hyprctl", "clients", "-j"])) if w["pid"] == pid)
        assert bool(win["xwayland"]) == (backend == "x11")
        bus = Gio.bus_get_sync(Gio.BusType.SESSION, None)

        def lookup(method, name):
            return bus.call_sync(
                "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", method,
                GLib.Variant("(s)", (name,)), None, 0, 3000, None).unpack()[0]

        owner = lookup("GetNameOwner", "io.github.spaghetticodez.kaka")
        assert lookup("GetConnectionUnixProcessID", owner) == pid
        bus.call_sync(
            owner, "/io/github/spaghetticodez/kaka/window/1", "org.gtk.Actions", "Activate",
            GLib.Variant("(sava{sv})", ("cheats", [GLib.Variant("s", "abc123")], {})),
            None, 0, 3000, None)
        time.sleep(0.9)

        # 1. Open: roots visible (group collapsed), counter counts the on script.
        check("Player")
        check("Speed")
        check("1 active")
        assert 'Inf ammo' not in drive('dump'), 'collapsed child must not show'
        assert "toggle button: 'Active only' off" in drive('states'), drive('states')

        # Expand all reveals the plain group. The off script stays off and sends nothing.
        drive('click', 'button', 'Expand all')
        time.sleep(0.3)
        opened = drive('dump')
        assert 'Inf ammo' in opened and 'Gold' in opened and 'Secret' not in opened, opened[:2200]
        assert "'Locked' ON" not in drive('states')
        assert cmd.read_bytes() == initial
        # Stars are local bookmarks. Neither the row button nor filters send a command.
        drive('click', 'toggle button', 'Favourite Gold')
        check('Gold')
        assert 'Gold' in (data / 'favourites.json').read_text()
        drive('click-deepest', 'button', 'Close')
        time.sleep(0.6)
        bus.call_sync(
            owner, '/io/github/spaghetticodez/kaka/window/1', 'org.gtk.Actions', 'Activate',
            GLib.Variant('(sava{sv})', ('cheats', [GLib.Variant('s', 'abc123')], {})),
            None, 0, 3000, None)
        time.sleep(0.9)
        drive('click', 'toggle button', 'Favourites')
        check('Gold', 'Inf ammo')
        query('player')
        check('Gold', 'Speed')
        drive('click', 'toggle button', 'Active only')
        check('No matching cheats', 'Gold')
        drive('click', 'toggle button', 'Active only')
        query('')
        publish(base.replace('Gold', 'Gems'))
        time.sleep(0.8)
        check('Unavailable favourites', 'Gems')
        publish(base + rec(7, 'Gold', 1, 2))
        time.sleep(0.8)
        check('Unavailable favourites', 'Favourite Gold')
        publish(base.replace('rec\t3\t', 'rec\t30\t'))
        time.sleep(0.8)
        check('Gold', 'Unavailable favourites')
        drive('click', 'toggle button', 'Favourite Gold')
        check('No favourites yet', 'Gold')
        drive('click', 'toggle button', 'Favourites')
        drive('click', 'toggle button', 'Favourite Player')
        check('Player')
        drive('click', 'toggle button', 'Favourites')
        check('Gold', 'Speed')
        check('Inf ammo', 'Locked')
        drive('click', 'toggle button', 'Favourite Player')
        check('No favourites yet', 'Player')
        drive('click', 'toggle button', 'Favourites')
        drive('click', 'button', 'Collapse all')
        check('Player', 'Inf ammo')
        assert 'Secret' not in drive('dump')
        assert cmd.read_bytes() == initial

        # 2. Active only: off roots hide, the on row's ancestor stays; nothing sent.
        drive("click", "toggle button", "Active only")
        check("Player", "Speed")
        check("1 active")
        assert "toggle button: 'Active only' ON" in drive("states")

        # 3. Query matching only an off row: no match while filtering.
        query("speed")
        check("No matching cheats", "Speed")

        # 4. Clear: the ancestor returns, the off root stays hidden (toggle on).
        query("")
        check("Player", "Speed")
        check("1 active")

        # 5. Search auto-expands the group; the off child stays hidden.
        query("ammo")
        check("Inf ammo", "Gold")
        check("1 active")

        # 6. Deliberate command on the off root; pending-aware: with the toggle
        #    back on, it stays visible before the producer acks, then the
        #    counter follows the acknowledged state.
        query("")
        drive("click", "toggle button", "Active only")
        check("Speed")
        drive("click", "switch", "Speed")
        expect = initial + b"2\ton\t4\n"
        check("Speed", "ZZZ", expect)
        assert "'Speed' ON" in drive("states")
        drive("click", "toggle button", "Active only")
        check("Speed", "ZZZ", expect)
        publish(on4)
        time.sleep(0.8)
        check("Speed", "ZZZ", expect)
        check("2 active", "ZZZ", expect)

        # 7. Everything off: dedicated page while the toggle is on; counter 0.
        publish(alloff)
        time.sleep(5.5)  # let the pending Speed command expire
        check("No active cheats", "Speed", expect)
        check("0 active", "ZZZ", expect)
        drive("click", "toggle button", "Active only")
        check("Player", "ZZZ", expect)
        check("Speed", "ZZZ", expect)
        check("0 active", "ZZZ", expect)

        # 8. Close: Escape closes the dialog, window close quits the app with 0.
        query("")
        time.sleep(0.3)
        key("-k", "Escape")
        time.sleep(0.6)
        s.run(["hyprctl", "dispatch", f"hl.dsp.window.close({{ window = 'pid:{pid}' }})"], check=True)
        assert app.wait(timeout=6) == 0
        print(backend, "active view OK", flush=True)
    finally:
        running.set()
        if app.poll() is None:
            app.terminate()
        app.wait(timeout=5)


def main():
    args = sys.argv[1:]
    if not args or args[0] in ("-h", "--help"):
        raise SystemExit(__doc__)
    binary = Path(args[0]).resolve()
    if not binary.is_file() or not os.access(binary, os.X_OK):
        raise SystemExit(f"not an executable: {binary}")
    backends = args[1:] or ["wayland", "x11"]
    for backend in backends:
        if backend not in ("wayland", "x11"):
            raise SystemExit(f"unknown backend {backend!r}")
        run(binary, backend)


if __name__ == "__main__":
    main()
