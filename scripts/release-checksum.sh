#!/usr/bin/env bash
# The AUR builds uq from the release asset uq-X.Y.Z.tar.gz, so packaging/uq's sha256sums can only
# be filled in after the release is published (docs/releasing.md, "Updating the AUR").
#
#   release-checksum.sh set X.Y.Z SHA256   set packaging/uq's PKGBUILD and .SRCINFO checksum
#   release-checksum.sh pr X.Y.Z           (release.yml) download the published asset, check it
#                                          against its .sha256, and open the PR
#                                          "packaging: uq X.Y.Z checksum" against main
#
# `set` prints "changed" or "unchanged", and refuses when main's pkgver is another version (a
# later release already moved it on). `pr` needs gh with GH_TOKEN and GITHUB_REPOSITORY, and runs
# in a checkout of main.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
pkgbuild=$root/packaging/uq/PKGBUILD
srcinfo=$root/packaging/uq/.SRCINFO

die() { echo "release-checksum: $*" >&2; exit 1; }

set_sum() { # version sum
    local version=$1 sum=$2 pkgver
    [[ "$sum" =~ ^[0-9a-f]{64}$ ]] || die "not a sha256: $sum"
    pkgver=$(sed -n 's/^pkgver=//p' "$pkgbuild")
    [ "$pkgver" = "${version/-rc./rc}" ] \
        || die "packaging/uq is at $pkgver, not $version: nothing to set"
    [ "$(grep -c '^sha256sums=' "$pkgbuild")" = 1 ] || die "PKGBUILD needs one sha256sums= line"
    [ "$(grep -c $'^\tsha256sums = ' "$srcinfo")" = 1 ] || die ".SRCINFO needs one sha256sums line"
    if grep -qx "sha256sums=('$sum')" "$pkgbuild" && grep -qx $'\t'"sha256sums = $sum" "$srcinfo"; then
        echo unchanged
        return
    fi
    sed -i "s|^sha256sums=.*|sha256sums=('$sum')|" "$pkgbuild"
    sed -i "s|^\tsha256sums = .*|\tsha256sums = $sum|" "$srcinfo"
    echo changed
}

open_pr() { # version
    local version=$1 tag="v$1" branch="packaging/uq-$1-checksum" tmp sum want state
    : "${GITHUB_REPOSITORY:?}" "${GH_TOKEN:?}"
    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' RETURN
    gh release download "$tag" --repo "$GITHUB_REPOSITORY" --dir "$tmp" \
        --pattern "uq-$version.tar.gz" --pattern "uq-$version.tar.gz.sha256"
    (cd "$tmp" && sha256sum -c "uq-$version.tar.gz.sha256" >/dev/null) \
        || die "the published uq-$version.tar.gz doesn't match its .sha256"
    sum=$(sha256sum "$tmp/uq-$version.tar.gz" | cut -d' ' -f1)
    want=$(cut -d' ' -f1 "$tmp/uq-$version.tar.gz.sha256")
    [ "$sum" = "$want" ] || die "checksum mismatch: $sum vs $want"

    if ! state=$(set_sum "$version" "$sum" 2>&1); then
        echo "::notice::$state"
        return 0
    fi
    if [ "$state" = unchanged ]; then
        echo "packaging/uq already has the $version checksum."
        return 0
    fi
    if [ -n "$(gh pr list --repo "$GITHUB_REPOSITORY" --head "$branch" --state open --json number --jq '.[].number')" ]; then
        echo "A PR from $branch is already open."
        return 0
    fi

    cd "$root"
    git switch -c "$branch"
    git -c user.name='github-actions[bot]' \
        -c user.email='41898282+github-actions[bot]@users.noreply.github.com' \
        commit -q -m "packaging: uq $version checksum" -- packaging/uq/PKGBUILD packaging/uq/.SRCINFO
    git push --force "https://x-access-token:$GH_TOKEN@github.com/$GITHUB_REPOSITORY.git" \
        "HEAD:refs/heads/$branch"
    local body="Sets the uq PKGBUILD's sha256 to the $tag release asset's (\`uq-$version.tar.gz\`, checked against its \`.sha256\`), so packaging/ mirrors the AUR. Opened by release.yml."
    if ! gh pr create --repo "$GITHUB_REPOSITORY" --base main --head "$branch" \
        --title "packaging: uq $version checksum" --body "$body"; then
        echo "::warning::Couldn't open the PR (is \"Allow GitHub Actions to create and approve pull requests\" on?). The branch $branch is pushed: open it from https://github.com/$GITHUB_REPOSITORY/compare/main...$branch"
        return 0
    fi
    # A push made with GITHUB_TOKEN starts no workflows; start CI on the branch by hand.
    gh workflow run ci.yml --repo "$GITHUB_REPOSITORY" --ref "$branch"
}

case "${1:-}" in
    set) [ $# = 3 ] || die "usage: $0 set X.Y.Z SHA256"; set_sum "$2" "$3" ;;
    pr) [ $# = 2 ] || die "usage: $0 pr X.Y.Z"; open_pr "$2" ;;
    *) die "usage: $0 set X.Y.Z SHA256 | pr X.Y.Z" ;;
esac
