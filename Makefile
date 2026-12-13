# Same checks CI runs. No local Rust? `make DOCKER=1 check` runs them in the toolchain image.
CARGO ?= cargo
ifdef DOCKER
CARGO = docker run --rm --network host -v $(CURDIR):/src -w /src \
	-e APP_TEST_DATABASE_URL -v cargo-registry:/usr/local/cargo/registry \
	rust:1.100.1-slim-bookworm sh -c 'rustup component add rustfmt clippy >/dev/null 2>&1; cargo "$$@"' cargo
endif

.PHONY: fmt lint test check deny run migrate image up down

fmt:
	$(CARGO) fmt --all

lint:
	$(CARGO) fmt --all --check
	$(CARGO) clippy --locked --all-targets -- -D warnings

# Integration tests need Postgres (tests/common/mod.rs). With APP_TEST_DATABASE_URL set
# (CI) it is used as given; otherwise docker compose starts db on localhost.
test:
ifndef APP_TEST_DATABASE_URL
	docker compose up -d --wait db
	APP_TEST_DATABASE_URL=postgres://postgres@127.0.0.1:$${APP_DB_PORT:-5432}/postgres $(CARGO) test --locked
else
	$(CARGO) test --locked
endif

check: lint test

# Needs cargo-deny (`cargo install cargo-deny`); CI runs it on every PR.
deny:
	cargo deny check advisories bans

run:
	$(CARGO) run

migrate:
	APP_MODE=migrate $(CARGO) run

image:
	docker build --build-arg APP_VERSION=$$(git rev-parse HEAD) -t rust-clean-standard:local .

up:
	docker compose up --build

down:
	docker compose down
