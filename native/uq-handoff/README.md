# uq-handoff

How an app hands a job to the uQ app that owns it, kept once: a virus check goes to oysterAV
(`oyst-cli scan PATH... --ndjson`, contract `oyst-scan` 1 in `compat/family.toml`) and a download
goes to hauler (`hauler fetch URL --to FILE --from APP --json`). Before this kit, six apps read
oysterAV's answer with their own code and seven spoke to hauler their own way, with their own
retry times and "not installed" texts (one named a package that doesn't exist).

Only the contract is here: the program paths and package name, the exit codes, the busy wait,
and how an answer reads. Running the program (sync or async, in a sandbox, with progress and a
Cancel) stays the app's, since each app does that differently.

| File | For |
|---|---|
| `uq_handoff.rs` | Rust (needs `serde_json`): `oyst_cli`, `read_scan` → `ScanAnswer` (`Clean`, `Threats`, `Failed`, `Busy`), `scan_percent`, `OYST_MISSING`; `hauler_program`, `fetch_args`, `read_fetch_line`, `fetch_outcome` |
| `uqhandoff.h`, `uqhandoff.cpp` | Qt (Core): the same, `uqhandoff::readScan`, `fetchArgs`, `readFetchLine`, `fetchOutcome` |

The rules every app keeps:

- The app never moves or deletes a file because of a scan. oysterAV does that: from 0.28 it
  quarantines a confirmed threat itself and tells the person, and still answers exit 1, so the
  file may be gone from its path. For anything less certain the person picks Quarantine, which
  goes to oysterAV too (`oyst-cli quarantine add`); that failing because the file is already
  gone is no error to show.
- Busy (exit 3): ask again every `OYST_BUSY_DELAY` (5 s), `OYST_BUSY_TRIES` (60) times, as oysterAV's contract says.
- Only exit 0 with `clean: true` and no pack errors is clean. Exit 1 is a threat even when none is named; exit 5 means ClamAV is missing; anything else could not check, never clean.
- hauler exit 2 (or no hauler, or one too old for `fetch`): download it yourself. Exit 3:
  someone removed it in hauler, so treat it as cancelled and don't download it yourself.

Updates are bindleUP's job, which gives one rule for every app (no code here, as each app
reads its own release feed):

- A copy the package manager owns (pacman, the AUR) never downloads or installs a newer version
  of itself. When it tells you one is out, it says these words: "It arrives with your system
  updates: run bindleup, or your AUR helper." (appOFholding, emobie, noti-fi, oysterAV).
- Only a copy in a folder you own (`~/.local`, an AppImage) may replace itself, after showing
  what it will do.

Pin the copy in `uq/native.toml`:

```toml
[uq-handoff]
version = "1.0.0"
files = ["src/uq_handoff.rs"]
```

## Tests

```sh
cargo test --manifest-path native/uq-handoff/test/Cargo.toml
cargo clippy --manifest-path native/uq-handoff/test/e2024/Cargo.toml -- -D warnings
cmake -S native/uq-handoff/test -B /tmp/uqhandoff && cmake --build /tmp/uqhandoff && ctest --test-dir /tmp/uqhandoff
```
