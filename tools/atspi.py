"""AT-SPI driver for the opt-in GUI check in this directory.

Vendored from the Hermes rust-linux-desktop skill (MIT). KaKa does not import
this at runtime; tools/active_view_check.py calls it as a subprocess.

Usage:  /usr/bin/python3 tools/atspi.py <pid> dump
        /usr/bin/python3 atspi.py <pid> click "<role>" "<name>" [nth]
        /usr/bin/python3 atspi.py <pid> text "<role>" "<name>" "<new text>"
        /usr/bin/python3 atspi.py <pid> states
        /usr/bin/python3 atspi.py <pid> focus
        /usr/bin/python3 atspi.py <pid> click-deepest "<role>" "<name>"
Roles are AT-SPI role names ("button", "toggle button", "menu item", "text",
"combo box", ...). Unnamed popover menu items: name "" plus index.
`click` counts only hits that have an action, so an AdwSwitchRow (row and inner
switch share role "switch" and the title) is toggled with plain `click switch "<title>"`.
`states` prints every actionable switch / toggle button with ON/off.
`focus` prints the focused widget(s) with their parent and grandparent names, e.g. to
check that a failed Save moved focus to the field to fix (buttons are often unnamed
beyond their label, so the ancestors identify the row).
`click-deepest` clicks the most deeply nested actionable match: a dialog's own `Close` /
`Cancel` instead of the main window's header button with the same name (which would
quit the app).
"""
import sys
import time
import warnings

import gi

warnings.filterwarnings("ignore", category=DeprecationWarning)
gi.require_version("Atspi", "2.0")
from gi.repository import Atspi  # noqa: E402


def app(pid):
    d = Atspi.get_desktop(0)
    for i in range(d.get_child_count()):
        a = d.get_child_at_index(i)
        if a and a.get_process_id() == pid:
            return a
    raise SystemExit(f"no AT-SPI app for pid {pid}")


def walk(node, depth=0):
    yield node, depth
    for i in range(node.get_child_count()):
        child = node.get_child_at_index(i)
        if child is not None:
            yield from walk(child, depth + 1)


def showing(node):
    s = node.get_state_set()
    return s.contains(Atspi.StateType.SHOWING) and s.contains(Atspi.StateType.VISIBLE)


def label(node):
    name = node.get_name() or ""
    if not name:
        try:
            name = Atspi.Text.get_text(node.get_text_iface(), 0, -1) or ""
        except Exception:
            name = ""
    return name.replace("\n", "\\n")


def has_action(node):
    action = node.get_action_iface()
    return action is not None and action.get_n_actions() > 0


def dump(pid):
    for node, depth in walk(app(pid)):
        if depth > 1 and not showing(node):
            continue
        role = node.get_role_name()
        if role in ("filler", "panel", "grouping") and not label(node):
            continue
        sens = "" if node.get_state_set().contains(Atspi.StateType.SENSITIVE) else " [insensitive]"
        print(f"{'  ' * depth}{role}: {label(node)!r}{sens}")


def find(pid, role, name, nth=0, actionable=False):
    hits = [
        n
        for n, _ in walk(app(pid))
        if showing(n) and n.get_role_name() == role and label(n) == name and (not actionable or has_action(n))
    ]
    if len(hits) <= nth:
        kind = "actionable " if actionable else ""
        raise SystemExit(f"not found: {kind}{role} {name!r} #{nth} (hits={len(hits)})")
    return hits[nth]


def click(pid, role, name, nth=0, node=None):
    node = node or find(pid, role, name, nth, actionable=True)
    action = node.get_action_iface()
    names = [action.get_action_name(i) for i in range(action.get_n_actions())]
    idx = next((i for i, n in enumerate(names) if n in ("click", "activate", "press", "toggle")), 0)
    print(f"{names[idx]} {role} {name!r}: {action.do_action(idx)}")
    time.sleep(0.6)


def click_deepest(pid, role, name):
    hits = [
        (d, n)
        for n, d in walk(app(pid))
        if showing(n) and n.get_role_name() == role and label(n) == name and has_action(n)
    ]
    if not hits:
        raise SystemExit(f"not found: actionable {role} {name!r}")
    click(pid, role, name, node=max(hits, key=lambda h: h[0])[1])


def set_text(pid, role, name, text):
    node = find(pid, role, name)
    editable = node.get_editable_text_iface()
    editable.delete_text(0, node.get_text_iface().get_character_count())
    editable.insert_text(0, text, len(text.encode()))
    print(f"text {role} {name!r} = {text!r}")
    time.sleep(0.3)


def states(pid):
    for node, _ in walk(app(pid)):
        if not showing(node) or node.get_role_name() not in ("switch", "toggle button", "check box"):
            continue
        if not has_action(node):
            continue
        st = node.get_state_set()
        on = st.contains(Atspi.StateType.CHECKED) or st.contains(Atspi.StateType.PRESSED)
        print(f"{node.get_role_name()}: {label(node)!r} {'ON' if on else 'off'}")


def focus(pid):
    found = False
    for node, _ in walk(app(pid)):
        if not node.get_state_set().contains(Atspi.StateType.FOCUSED):
            continue
        found = True
        parent = node.get_parent()
        grand = parent.get_parent() if parent is not None else None
        names = [label(n) if n is not None else "" for n in (parent, grand)]
        print(f"focused {node.get_role_name()}: {label(node)!r} parent={names[0]!r} grandparent={names[1]!r}")
    if not found:
        print("no focused widget")


if __name__ == "__main__":
    pid, cmd = int(sys.argv[1]), sys.argv[2]
    if cmd == "dump":
        dump(pid)
    elif cmd == "click":
        click(pid, sys.argv[3], sys.argv[4], int(sys.argv[5]) if len(sys.argv) > 5 else 0)
    elif cmd == "text":
        set_text(pid, sys.argv[3], sys.argv[4], sys.argv[5])
    elif cmd == "states":
        states(pid)
    elif cmd == "focus":
        focus(pid)
    elif cmd == "click-deepest":
        click_deepest(pid, sys.argv[3], sys.argv[4])
    else:
        raise SystemExit(f"unknown command {cmd!r}")
