#!/usr/bin/env bash
# Writes check-uq-native.sh from check-uq-native.sh.in with every kit's checksums: the current
# files' sums are added to each kit's SUMS (which keeps earlier releases'), so the script knows
# every release. Run after changing a kit's files and bumping its version (native/uq-consts:
# run its gen.py first). CI fails when check-uq-native.sh or a SUMS file is out of date.
set -eu
cd "$(dirname "$0")/.."
# kit  folder  file that carries the version  vendored files
kits=(
    "uq-theme native/uq-theme uq_theme.rs uq_theme.rs uqtheme.h uqtheme.cpp uqkdetheme.h uqkdetheme.cpp uq_theme.py"
    "uq-diag native/uq-diag uq_diag.rs uq_diag.rs uq_problem.rs uqdiag.h uqdiag.cpp uq_diag.py uq-diag.js"
    "uq-consts native/uq-consts uq_consts.rs uq_consts.rs uqconsts.h uq_consts.py uq-consts.js uq-consts.sh UqThemeBase.qml UqPick.qml"
    "uq-tokens web/uq-tokens uq-tokens.js uq-tokens.js uq-tokens.css uq-scrollbar.css"
    "uq-loc native/uq-loc check-loc.sh check-loc.sh"
    "uq-fs native/uq-fs uq_fs.rs uq_fs.rs"
    "uq-page native/uq-page uq-page.js uq-page.js"
    "uq-wheel native/uq-wheel uqwheel.h uqwheel.h uqwheel_quick.cpp uqwheel_widgets.cpp uq_wheel.py"
    "uq-qml native/uq-qml UqMenuItem.qml UqMenuItem.qml UqCombo.qml UqScrollBar.qml UqScrollView.qml IconButton.qml PillButton.qml ThemedSwitch.qml Toast.qml"
    "uq-handoff native/uq-handoff uq_handoff.rs uq_handoff.rs uqhandoff.h uqhandoff.cpp"
    "uq-qtapp native/uq-qtapp uqsettings.h uqsettings.h uqsettings.cpp uqmimeapps.h uqmimeapps.cpp"
    "uq-aur native/uq-aur aur-files.sh aur-files.sh"
    "uq-copy native/uq-copy UqCopy.qml UqCopy.qml UqErrorLine.qml UqCopyAction.qml uq_copy.py"
    "uq-nav native/uq-nav UqTapArea.qml UqTapArea.qml UqFocusRing.qml check-uq-nav.sh"
    "uq-speed native/uq-speed check-uq-speed.py check-uq-speed.py"
    "uq-changed native/uq-changed UqChangedMark.qml UqChangedMark.qml"
    "uq-pagetest templates/settings-page-tests FakeContext.qml FakeContext.qml tst_components.qml toml-lite.mjs load-logic.mjs stub/org/uq/settings/ErrorCard.qml stub/org/uq/settings/HelpTip.qml stub/org/uq/settings/SettingRow.qml stub/org/uq/settings/SettingsCard.qml stub/org/uq/settings/SettingsPage.qml stub/org/uq/settings/SettingsTab.qml stub/org/uq/settings/SwitchRow.qml stub/org/uq/settings/UqAppIcon.qml stub/org/uq/settings/UqComboBox.qml stub/org/uq/settings/UqLabel.qml stub/org/uq/settings/ValueSlider.qml stub/org/uq/settings/qmldir"
)
all=""
for k in "${kits[@]}"; do
    # shellcheck disable=SC2086
    set -- $k
    kit=$1 dir=$2 head=$3; shift 3
    v=$(head -n 5 "$dir/$head" | grep -m1 -oE "$kit [0-9]+\.[0-9]+\.[0-9]+" | cut -d' ' -f2)
    [ -n "$v" ] || { echo "gen-check: no '$kit X.Y.Z' header in $dir/$head" >&2; exit 1; }
    touch "$dir/SUMS"
    for f in "$@"; do
        h=$(head -n 5 "$dir/$f" | grep -m1 -oE "$kit [0-9]+\.[0-9]+\.[0-9]+" | cut -d' ' -f2)
        [ "$h" = "$v" ] || { echo "gen-check: $dir/$f is $kit ${h:-?}, $head is $v" >&2; exit 1; }
        grep -v "^\[$v/$f\]=" "$dir/SUMS" > "$dir/SUMS.new" || true
        mv "$dir/SUMS.new" "$dir/SUMS"
        echo "[$v/$f]=$(sha256sum "$dir/$f" | cut -d' ' -f1)" >> "$dir/SUMS"
    done
    sort -o "$dir/SUMS" "$dir/SUMS"
    all+=$(sed "s/^\[/[$kit\//" "$dir/SUMS")$'\n'
done
printf '%s' "$all" | awk 'NR==FNR { s = s "    " $0 "\n"; next } /^@SUMS@$/ { printf "%s", s; next } { print }' - native/check-uq-native.sh.in > native/check-uq-native.sh
chmod +x native/check-uq-native.sh native/gen-check.sh
