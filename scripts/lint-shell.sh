#!/usr/bin/env bash
# Fails (exit 1, listing file:line) if any .qml/.js under shell/, lock/ or greeter/, other than shell/core/UqText.qml,
# shell/core/UqInput.qml, shell/core/UqCopy.qml (an invisible plain-text TextEdit, only its way to
# the clipboard; nothing is ever shown in it) and shell/notif/builtin/NotifBody.qml,
#   - instantiates Text, Label, TextEdit or TextInput (qualified, aliased, inline, or with the
#     brace on the next line), or
#   - calls Qt.createQmlObject.
# It also fails on `name: name` inside a component (scripts/lint-self-binding.awk).
# All shell text must go through UqText (plain text only; spec §2.10). QtQuick.Controls Label
# defaults to AutoText, so it is as dangerous as a bare Text. NotifBody.qml is the one StyledText:
# it renders only logic/sanitize.js output (spec §2.5).
set -u
cd "$(dirname "$0")/.." || exit 2

# shellcheck source=scripts/lib-qml-lint.sh
. scripts/lib-qml-lint.sh

dirs=()
for d in shell lock greeter; do [ -d "$d" ] && dirs+=("$d"); done
[ ${#dirs[@]} = 0 ] && exit 0
mapfile -t files < <(find "${dirs[@]}" -type f \( -name '*.qml' -o -name '*.js' \) ! -path 'shell/core/UqText.qml' \
    ! -path 'shell/core/UqInput.qml' ! -path 'shell/core/UqCopy.qml' ! -path 'shell/notif/builtin/NotifBody.qml' | sort)
[ ${#files[@]} = 0 ] && exit 0

hits=$(qml_lint_hits "${files[@]}")
if [ -n "$hits" ]; then
    echo "lint-shell: Text/Label/TextEdit/TextInput objects and Qt.createQmlObject are forbidden" >&2
    echo "in shell/, lock/ and greeter/ outside shell/core/UqText.qml (and TextInput in shell/core/UqInput.qml, StyledText" >&2
    echo "in shell/notif/builtin/NotifBody.qml); use UqText:" >&2
    echo "$hits" >&2
    exit 1
fi

hits=$(awk -f scripts/lint-self-binding.awk "${files[@]}" "${files[@]}")
if [ -n "$hits" ]; then
    echo "lint-shell: 'name: name' inside a component sets the property to itself (undefined);" >&2
    echo "add 'pragma ComponentBehavior: Bound' to the file:" >&2
    echo "$hits" >&2
    exit 1
fi
