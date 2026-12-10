# uq-aur

`aur-files.sh`: the release workflow's `aur` job script, which 13 apps carried as copies that
differed only in two default values. It writes `aur/<pkgname>/` for a release tag: the PKGBUILD
with pkgver, pkgrel=1 and the checksum of GitHub's archive of the tag filled in, its `.SRCINFO`,
and any other file of the package folder. The files are then pushed to the AUR from the owner's
machine.

```sh
scripts/aur-files.sh v1.2.3 [DIR]
```

Without DIR it takes the first of `packaging/aur/<repo name in lower case>`, `dist/aur/<name>`
and `packaging/aur` that holds a PKGBUILD. The repo is `$GITHUB_REPOSITORY`, else the origin
remote. A pre-release tag (`v1.2.3-rc1`) writes nothing.

Pin the copy in `uq/native.toml`:

```toml
[uq-aur]
version = "1.0.0"
files = ["scripts/aur-files.sh"]
```

## Tests

```sh
sh native/uq-aur/test/aur-files.test.sh
```
