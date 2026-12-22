# COPR passes outdir to the srpm target in the root of the checkout.
spec := packaging/fedora/listello.spec
version := $(shell sed -n 's/^Version:[[:space:]]*//p' $(spec))

.PHONY: srpm
srpm:
	test -n "$(outdir)" && test -n "$(version)"
	mkdir -p "$(outdir)"
	git archive --format=tar -o "$(outdir)/listello-$(version).tar" HEAD
	rpmbuild -bs --define "_sourcedir $(abspath $(outdir))" \
		--define "_srcrpmdir $(abspath $(outdir))" "$(spec)"
