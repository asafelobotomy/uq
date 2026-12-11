# Prebuilt -bin packages

Every compiled uQ app has two AUR packages: the source package (`noti-fi`), which makepkg
compiles on the user's machine, and `<name>-bin` (`noti-fi-bin`), which downloads the release's
own build of that same source package. Bindle installs the -bin ones, so setting a system up and
updating it with bindleUP compile nothing: on 2026-12-02 compiling took about 45 of bindleUP's
50 minutes.

## What a -bin is

`packaging/aur-bin/mkbin.sh` writes it from the built packages' `.PKGINFO`, so nothing about it
is kept by hand:

- the same files: `package()` unpacks the release's `.pkg.tar.zst` (`.github/workflows/aur-bin.yml`
  builds the -bin from the release and fails unless its file list, modes and owners match);
- the same `depends`, `optdepends`, `backup` and install script, and the same `conflicts`,
  including the uq-compat line from `compat/family.toml`;
- `provides=("<name>=$pkgver")` and `conflicts=('<name>')`, so anything that depends on
  `<name>` (or conflicts with an old one) treats the -bin as it, and pacman swaps the two;
- `noextract` and `package()` name the file as `${source[N]%%::*}`, and a split package's pin on
  its sibling as `$pkgver`, so a PKGBUILD bumped by hand (only `pkgver`, `source` and
  `sha256sums` changed) still unpacks the file it downloaded. On 2026-12-11 eight -bin packages
  bumped that way kept unpacking the previous version's file and failed to build;
- the same version and pkgrel as the source package, `arch=('x86_64')`.

A split source PKGBUILD (scdr and scx-devbox, xzram and xzram-gui) gives one split -bin
PKGBUILD: pkgbase `scdr-bin`, packages `scdr-bin` and `scx-devbox-bin`.

## How a release makes one

An app's release workflow, after its `aur` job (the source package's PKGBUILD with the real
checksum), calls the app's `.github/workflows/aur-bin.yml`, which calls uQ's shared one:

1. makepkg builds the source PKGBUILD in `archlinux:base-devel` (no check(), no -debug);
2. the `.pkg.tar.zst` files are attached to the GitHub release;
3. mkbin.sh writes `<pkgbase>-bin/PKGBUILD` with those files' checksums, and `.SRCINFO`;
4. the -bin is built from the release's download URL and compared file by file (only the
   licence folder differs: `/usr/share/licenses/<package>-bin`, the package's own name);
5. the `aur-bin` artifact holds `<pkgbase>-bin/`, pushed to the AUR with the source package's
   files (the same push batch from the owner's machine).

The app's workflow also has `workflow_dispatch` (Actions > AUR -bin > Run workflow, a released
tag): with no artifact it builds the AUR's current PKGBUILD for that tag, which is how releases
made before the -bin packages existed got theirs. uQ's own release calls the shared workflow
directly (`bin` job in `release.yml`).

## Things to know

- Only stable `vX.Y.Z` tags get a -bin (release candidates are not on the AUR).
- A packaging-only fix (pkgrel 2) needs a rebuild: run the app's AUR -bin workflow on the tag
  after the new source PKGBUILD is on the AUR.
- Code that asks pacman whether an app is installed by name (`pacman -Q uq`) misses the -bin.
  Ask for what provides it (`pacman -T uq`, or Bindle's installed list, which counts a `-bin`
  that provides its stem as that stem).
