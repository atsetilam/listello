# Building the apt repository

On the signing machine install `apt-utils`, `dpkg`, `gzip` and `gnupg`.
Create a dedicated signing key with `gpg --full-generate-key`, back it up
securely and set `GPG_KEY_ID` to its full fingerprint. Export the public
key with `gpg --export "$GPG_KEY_ID" > listello.gpg`. Arrange static HTTPS
hosting for the tree and public key, and publish the fingerprint separately.
Clients should use a dedicated keyring with `Signed-By`.

Each distribution release is one suite, named after its codename (`trixie`
for Debian 13, `resolute` for Ubuntu 26.04), with component `main`. For each
update, collect the packages built for each release in a directory of its
own. Keep untested ARM previews out of the regular repository.

```sh
export GPG_KEY_ID=YOUR_SIGNING_KEY_FINGERPRINT
packaging/apt/make-repo.sh ./new-repo trixie=./debs-trixie resolute=./debs-resolute
```

The output directory must be new. Only after a successful run, deploy
its `pool/` and `dists/` together. The script uploads nothing.
