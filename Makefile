PREFIX     ?= /usr
BINDIR      = $(DESTDIR)$(PREFIX)/bin
MANDIR      = $(DESTDIR)$(PREFIX)/share/man/man1
LICDIR      = $(DESTDIR)$(PREFIX)/share/licenses/timefmt
CARGOFLAGS ?=

BINARY      = target/release/timefmt

.PHONY: all build check install uninstall clean

all: build

build:
	cargo build --release $(CARGOFLAGS)

check:
	cargo test $(CARGOFLAGS)

install:
	install -Dm755 $(BINARY)         $(BINDIR)/timefmt
	install -Dm644 man/timefmt.1     $(MANDIR)/timefmt.1
	install -Dm644 LICENSE           $(LICDIR)/LICENSE

uninstall:
	rm -f  $(BINDIR)/timefmt
	rm -f  $(MANDIR)/timefmt.1
	rm -rf $(LICDIR)

clean:
	cargo clean
