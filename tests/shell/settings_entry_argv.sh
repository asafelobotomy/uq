#!/usr/bin/env bash
# Quick settings' Settings button and the Status island's dropdown links must run only the fixed
# argv quickui.js settingsArgv() builds (["uqctl","settings"] or with one known page id, never a
# shell string), and the button must close the panel.
set -u
root=$(cd "$(dirname "$0")/../.." && pwd)
f="$root/shell/quick/SettingsEntry.qml"
fail=0
[ -f "$f" ] || { echo "FAIL: $f missing"; exit 1; }
d="$root/shell/bar/status/DropFrame.qml"
for q in "$f" "$d"; do
    n=$(grep -c 'execDetached(U.settingsArgv(' "$q")
    [ "$n" = 1 ] || { echo "FAIL: expected exactly one execDetached(U.settingsArgv(...)) in $(basename "$q"), found $n"; fail=1; }
    if grep -n 'execDetached' "$q" | grep -v 'execDetached(U.settingsArgv('; then
        echo "FAIL: $(basename "$q") runs another command"; fail=1
    fi
done
js="$root/shell/logic/quickui.js"
grep -q 'return SETTINGS_PAGES.indexOf(page) >= 0 ? \["uqctl", "settings", page\] : \["uqctl", "settings"\];' "$js" \
    || { echo "FAIL: quickui.js settingsArgv is not the fixed argv"; fail=1; }
grep -q 'Surfaces.close()' "$f" || { echo "FAIL: SettingsEntry.qml does not close the panel"; fail=1; }
grep -q 'Accessible.name' "$f" || { echo "FAIL: SettingsEntry.qml has no Accessible.name"; fail=1; }
grep -q 'SettingsEntry' "$root/shell/quick/QuickSettings.qml" || { echo "FAIL: QuickSettings.qml does not use SettingsEntry"; fail=1; }
[ "$fail" = 0 ] && echo "settings_entry_argv: ok"
exit "$fail"
