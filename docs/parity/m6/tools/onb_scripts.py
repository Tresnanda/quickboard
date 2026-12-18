"""Write the onboarding still scripts (scripts/onb-*.json) and print each one's snap time.

Each state extends the one before it, as in reference/m0/screens.md. Taps wait up to 5 s for
their element; every script ends by moving the pointer off the window's controls.
"""
import json, pathlib
OUT = pathlib.Path(__file__).parent / "scripts"
G = {"t": 0.1, "key": "onb-get-started", "wait_s": 20, "type": "mark", "name": "ready"}
def tap(t, key): return {"t": t, "key": key, "wait_s": 5}
base = [G]
steps = {
    "onb-01-welcome": ([], 3.0),
    "onb-02-save-empty": ([tap(0.5, "onb-get-started")], 2.5),
    "onb-02-save-filled": ([
        {"t": 2.0, "focus_key": "onb-name", "ring": False}, {"t": 2.1, "type": "type", "text": "Work email"},
        {"t": 2.6, "focus_key": "onb-value", "ring": False},
        {"t": 2.7, "type": "type", "text": "sam.rivera@example.com"}], 4.5),
    "onb-03-summon-idle": ([tap(3.5, "onb-save")], 6.9),
    "onb-03-summoned": ([{"t": 6.0, "shortcut": "ctrl+alt+space"},
                         {"t": 7.0, "type": "key", "name": "Escape"}], 9.0),
    "onb-04-tray-idle": ([tap(8.0, "onb-got-it")], 10.0),
    "onb-04-tray-shown": ([{"t": 10.0, "shortcut": "ctrl+alt+shift+space"}], 11.5),
    "onb-04-tray-gotit": ([{"t": 11.5, "shortcut": "ctrl+alt+shift+space"}], 13.0),
    "onb-05-setup-off": ([tap(13.0, "onb-got-it")], 15.0),
    "onb-05-setup-clip-on": ([tap(15.0, "onb-clipboard-history")], 17.0),
    "onb-06-finish": ([tap(17.0, "onb-continue")], 18.6),
}
acc = list(base)
for name, (more, snap) in steps.items():
    acc += more
    script = acc + [{"t": acc[-1]["t"] + 0.05, "type": "move", "x": 4, "y": 300}]
    (OUT / f"{name}.json").write_text(json.dumps(script) + "\n")
    print(name, snap)
