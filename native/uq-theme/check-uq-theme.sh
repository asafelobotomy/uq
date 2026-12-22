#!/usr/bin/env bash
# check-uq-theme.sh <pinned-version> <vendored file>...
# Drift check for vendored uq-theme files (uq_theme.rs, uqtheme.h/.cpp, uqkdetheme.h/.cpp,
# uq_theme.py): each file's `uq-theme X.Y.Z` header must be the pinned version and its contents exactly that release's
# (the checksums below), so a local edit shows up in CI. Copy it into a consuming repo as
# scripts/check-uq-theme.sh. Exit 0 when all match, 1 on any mismatch or missing file, 2 on bad usage.
set -u
declare -A SUMS=(
    [1.0.0/uq_theme.rs]=1d7f38189426099831438fda3541e42f02ab282f1df54bafaf54f7f9d89c9708
    [1.0.0/uqtheme.cpp]=735f513fd3a54ad7b11e0970e2d7aa906a895e843bdca40ac21d8ba533f6685a
    [1.0.0/uqtheme.h]=4b3717e1708c131c6f164a992b8f846f97d5fa0d6b655ba0c649984333847940
    [1.1.0/uq_theme.py]=768d750f2f9766739b53374a182a38da6c0ce39ede36f32172b10c6e49643658
    [1.1.0/uq_theme.rs]=fa23bed661705a97898dbdcd3d2358a17e222219768b7597453812da76e87ef3
    [1.1.0/uqkdetheme.cpp]=8e5abe5a6ed4c92211cacaf6c65d6347911dee3bfcd0a87c70c11b8fb44c11b8
    [1.1.0/uqkdetheme.h]=db8ea34b1b3ae221cedef91bb49f8d216f3207c2b24fcafd89f3616cccd77eec
    [1.1.0/uqtheme.cpp]=4288d8434201fd06ec41045c8da02719beca81603e425bf055c33c56fb1ce64a
    [1.1.0/uqtheme.h]=9b4fa4044dea6dd4d747df2bd65daf4f85bea7954b1cdfb62244b61b1b41afb1
    [1.2.0/uq_theme.py]=ec0d8e07d7f6733b3f8d279eb5a1e57acedfb5c206a53ff4bf52cfae4f0f65cc
    [1.2.0/uq_theme.rs]=a8299e3dd2b52be02ae345a9483258496af0aa43b401d06f032faf9fe54db124
    [1.2.0/uqkdetheme.cpp]=39c7d27794f89a8130295b8981e47b361d7402264ec5e71510375154a26d8f2c
    [1.2.0/uqkdetheme.h]=77177cda0b0a605bf7eb35fd41c86ff7b98454f60229bd46e700084173e97fe8
    [1.2.0/uqtheme.cpp]=73715abedc383e576e482a1095b91a90426ba1b729b75dbaad6a2bee7480b8ec
    [1.2.0/uqtheme.h]=a3876f6e298f5a6a291830bdc1a4a99777b559e77cc21c96b1d672bbe8941db7
    [1.3.0/uq_theme.py]=b24bd1a3031da970d47057b57abdd5b9aae7fea60005bc21f3f99afb2ef24b5e
    [1.3.0/uq_theme.rs]=2a79e24ee33cd05af7dd4f21d64934bcc0da557b77d59244b26a9daf8f69853e
    [1.3.0/uqkdetheme.cpp]=3a265ff71422591340b34d5f2a80d123c8d60b24aa9ef887c7994d0066fa3803
    [1.3.0/uqkdetheme.h]=54065c674dcadcb9d0c62a100ea9da5df066671ad8a27f4585747551071fadd4
    [1.3.0/uqtheme.cpp]=3253b269d1af2f03920c5ffe594c36c2aa80aacc57360f404a58db68ec8986ba
    [1.3.0/uqtheme.h]=d984fa957b457aefccf0a50e0fa443787e7128bbccc0c7a954687274de50f5a1
    [1.4.0/uq_theme.py]=d2ef728868c7da7f7a1180767fea83b923d33cf2a11483e24f312b52819fc77f
    [1.4.0/uq_theme.rs]=c968e5ab43d9af3cbe900d752536599533206c93ac3014b263540d48106e35c0
    [1.4.0/uqkdetheme.cpp]=2f619c7d369a8e3e33c2b361e12fc9042ab509ee69b0c94fb20d491dbe9f3530
    [1.4.0/uqkdetheme.h]=c4d2ddc46d40e1ceab2330a5bef4054083123fb20a1b1c0f992dd6e752fb1543
    [1.4.0/uqtheme.cpp]=5b358c4d9dd4246772c4663733f8ce5041fe79710eef110d5ac348f40b5b3ef5
    [1.4.0/uqtheme.h]=89376dd9d999e5c173767805a9f4dbe307f66d4cda804aa54c751c412acc7966
)
if [ $# -lt 2 ] || ! [[ $1 =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "usage: check-uq-theme.sh <pinned-version X.Y.Z> <vendored file>..." >&2
    exit 2
fi
pinned=$1; shift
status=0
for file in "$@"; do
    name=$(basename "$file")
    if [ ! -r "$file" ]; then
        echo "check-uq-theme: cannot read $file" >&2; status=1; continue
    fi
    found=$(head -n 3 "$file" | grep -m1 -oE 'uq-theme [0-9]+\.[0-9]+\.[0-9]+' | cut -d' ' -f2)
    if [ "$found" != "$pinned" ]; then
        echo "check-uq-theme: $file is uq-theme ${found:-?}, pinned $pinned" >&2; status=1; continue
    fi
    want=${SUMS[$pinned/$name]:-}
    have=$(sha256sum "$file" | cut -d' ' -f1)
    if [ -z "$want" ]; then
        echo "check-uq-theme: this script does not know uq-theme $pinned $name; copy the newer script" >&2; status=1
    elif [ "$want" != "$have" ]; then
        echo "check-uq-theme: $file was edited (it is not uq-theme $pinned's $name); copy it again from uQ" >&2; status=1
    else
        echo "check-uq-theme: $file is uq-theme $found"
    fi
done
exit $status
