# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Dennis Walter Godowsky
#   make                  build
#   make test             unit tests
#   make selftest         does it work on this PC?
#   sudo make install     install (the RPM uses this too)
#   sudo make uninstall

PREFIX  ?= /usr
ID      := io.github.the_cate_tech.PhosphorShot
OUT     := target/release
SIZES   := 16 24 32 48 64 128 256 512
TOOLS   := choose cover blur box arrow text crop
CARGO_FLAGS ?= --locked

.PHONY: all test selftest licenses install uninstall tarballs clean

all:
	cargo build --release $(CARGO_FLAGS)

test:
	cargo test $(CARGO_FLAGS)

selftest: all
	$(OUT)/phosphor-shot --selftest

licenses:
	bash build-aux/gen-third-party.sh

install:
	install -Dm755 $(OUT)/phosphor-shot $(DESTDIR)$(PREFIX)/bin/phosphor-shot
	install -Dm644 data/$(ID).desktop $(DESTDIR)$(PREFIX)/share/applications/$(ID).desktop
	install -Dm644 data/$(ID).metainfo.xml $(DESTDIR)$(PREFIX)/share/metainfo/$(ID).metainfo.xml
	install -Dm644 docs/phosphor-shot.1 $(DESTDIR)$(PREFIX)/share/man/man1/phosphor-shot.1
	install -Dm644 data/icons/hicolor/scalable/apps/$(ID).svg $(DESTDIR)$(PREFIX)/share/icons/hicolor/scalable/apps/$(ID).svg
	install -Dm644 docs/guide.md $(DESTDIR)/usr/share/phosphor/guides/phosphor-shot.md
	for t in $(TOOLS); do \
		install -Dm644 data/icons/hicolor/symbolic/apps/$(ID)-$$t-symbolic.svg \
			$(DESTDIR)$(PREFIX)/share/icons/hicolor/symbolic/apps/$(ID)-$$t-symbolic.svg; \
	done
	for z in $(SIZES); do \
		install -Dm644 data/icons/hicolor/$${z}x$${z}/apps/$(ID).png \
			$(DESTDIR)$(PREFIX)/share/icons/hicolor/$${z}x$${z}/apps/$(ID).png; \
	done

uninstall:
	rm -f $(DESTDIR)$(PREFIX)/bin/phosphor-shot $(DESTDIR)$(PREFIX)/share/applications/$(ID).desktop \
	      $(DESTDIR)$(PREFIX)/share/metainfo/$(ID).metainfo.xml $(DESTDIR)$(PREFIX)/share/man/man1/phosphor-shot.1 \
	      $(DESTDIR)/usr/share/phosphor/guides/phosphor-shot.md $(DESTDIR)$(PREFIX)/share/icons/hicolor/scalable/apps/$(ID).svg
	for t in $(TOOLS); do rm -f $(DESTDIR)$(PREFIX)/share/icons/hicolor/symbolic/apps/$(ID)-$$t-symbolic.svg; done
	for z in $(SIZES); do rm -f $(DESTDIR)$(PREFIX)/share/icons/hicolor/$${z}x$${z}/apps/$(ID).png; done

tarballs:
	bash build-aux/make-tarballs.sh

clean:
	cargo clean
