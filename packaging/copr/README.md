# Fedora COPR

Sign in to COPR with a Fedora account and create a project for listello.
Select the Fedora x86_64 chroots to support. Keep aarch64 builds in a
separate preview project until tested. Enable network access for builds
so `make fetch` can download the crates in `Cargo.lock`.

Add a package using the SCM source type, Git and
`https://github.com/atsetilam/listello.git`. Use the repository root,
the **make srpm** method and `packaging/fedora/listello.spec` as the spec.
Leave automatic builds off. For each release select its Git tag and
request a build. COPR builds populate the project's repository.

To check the source package locally, run this from a clean checkout
with Git, Make and rpm-build installed.

```sh
make -f .copr/Makefile srpm outdir="$PWD/target/srpm"
```
