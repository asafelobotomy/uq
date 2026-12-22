# uq-speed

`check-uq-speed.py` opens an app's real window in CI and fails when it opens slowly, keeps
working while nobody touches it, or doesn't quit. The first review of all the apps (December
2026) found a Bindle window that used most of a core because a hidden bar was animating, and a
kyko that woke 250 times a second. No test looked, so nobody knew.

```sh
python3 scripts/check-uq-speed.py -- ./build/myapp
python3 scripts/check-uq-speed.py --hides -- ./target/debug/myapp    # closing keeps it in the tray
```

| Check | Limit | Option |
|---|---|---|
| the window is up (best of 3 starts) | 4000 ms | `--open` |
| processor use while idle, with the programs it starts | 4% of one core | `--cpu` |
| wake-ups while idle | 40 a second | `--wakeups` |
| gone after its window is closed | 3000 ms | `--quit` |

The limits leave room for a slow, shared CI machine and a debug build: they catch a page that
never stops animating or a timer that runs wild, not a few milliseconds. Raise one only with a
comment saying what the app does with the time. The app gets a home folder, a session bus and an X
server of its own, so it starts as on its first run. Afterwards
whatever it left running or mounted there is ended, unmounted and removed; that never changes the
result. Needs Python 3 and Xvfb (`xorg-server-xvfb`).

```toml
[uq-speed]
version = "1.0.1"
files = ["scripts/check-uq-speed.py"]
```
