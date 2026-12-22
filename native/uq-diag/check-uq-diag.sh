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
    [1.1.0/uq-diag.js]=41c7373e25a3ec2df7121d6f76ddcb0b6b3efa54d3db728b746bc8cfcf440fca
    [1.1.0/uq_diag.py]=7f6b3c47e1a5db067054f571492283d94937f04f316c631e45d5ccac40736fd3
    [1.1.0/uq_diag.rs]=53f0bcd42cfdd8c378c84a7ce7805a208ec4a9577a140ba0d672cfeeed5127f0
    [1.1.0/uq_problem.rs]=187893a4c2e33e6f19f8476f28ded73dcbc517779eb83d6e37be5ecc58544049
    [1.1.0/uqdiag.cpp]=c314cd95d27550be6e9b0d4e03a6e1828f3a08857edfe9fdee52a7a6235ac298
    [1.1.0/uqdiag.h]=7c0f9d2621b6379c13cff93bdf7534f608df74379319a62391e797ccb34f59e0
    [1.1.1/uq-diag.js]=f3d036b6c5340e17e0244162075592ddf1e3768c32b40f3de8d86b1195650da4
    [1.1.1/uq_diag.py]=c60921081ab1df5115c822ce73413f2c2d64904fa201445a7a569552cee6d8ea
    [1.1.1/uq_diag.rs]=e06db76808edb4ab06d96cb09d79306ed162d700a87d27b35881dd1e6bab0b7d
    [1.1.1/uq_problem.rs]=0462687530f7f7d5f9c6c20475017dd74eaf8d96d95fd8d501cddf5154d14c35
    [1.1.1/uqdiag.cpp]=7b9aaa1dec5ec40f6bd2c053355fcf82928ac462b58fb4beaeac522bd0247da4
    [1.1.1/uqdiag.h]=dc7cdbbd755bad5785ad79daa5ae9ac44a00953497737679e4241ed772630559
    [1.1.2/uq-diag.js]=b7d0a52179f0d287d902e0cbe0db1c4874c9d4a87328563175e3d4d3345bd8ea
    [1.1.2/uq_diag.py]=63ebfb55065d63780b65972218ac9b6ec15204444b3b1b4b34b1610581cd66dc
    [1.1.2/uq_diag.rs]=736619ca64d71cd6e81a64b578e570f18f8fe35d01df90279c0b7acbf2b70db2
    [1.1.2/uq_problem.rs]=d459ddbc91680d5d61429cfc069726d985bf3faa00ca4e28f002699862500f60
    [1.1.2/uqdiag.cpp]=1df5ed1815be51a32c1ee0071d8bc73900919e5600f5a4a1fcd0a1fe17e9aa8c
    [1.1.2/uqdiag.h]=e74d574d42539f092908aba1f93aa0076ce578ce28b0ab3d4742342ed40c9180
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
