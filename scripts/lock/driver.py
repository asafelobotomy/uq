#!/usr/bin/env python3
"""uQ's lock screen on a real Hyprland (run by scripts/lock-in-container.sh, as root).

Starts Hyprland as `tester` with uQ's lock options (allow_session_lock_restore, no xray), a desktop
app that logs what it is typed (probe.qml), and uQ's real lock config (lock/, `qs -p`). Keys come
from a uinput keyboard, so they go through Hyprland's input path like a person's. Checks:

  - the lock takes the keyboard: keys typed while locked never reach the desktop app
  - a wrong password keeps the session locked
  - kill -9 of the lock keeps the session locked, and a new uq-lock locks over it again
  - the right password unlocks, uq-lock exits 0 and keys reach the desktop again
  - a lock the compositor denies makes uq-lock exit non-zero (restarted by its unit) instead of
    idling on with no lock

  driver.py <repo>
Exit 0 all passed, 1 a check failed, 2 setup failed.
"""
import os, subprocess, sys, time, traceback
from evdev import UInput, ecodes as e

repo = sys.argv[1]
sys.excepthook = lambda *a: (traceback.print_exception(*a), sys.stdout.flush(), os._exit(2))
TESTER = "tester"
work = subprocess.run(["mktemp", "-d", "/tmp/lock.XXXXXX"], capture_output=True, text=True).stdout.strip()
os.chmod(work, 0o755)
cfg = os.path.join(work, "hypr.lua")
with open(cfg, "w") as f:
    f.write("""hl.monitor({ output = "", mode = "1280x720", position = "auto", scale = 1 })
hl.config({
    misc = { disable_hyprland_logo = true, disable_splash_rendering = true,
             allow_session_lock_restore = true, session_lock_xray = false },
    animations = { enabled = false },
    input = { kb_layout = "us", numlock_by_default = false, follow_mouse = 0 },
})
hl.device({ name = "at-translated-set-2-keyboard", enabled = false })
""")

kbd = UInput({e.EV_KEY: list(range(1, 128))}, name="Lock Test Keyboard", vendor=0x1234, product=0x4C4B,
             bustype=e.BUS_USB)
time.sleep(1.5)

rt = os.path.join(work, "rt")
os.makedirs(rt, mode=0o700, exist_ok=True)
subprocess.run(["chown", "-R", TESTER, work], check=True)
home = os.path.expanduser("~" + TESTER)
base_env = f"XDG_RUNTIME_DIR={rt} HOME={home} USER={TESTER} LOGNAME={TESTER}"
hypr = subprocess.Popen(["su", TESTER, "-c", f"env {base_env} LIBSEAT_BACKEND=seatd LIBGL_ALWAYS_SOFTWARE=1 "
                         f"Hyprland -c {cfg} >{work}/hypr.log 2>&1"])

def setup_fail(msg):
    print("SETUP: " + msg)
    for name in ("hypr.log", "probe.log", "lock1.log"):
        p = os.path.join(work, name)
        if os.path.exists(p):
            print(f"--- {name}\n" + open(p, errors="replace").read()[-3000:])
    sys.exit(2)

def sig():
    d = os.path.join(rt, "hypr")
    for _ in range(100):
        if os.path.isdir(d):
            for s in os.listdir(d):
                if os.path.exists(os.path.join(d, s, ".socket.sock")):
                    return s
        time.sleep(0.2)
    setup_fail("Hyprland never opened its socket")

SIG = sig()
wl = next(f for f in os.listdir(rt) if f.startswith("wayland-") and not f.endswith(".lock"))
env = f"{base_env} HYPRLAND_INSTANCE_SIGNATURE={SIG} WAYLAND_DISPLAY={wl} QT_QPA_PLATFORM=wayland"

def hc(*args):
    q = " ".join("'%s'" % a for a in args)
    return subprocess.run(["su", TESTER, "-c", f"env {env} hyprctl {q}"], capture_output=True, text=True).stdout

for _ in range(50):
    if "lock-test-keyboard" in hc("-j", "devices"):
        break
    time.sleep(0.2)
else:
    setup_fail("Hyprland did not pick up the uinput keyboard")

subprocess.Popen(["su", TESTER, "-c", f"env {env} qs -p {repo}/scripts/lock/probe.qml >{work}/probe.log 2>&1"])
for _ in range(50):
    if '"probe"' in hc("-j", "clients"):
        break
    time.sleep(0.2)
else:
    setup_fail("the probe window never appeared")
time.sleep(1)

