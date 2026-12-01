# uq-fs

The small file helpers uQ's Rust programs each wrote for themselves, once: `uq_fs.rs`, one file
with no dependencies beyond `std` (Unix only; editions 2021 and 2024).

| Function | What it does |
|---|---|
| `write_atomic(path, bytes)` | Writes a file so that a reader, a crash or a power cut sees the old file or the whole new one: temp file in the same folder, `fsync`, rename, `fsync` of the folder. Creates missing parent folders, keeps a replaced file's permission bits, and leaves no temp file behind when it fails. |
| `write_atomic_mode(path, bytes, mode)` | The same, with the permission bits set to exactly `mode` (`0o600` for a secret). The contents are never readable more widely on the way. |
| `find_on_path(program)`, `on_path(program)` | Where a program is, the way a shell finds it (an executable file in a folder of `$PATH`; a name with `/` is checked itself). Nothing is run. |
| `config_home()`, `data_home()`, `state_home()`, `cache_home()`, `base_dir(Base)` | The per-user XDG folders: the variable when it is an absolute path, else the place under `$HOME`. |
| `runtime_dir()` | `$XDG_RUNTIME_DIR` when absolute; no fallback. |
| `data_dirs()` | `data_home()` then `$XDG_DATA_DIRS` (default `/usr/local/share:/usr/share`), each once. |
| `percent_decode(bytes)`, `percent_decode_str(text)` | `%XX` to bytes (RFC 3986). A bad escape stays as it is; `+` stays a plus. |

The `*_from` and `*_in` variants take the environment as an argument, for tests.

uQ's own paths (`uq/theme/tokens.json`, the crash folder) are in [`uq-consts`](../uq-consts/),
not here.

## In an app

Copy `uq_fs.rs` unchanged into a crate, declare it (`mod uq_fs;`, with `#[rustfmt::skip]` if your
formatter settings differ) and pin it in `uq/native.toml`:

```toml
[uq-fs]
version = "1.0.0"
files = ["src/uq_fs.rs"]
```

`scripts/check-uq-native.sh` (see [`../README.md`](../README.md)) fails CI when the copy differs
from the release, and `--sync ../uq` updates it. A crate that needs the helpers in several places
re-exports what it uses (`pub(crate) use uq_fs::write_atomic;`) rather than vendoring twice.

Errors are `std::io::Error`; wrap them in your own error type where you call.

## Tests

```sh
cargo test --manifest-path native/uq-fs/test/Cargo.toml
```
