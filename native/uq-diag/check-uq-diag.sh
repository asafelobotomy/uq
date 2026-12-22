#!/usr/bin/env bash
# check-uq-diag.sh <pinned-version> <vendored file>...
# Drift check for vendored uq-diag files (uq_diag.rs, uq_problem.rs, uqdiag.h, uqdiag.cpp, uq_diag.py, uq-diag.js): each file's
# `uq-diag X.Y.Z` header must be the pinned version and its contents exactly that release's
# (the checksums below), so a local edit shows up in CI. Copy it into a consuming repo as
# scripts/check-uq-diag.sh. Exit 0 when all match, 1 on any mismatch or missing file, 2 on bad usage.
set -u
declare -A SUMS=(
    [1.0.0/uq_diag.rs]=861dadd1d35a77f97aae66c2525388c7c1bce20615a60048429ffcc2d8998852
    [1.0.0/uqdiag.cpp]=eb1d55eadf33992ac35990106a074e724026c325c785fc00a9c9b2e2550d6d86
    [1.0.0/uqdiag.h]=889d86e7364b5bf75111665b4c50bf144f8de822fb6ec9c64af3fc4c8beb4fff
    [1.0.1/uq_diag.rs]=a3480bcbd583420923e1cffced45c9be48190fc99b22d60828d2f50ba3123dbc
    [1.0.1/uqdiag.cpp]=b542647423d06e451e592188f255900a7b39f6ca65ee1f55e8e1279a1d83dd48
    [1.0.1/uqdiag.h]=94e92614fdb20e6a67203e7fca09685afb35475bc3272611cb0c26c4f279620b
    [1.1.0/uq-diag.js]=3703182cfaefa18a6264784577db6aa178fd15efc22c57f6d4eb8b1dccb0d299
    [1.1.0/uq_diag.py]=7f6b3c47e1a5db067054f571492283d94937f04f316c631e45d5ccac40736fd3
    [1.1.0/uq_diag.rs]=53f0bcd42cfdd8c378c84a7ce7805a208ec4a9577a140ba0d672cfeeed5127f0
    [1.1.0/uq_problem.rs]=187893a4c2e33e6f19f8476f28ded73dcbc517779eb83d6e37be5ecc58544049
    [1.1.0/uqdiag.cpp]=c314cd95d27550be6e9b0d4e03a6e1828f3a08857edfe9fdee52a7a6235ac298
    [1.1.0/uqdiag.h]=7c0f9d2621b6379c13cff93bdf7534f608df74379319a62391e797ccb34f59e0
)
if [ $# -lt 2 ] || ! [[ $1 =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "usage: check-uq-diag.sh <pinned-version X.Y.Z> <vendored file>..." >&2
    exit 2
fi
pinned=$1; shift
status=0
for file in "$@"; do
    name=$(basename "$file")
    if [ ! -r "$file" ]; then
        echo "check-uq-diag: cannot read $file" >&2; status=1; continue
    fi
    found=$(head -n 3 "$file" | grep -m1 -oE 'uq-diag [0-9]+\.[0-9]+\.[0-9]+' | cut -d' ' -f2)
    if [ "$found" != "$pinned" ]; then
        echo "check-uq-diag: $file is uq-diag ${found:-?}, pinned $pinned" >&2; status=1; continue
    fi
    want=${SUMS[$pinned/$name]:-}
    have=$(sha256sum "$file" | cut -d' ' -f1)
    if [ -z "$want" ]; then
        echo "check-uq-diag: this script does not know uq-diag $pinned $name; copy the newer script" >&2; status=1
    elif [ "$want" != "$have" ]; then
        echo "check-uq-diag: $file was edited (it is not uq-diag $pinned's $name); copy it again from uQ" >&2; status=1
    else
        echo "check-uq-diag: $file is uq-diag $found"
    fi
done
exit $status
