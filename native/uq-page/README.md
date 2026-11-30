# uq-page

`uq-page.js`: the five small helpers every Settings page's `logic.js` wrote for itself.

| Function | What it does |
|---|---|
| `isCancelled(result)` | A `ctx.command.run` answer that says the person cancelled (closed the password prompt). Not a failure. |
| `isObject(value)` | A plain object: not `null`, not a list. |
| `plural(n, one, many)` | `"1 file"`, `"3 files"`. |
| `clip(value, limit)` | Anything as short single-line text: control characters become spaces, longer than `limit` (200) is cut with `…`. |
| `withNote(notes, key, note)` | A new notes object with `key` set, or removed when `note` is `null` or `undefined`. |

What a page does with an answer (its `envelope`, `argsProblem`, `problemOf`) depends on what its
own program prints and stays in the page.

## In a page

Copy `uq-page.js` unchanged into the page's folder, beside `logic.js`, and import it there:

```js
.pragma library
.import "uq-page.js" as UqPage

function rows(result) {
    if (UqPage.isCancelled(result))
        return [];
    ...
}
```

QML that used `Logic.plural(...)` can keep doing so if `logic.js` keeps a one-line function that
calls `UqPage.plural`, or import `uq-page.js` itself. Pin the copy in `uq/native.toml`:

```toml
[uq-page]
version = "1.0.0"
files = ["uq/pages/myapp/uq-page.js"]
```

The file is installed with the rest of the page folder. In Node tests, uq-pagetest's
`loadLogic` follows the `.import` line, so `logic.js` loads as before.

## Tests

```sh
node --test native/uq-page/test/uq-page.test.mjs
```
