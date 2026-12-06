#!/usr/bin/env bash
# uQ's drive rule (packaging/udev/90-uq-drives.rules): the package installs it, udev reads it,
# and it hands UDisks2 the NTFS driver order (the kernel's "ntfs" first, ntfs3 after).
set -u
root=$(cd "$(dirname "$0")/../.." && pwd)
rules="$root/packaging/udev/90-uq-drives.rules"
fail=0
bad() { echo "FAIL: $*"; fail=1; }

grep -q 'packaging/udev/90-uq-drives.rules "$pkgdir/usr/lib/udev/rules.d/90-uq-drives.rules"' "$root/packaging/uq/PKGBUILD" ||
    bad "packaging/uq/PKGBUILD doesn't install the drive rule"
grep -q 'ENV{UDISKS_MOUNT_OPTIONS_NTFS_DRIVERS}="ntfs,ntfs3"' "$rules" || bad "the rule doesn't put the kernel's ntfs driver first"
# udev can't take ':' in a property name, so per-driver option keys (ntfs:ntfs3_defaults) never
# reach UDisks2 from a rule: keep them out.
grep -v '^#' "$rules" | grep -q 'UDISKS_MOUNT_OPTIONS_[A-Z0-9_]*:' && bad "a per-driver key in a udev rule is silently dropped"
if command -v udevadm >/dev/null 2>&1 && udevadm verify --help >/dev/null 2>&1; then
    udevadm verify --no-summary "$rules" || bad "udevadm verify rejects the drive rule"
else
    echo "skip: udevadm verify not available"
fi
[ "$fail" = 0 ] && echo "drive udev rule ok"
exit "$fail"
