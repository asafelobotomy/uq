#!/usr/bin/env bash
# packaging/splash/uq-boot-splash: draws from /etc/uq/boot-splash.conf with only root-owned
# inputs, checks what it drew, and rebuilds the initramfs only when uQ's splash is in use.
# A fake qml stands in for splash/Render.qml (it records its arguments and writes PNG headers).
set -u
root=$(cd "$(dirname "$0")/../.." && pwd)
fail=0
bad() { echo "FAIL: $*"; fail=1; }
t=$(mktemp -d)
trap 'rm -rf "$t"' EXIT

r=$t/root
mkdir -p "$r/etc/uq" "$r/usr/share/uq/splash" "$t/bin"
cp "$root/splash/uq.script" "$r/usr/share/uq/splash/"
for tv in rosewood-dark graphite-dark graphite-light; do
    mkdir -p "$r/usr/share/uq/themes/rendered/$tv"
    printf '{\n  "colors": {\n    "bg": "#2a1d1f",\n    "surface": "#36282a",\n    "text": "#efdcdc",\n    "accent": "#d4737f",\n    "border": "#655658"\n  }\n}\n' \
        > "$r/usr/share/uq/themes/rendered/$tv/tokens.json"
done
mkdir -p "$r/usr/share/uq/wallpapers/uq/rosewood-dark"
: > "$r/usr/share/uq/wallpapers/uq/rosewood-dark/contour.jpg"

cat > "$t/bin/qml" <<FAKE
#!/bin/bash
echo "\$*" > "$t/qml.args"
out=\$3
[ -n "\${FAKE_QML_JUNK:-}" ] && { echo junk > "\$out/background.png"; echo junk > "\$out/dot.png"; exit 0; }
printf '\x89PNG\r\n\x1a\nbg' > "\$out/background.png"
printf '\x89PNG\r\n\x1a\ndot' > "\$out/dot.png"
FAKE
chmod +x "$t/bin/qml"
printf '#!/bin/sh\necho rebuilt >> "%s/rebuild.log"\n' "$t" > "$t/bin/rebuild"
chmod +x "$t/bin/rebuild"

run() { # $1 = Plymouth theme in use
    rm -f "$t/rebuild.log" "$t/qml.args"
    UQ_SPLASH_ROOT=$r UQ_SPLASH_QML=$t/bin/qml UQ_SPLASH_REBUILD=$t/bin/rebuild \
        UQ_SPLASH_CURRENT="echo $1" UQ_SPLASH_RUN_AS='' \
        bash "$root/packaging/splash/uq-boot-splash" > "$t/out.log" 2>&1
}
out=$r/var/lib/uq/splash

printf 'theme=rosewood\nvariant=dark\nstyle=contour\n' > "$r/etc/uq/boot-splash.conf"
run uq || bad "a good conf failed: $(cat "$t/out.log")"
for f in background.png dot.png uq.script; do [ -s "$out/$f" ] || bad "$f not written"; done
grep -q "^conf.bg_r = 0.1647;$" "$out/uq.script" || bad "uq.script lacks the background colour"
grep -q "^conf.accent_b = 0.4980;$" "$out/uq.script" || bad "uq.script lacks the accent colour"
grep -q 'Plymouth.SetDisplayPasswordFunction' "$out/uq.script" || bad "uq.script lacks the shipped script"
grep -q "#2a1d1f #36282a #655658 #efdcdc #d4737f .*/uq/rosewood-dark/contour.jpg$" "$t/qml.args" ||
    bad "qml got the wrong arguments: $(cat "$t/qml.args")"
grep -q rebuilt "$t/rebuild.log" 2>/dev/null || bad "the initramfs wasn't rebuilt with uQ's splash in use"

# Another Plymouth theme in use: draw, but leave the initramfs alone.
run spinner || bad "drawing with another theme in use failed"
[ ! -e "$t/rebuild.log" ] || bad "rebuilt the initramfs for another Plymouth theme"

# Names that aren't plain, themes that aren't shipped and unknown styles fall back to
# Graphite and Orbit; a missing wallpaper draws the card without one.
printf 'theme=../../etc\nvariant=light\nstyle=$(reboot)\n' > "$r/etc/uq/boot-splash.conf"
run spinner || bad "a hostile conf wasn't drawn with the defaults"
grep -q "for graphite-light, orbit" "$out/uq.script" || bad "hostile names weren't replaced: $(head -1 "$out/uq.script")"
case "$(cat "$t/qml.args")" in *.jpg*) bad "a wallpaper was passed that doesn't exist" ;; esac

# Something that isn't a PNG is never installed.
printf 'theme=rosewood\nvariant=dark\nstyle=orbit\n' > "$r/etc/uq/boot-splash.conf"
before=$(md5sum "$out/background.png")
FAKE_QML_JUNK=1 run uq && bad "junk output was accepted"
[ "$(md5sum "$out/background.png")" = "$before" ] || bad "junk output replaced the splash"
[ ! -e "$t/rebuild.log" ] || bad "rebuilt the initramfs after a failed drawing"

[ "$fail" = 0 ] && echo "boot_splash: ok"
exit "$fail"
