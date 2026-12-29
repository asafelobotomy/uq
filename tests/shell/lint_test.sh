#!/usr/bin/env bash
# lint-shell.sh must fail on every form of Text/Label/TextEdit/TextInput (and createQmlObject)
# outside UqText.qml, and pass on the allowed forms.
set -u
root=$(cd "$(dirname "$0")/../.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/scripts" "$tmp/shell/core"
cp "$root/scripts/lint-shell.sh" "$root/scripts/lib-qml-lint.sh" "$root/scripts/lint-self-binding.awk" "$tmp/scripts/"
printf 'Text {\n  text: "x"\n}\n' > "$tmp/shell/core/UqText.qml"
printf 'TextInput {\n}\n' > "$tmp/shell/core/UqInput.qml"
fail=0

run() { (cd "$tmp" && scripts/lint-shell.sh 2>&1); }

bad() { # name, content, expected line
    printf '%b' "$2" > "$tmp/shell/Case.qml"
    if out=$(run); then echo "FAIL (accepted): $1"; fail=1
    else case "$out" in *"shell/Case.qml:$3"*) ;; *) echo "FAIL ($1): no file:line $3 in: $out"; fail=1;; esac; fi
    rm -f "$tmp/shell/Case.qml"
}
good() { # name, content
    printf '%b' "$2" > "$tmp/shell/Case.qml"
    if ! out=$(run); then echo "FAIL (rejected): $1: $out"; fail=1; fi
    rm -f "$tmp/shell/Case.qml"
}

good empty 'Item {\n}\n'
good UqText 'Item {\n  UqText { text: "x" }\n}\n'
good enums 'UqText {\n  textFormat: Text.PlainText\n  elide: Text.ElideRight\n}\n'
good props 'Item {\n  property string text: "a"\n  property string label: "Text"\n}\n'
good identifiers 'Item {\n  MyText { }\n  TextMetrics { }\n  LabelHelper { }\n}\n'

bad bare 'Item {\n    Text {\n    }\n}\n' 2
bad nospace 'Item {\n    Text{\n    }\n}\n' 2
bad qualified 'Item {\n    QQ.Text {\n    }\n}\n' 2
bad label 'Item {\n    Controls.Label {\n    }\n}\n' 2
bad plainlabel 'Item {\n    Label { }\n}\n' 2
bad textedit 'Item {\n    TextEdit { }\n}\n' 2
bad textinput 'Item {\n    TextInput { }\n}\n' 2
bad inline 'Item { Text { } }\n' 1
bad delegate 'ListView {\n    delegate: Text { text: x }\n}\n' 2
bad component 'Item {\n    Component { Text {\n    } }\n}\n' 2
bad nextline 'Item {\n    Text\n    {\n    }\n}\n' 2
bad nextline_prop 'ListView {\n    delegate: Label\n\n    {\n    }\n}\n' 2
bad deepqual 'Item {\n    A.B.Text { }\n}\n' 2
bad createqml 'Item {\n    Component.onCompleted: Qt.createQmlObject("x", this)\n}\n' 2
# `name: name` in a component reads the new object's own property, unless components are bound.
good selfdirect 'Item {\n    id: root\n    Menu { root: root }\n}\n'
good selfbound 'pragma ComponentBehavior: Bound\nItem {\n    id: root\n    Component { Menu { root: root } }\n}\n'
good selfafter 'Item {\n    id: root\n    Component {\n        Menu { }\n    }\n    Menu { root: root }\n}\n'
good selfnoid 'Item {\n    Component { Menu { left: left } }\n}\n'
bad selfcomponent 'Item {\n    id: root\n    Component {\n        Menu {\n            root: root\n        }\n    }\n}\n' 5
bad selfdelegate 'Item {\n    id: root\n    Repeater {\n        delegate: Row {\n            root: root\n        }\n    }\n}\n' 5
bad selfinline 'Item {\n    id: root\n    Component { Menu { root: root } }\n}\n' 3
printf 'function f() { return Qt.createQmlObject("x", p); }\n' > "$tmp/shell/x.js"
if run >/dev/null; then echo "FAIL (accepted): createQmlObject in .js"; fail=1; fi
rm -f "$tmp/shell/x.js"

# The notification body is the one StyledText outside UqText; only that exact path is allowed.
mkdir -p "$tmp/shell/notif/builtin"
printf 'Item {\n    Text {\n    }\n}\n' > "$tmp/shell/notif/builtin/NotifBody.qml"
if ! out=$(run); then echo "FAIL (rejected): Text in NotifBody.qml: $out"; fail=1; fi
printf 'Item {\n    Text {\n    }\n}\n' > "$tmp/shell/notif/builtin/Other.qml"
if out=$(run); then echo "FAIL (accepted): Text in notif/builtin/Other.qml"; fail=1
else case "$out" in *"shell/notif/builtin/Other.qml:2"*) ;; *) echo "FAIL (Other.qml): no file:line in: $out"; fail=1;; esac; fi
case "$out" in *"shell/notif/builtin/NotifBody.qml:"*) echo "FAIL: NotifBody.qml reported: $out"; fail=1;; esac
rm -rf "$tmp/shell/notif"

# lock/ is scanned too, with no exemptions of its own.
mkdir -p "$tmp/lock"
printf 'Item {\n    Text {\n    }\n}\n' > "$tmp/lock/Case.qml"
if out=$(run); then echo "FAIL (accepted): Text in lock/Case.qml"; fail=1
else case "$out" in *"lock/Case.qml:2"*) ;; *) echo "FAIL (lock): no file:line in: $out"; fail=1;; esac; fi
printf 'Item {\n    UqText { text: "x" }\n}\n' > "$tmp/lock/Case.qml"
if ! out=$(run); then echo "FAIL (rejected): UqText in lock/: $out"; fail=1; fi
printf 'TextInput {\n}\n' > "$tmp/lock/UqInput.qml"
if run >/dev/null; then echo "FAIL (accepted): TextInput in lock/UqInput.qml"; fail=1; fi
rm -rf "$tmp/lock"

# greeter/ is scanned too, with no exemptions of its own.
mkdir -p "$tmp/greeter"
printf 'Item {\n    Text {\n    }\n}\n' > "$tmp/greeter/Case.qml"
if out=$(run); then echo "FAIL (accepted): Text in greeter/Case.qml"; fail=1
else case "$out" in *"greeter/Case.qml:2"*) ;; *) echo "FAIL (greeter): no file:line in: $out"; fail=1;; esac; fi
printf 'Item {\n    UqText { text: "x" }\n}\n' > "$tmp/greeter/Case.qml"
if ! out=$(run); then echo "FAIL (rejected): UqText in greeter/: $out"; fail=1; fi
rm -rf "$tmp/greeter"

[ $fail = 0 ] && echo "lint_test ok"
exit $fail