KEYS = {c: getattr(e, "KEY_" + c.upper()) for c in "abcdefghijklmnopqrstuvwxyz"}
KEYS.update({str(d): getattr(e, f"KEY_{d}") for d in range(10)})

def tap(key):
    kbd.write(e.EV_KEY, key, 1); kbd.syn(); time.sleep(0.03)
    kbd.write(e.EV_KEY, key, 0); kbd.syn(); time.sleep(0.06)

def typed(s, enter=False):
    for c in s:
        tap(KEYS[c])
    if enter:
        tap(e.KEY_ENTER)
    time.sleep(0.4)

def probe_text():
    last = ""
    for line in open(f"{work}/probe.log", errors="replace"):
        i = line.find("probe:")
        if i >= 0:
            last = line[i + 6:].rstrip("\n")
    return last

def reached(s):
    """Type `s` and say whether it reached the desktop app."""
    before = probe_text()
    typed(s)
    return probe_text() != before

def log(name):
    p = os.path.join(work, name)
    return open(p, errors="replace").read() if os.path.exists(p) else ""

def start_lock(name):
    return subprocess.Popen(["su", TESTER, "-c", f"exec env {env} qs -p {repo}/lock >{work}/{name} 2>&1"])

def qs_pids(path_part):
    out = subprocess.run(["pgrep", "-u", TESTER, "-f", f"qs -p {path_part}$"], capture_output=True, text=True)
    return [int(p) for p in out.stdout.split()]

def wait_exit(proc, secs):
    try:
        return proc.wait(timeout=secs)
    except subprocess.TimeoutExpired:
        return None

def clear_field():
    """The checks above typed into the lock's password field; empty it first."""
    for _ in range(12):
        tap(e.KEY_BACKSPACE)

results = []
def check(name, ok, detail=""):
    results.append(ok)
    print(("PASS" if ok else "FAIL") + f": {name}" + (f" ({detail})" if detail else ""))

def focus_probe():
    hc("dispatch", 'hl.dsp.focus({ window = "title:probe" })')
    time.sleep(0.4)

focus_probe()
check("keys reach the desktop before locking", reached("abc"))

lock1 = start_lock("lock1.log")
time.sleep(4)
check("the lock takes the keyboard", not reached("zz"))

typed("wrongpass", enter=True)
time.sleep(3)
check("a wrong password keeps it locked", "password Failed" in log("lock1.log") and not reached("zz"),
      "lock1.log: " + log("lock1.log")[-300:].replace("\n", " | "))

for pid in qs_pids(f"{repo}/lock"):
    os.kill(pid, 9)
wait_exit(lock1, 5)
time.sleep(1)
check("kill -9 of the lock keeps it locked", not reached("zz"))

lock2 = start_lock("lock2.log")
time.sleep(4)
check("a new uq-lock locks over the dead one", wait_exit(lock2, 0.1) is None and not reached("zz"))

clear_field()
typed("rightpass1", enter=True)
rc = wait_exit(lock2, 15)
check("the right password unlocks and uq-lock exits 0", rc == 0,
      f"exit {rc}; lock2.log: " + log("lock2.log")[-300:].replace("\n", " | "))
focus_probe()
check("keys reach the desktop after unlocking", reached("ok"))

# A denied lock: with restore off, a lock over a dead one is refused by Hyprland.
hc("eval", "hl.config({ misc = { allow_session_lock_restore = false } })")
lock3 = start_lock("lock3.log")
time.sleep(4)
for pid in qs_pids(f"{repo}/lock"):
    os.kill(pid, 9)
wait_exit(lock3, 5)
lock4 = start_lock("lock4.log")
rc = wait_exit(lock4, 20)
# Quickshell either drops the lock (uq-lock exits 3) or hits a Wayland error on the dead lock
# object (exit 255): either way it must exit non-zero so its unit restarts it, never idle.
check("a denied lock makes uq-lock exit non-zero, not idle with no lock", rc not in (None, 0),
      f"exit {rc}; lock4.log: " + log("lock4.log")[-400:].replace("\n", " | "))
if rc is None:
    lock4.kill()
check("the session stays locked after the denial", not reached("zz"))
hc("eval", "hl.clear_crashed_lockscreen()")
time.sleep(1)

