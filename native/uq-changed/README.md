# uq-changed

A setting that isn't at its default looks the same in every uQ app's settings window as in uQ
Settings: a tinted row with a bar at its left edge, and a small button that says what the default
is and puts it back.

Version: **1.0.0**. One file, `UqChangedMark.qml` (Qt Quick, no Kirigami, no icon theme): vendor
it unchanged, list it in `uq/native.toml` and run `scripts/check-uq-native.sh`. How to use it is
at the top of the file.

- **One switch.** Whether anything is marked is *Highlight changed settings* in uQ Settings. uQ
  writes it to `tokens.json` (`highlight_changed`), and uq-theme 1.3.0 gives it as
  `tokens.highlightChanged`; bind `on: Theme.tokens.highlightChanged !== false`. Off uQ, or with
  an older one, it is on. Apps don't add a switch of their own.
- **What counts as changed**: the value now isn't the one the app starts with on a new
  computer. Something with no default (a list the user fills, a login) is never marked.
- **Apps drawn with something else** follow the same look by hand: the accent colour at 9 % behind
  the row, a 3 px accent bar at its left edge, the put-back button after the label, and the
  words "Changed from the default (…)". Web apps get the switch as `data-uq-changed="off"` on
  `<html>` (uq-tokens 1.2.0).
- An app's page in uQ Settings needs none of this: it says which settings changed and Settings
  draws the marks (docs/settings-pages.md, "Marking changed settings").
