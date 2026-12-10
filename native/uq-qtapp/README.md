# uq-qtapp

The plumbing every native Qt app (reelo, uQbit, uQword, uQ Tasks, …) wrote for itself, kept once.
Before this kit, five apps carried the same settings code with only the key list changed, and
three the same mimeapps.list code with only the file types changed.

| File | For |
|---|---|
| `uqsettings.h`, `uqsettings.cpp` | the app's settings file (`~/.config/<app>/config.json`, or `$<APP>_CONFIG`): `Key` (bool, choice, int, text with a pattern), `Settings` (load, value, set, reset, `describe()` for `config show` and uQ Settings' page), `configPath`, `xdgDir`, `expandHome` |
| `uqmimeapps.h`, `uqmimeapps.cpp` | whether the app is the default for its types and making it so: `defaultFor`, `status`, `makeDefault`, `withDefaults` (only the user's file is written, every other line kept) |

The app keeps its own key list and file types, and a thin `config.h` / `defaultapp.h` over these:

```cpp
const QList<Key> &keys();                       // the app's settings
QString configPath() { return uqsettings::configPath("UQWORD_CONFIG", "uqword"); }
class Config : public uqsettings::Settings {
public:
    explicit Config(QString path = configPath()) : Settings(keys(), std::move(path)) {}
};
```

Rules every app keeps: only known keys with valid values are written; a bad or missing file means
the defaults; a text value never holds a `..` path part; the settings file and mimeapps.list are
replaced whole (QSaveFile), never half-written.

Pin the copy in `uq/native.toml`:

```toml
[uq-qtapp]
version = "1.0.0"
files = ["src/uqsettings.h", "src/uqsettings.cpp", "src/uqmimeapps.h", "src/uqmimeapps.cpp"]
```

An app that has no "make default" offer vendors only the two `uqsettings` files.

## Tests

```sh
cmake -S native/uq-qtapp/test -B /tmp/uqqtapp && cmake --build /tmp/uqqtapp && ctest --test-dir /tmp/uqqtapp
```