# --- Hyprland crashes while locked (uqctl lock-guard + uq-lock-run) ---
# start-hyprland brings a crashed compositor back with --safe-mode --locked: forced locked, no uQ
# config (so no allow_session_lock_restore, no shell). The guard, which outlives the compositor,
# must find the new one, see it locked with no lock screen, and start uq-lock through
# uq-lock-run, which lets it take the lock over. A fake `systemctl` stands in for the user
# manager: `show-environment` gives the current compositor (Hyprland imports it on start).
guard_bin = os.path.join(repo, "target/debug/uqctl")
if not os.access(guard_bin, os.X_OK):
    setup_fail("target/debug/uqctl isn't built")
bindir = os.path.join(work, "bin")
os.makedirs(bindir, exist_ok=True)
def write_exec(name, body):
    path = os.path.join(bindir, name)
    with open(path, "w") as f:
        f.write("#!/bin/sh\n" + body)
    os.chmod(path, 0o755)
    return path
def set_env(sig, wl):
    with open(os.path.join(work, "env.dump"), "w") as f:
        f.write(f"WAYLAND_DISPLAY={wl}\nHYPRLAND_INSTANCE_SIGNATURE={sig}\n")
write_exec("systemctl", f'[ "$2" = show-environment ] && exec cat {work}/env.dump\nexit 1\n')
start = write_exec("lock-start", f"""eval "$(sed 's/^/export /' {work}/env.dump)"
UQ_LOCK_QS=qs UQ_LOCK_CONFIG={repo}/lock setsid {repo}/packaging/uq-lock-run >>{work}/lockG.log 2>&1 &
""")
active = write_exec("lock-active", f'exec pgrep -u {TESTER} -f "qs -p {repo}/lock$" >/dev/null\n')
subprocess.run(["chown", "-R", TESTER, work], check=True)
set_env(SIG, wl)
guard = subprocess.Popen(["su", TESTER, "-c", f"exec env {env} PATH={bindir}:$PATH UQ_LOCK_GUARD_START={start} "
                          f"UQ_LOCK_GUARD_ACTIVE={active} {guard_bin} lock-guard >{work}/guard.log 2>&1"])
time.sleep(2)

lock5 = start_lock("lock5.log")
time.sleep(4)
check("locked before the crash", not reached("zz"))
subprocess.run(["pkill", "-SEGV", "-u", TESTER, "-x", "Hyprland"])
wait_exit(hypr, 10)
wait_exit(lock5, 10)
time.sleep(1)

hypr = subprocess.Popen(["su", TESTER, "-c", f"env {base_env} LIBSEAT_BACKEND=seatd LIBGL_ALWAYS_SOFTWARE=1 "
                         f"Hyprland --safe-mode --locked >{work}/hypr2.log 2>&1"])
old_sig = SIG
for _ in range(100):
    d = os.path.join(rt, "hypr")
    new = [x for x in os.listdir(d) if x != old_sig and os.path.exists(os.path.join(d, x, ".socket.sock"))]
    if new:
        SIG = new[0]
        break
    time.sleep(0.2)
else:
    setup_fail("the second Hyprland never opened its socket")
time.sleep(1)
socks = sorted(f for f in os.listdir(rt) if f.startswith("wayland-") and not f.endswith(".lock"))
wl = socks[-1]
env = f"{base_env} HYPRLAND_INSTANCE_SIGNATURE={SIG} WAYLAND_DISPLAY={wl} QT_QPA_PLATFORM=wayland"
set_env(SIG, wl)
for _ in range(50):
    if "lock-test-keyboard" in hc("-j", "devices"):
        break
    time.sleep(0.2)
subprocess.Popen(["su", TESTER, "-c", f"env {env} qs -p {repo}/scripts/lock/probe.qml >{work}/probe.log 2>&1"])

relocked = False
for _ in range(60):
    if qs_pids(f"{repo}/lock"):
        relocked = True
        break
    time.sleep(0.5)
check("after a crash while locked, the guard starts uq-lock on the new Hyprland", relocked,
      "guard.log: " + log("guard.log")[-400:].replace("\n", " | "))
time.sleep(4)
check("still locked after the crash", not reached("zz"))
clear_field()
typed("rightpass1", enter=True)
gone = False
for _ in range(30):
    if not qs_pids(f"{repo}/lock"):
        gone = True
        break
    time.sleep(0.5)
check("the right password unlocks the safe-mode session", gone,
      "lockG.log: " + log("lockG.log")[-400:].replace("\n", " | "))
focus_probe()
check("keys reach the desktop after that unlock", reached("ok"))
guard.terminate()

hypr.terminate()
print(f"lock: {sum(results)}/{len(results)} passed")
if not all(results):
    print("--- hypr.log (tail)\n" + log("hypr.log")[-2000:])
sys.exit(0 if all(results) else 1)
