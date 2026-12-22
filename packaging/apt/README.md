# Building the apt repository

On the signing machine install `apt-utils`, `dpkg`, `gzip` and `gnupg`.
Create a dedicated signing key with `gpg --full-generate-key`, back it up
securely and set `GPG_KEY_ID` to its full fingerprint. Export the public
key with `gpg --export "$GPG_KEY_ID" > listello.gpg`. Arrange static HTTPS
hosting for the tree and public key, and publish the fingerprint separately.
Clients should use a dedicated keyring with `Signed-By`, suite `stable` and
component `main`.

For each update, collect the `amd64` and/or `arm64` packages for **one**
distribution release in a directory. Keep Debian and Ubuntu at separate
URLs because their package filenames can be identical. Keep untested ARM
previews separate from the regular repository.

```sh
export GPG_KEY_ID=YOUR_SIGNING_KEY_FINGERPRINT
packaging/apt/make-repo.sh ./debs ./new-repo
```

The output directory must be new. Only after a successful run, deploy
its `pool/` and `dists/` together. The script uploads nothing.
