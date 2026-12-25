# Changelog

All notable changes to this project will be documented in this file.

## [3.1.0] - 2026-12-21

### Added
- `max_message_size` field on `NetworkMessagesRequest`, enforced by `filter_network_messages` — drops any polled message whose serialized JSON exceeds the configured byte size, responding with an error `TicketResponse` (swapped `src`/`dest`) when the dropped message was a `TicketRequest`.
- `nonce` module — in-memory, thread-safe `check_nonce` replay cache that rejects reused AES nonces within a rolling 300-second window, sweeping expired entries lazily on each check.
- `control_handler`/`mpi_handler` now reject replayed nonces via `check_nonce`, responding with HTTP 409, before parsing the decrypted request body.
- Unit tests covering `max_message_size` filtering (`messaging.rs`, `models::network`) and `nonce`'s accept/reject/expiration/concurrency behavior, ported from stembot-python's v3.1.0 test additions.

### Changed
- Upgraded non-breaking dependencies to their latest compatible releases: `actix-web` (4.18.1 → 4.24.2), `chrono` (0.4.45 → 0.4.46), `clap` (4.6.7 → 4.6.10), `env_logger` (0.11.11 → 0.11.13), `serde` (1.0.229 → 1.0.230), `tokio` (1.54.1 → 1.55.0), `rand` (0.10.3 → 0.10.5), `sha2` (0.11.1 → 0.11.3), `tracing-actix-web` (0.7.25 → 0.7.26), `serde_json` (1.0.154 → 1.0.157), `anyhow` (1.0.104 → 1.0.105), `regex` (1.13.1 → 1.13.2), `uuid` (1.29.0 → 1.29.3), and `flate2` (1.1.10 → 1.1.11). `Cargo.toml` version requirements are now pinned to these resolved versions rather than relying on `Cargo.lock` alone.
- Upgraded breaking (pre-1.0, semver-incompatible) dependency `rusqlite` 0.41 → 0.44; verified unchanged behavior against existing `dao`/`collections` tests, as the crate's usage is limited to `Connection`, `OpenFlags`, `params`, and `Error::QueryReturnedNoRows`, none of which changed across this range.
- `bench_run` now polls each `Benchmark` ticket via the shared `poll_ticket` helper (instead of a lightweight `CheckTicket`-only poll) so a ticket only counts toward success/bandwidth when it was serviced (`service_time` set) with neither a ticket-level error nor a form-level `Benchmark.error`, matching stembot-python's `_bench` completion check.
- Lowered the default `max_weight`, `ticket_timeout_secs`, and `message_timeout_secs` config values from 600 to 60 seconds.
- `KeyManager::delete_expired_keys` now also destroys any key record whose `KeyType` is `Unknown`, regardless of its `expire_time`, hardening cleanup of malformed/unrecognized key records.

## [3.0.2] - 2026-11-03

### Changed
- Resolved all `cargo clippy` lints across the crate: collapsed nested `if let` chains using edition 2024 let-chains, removed needless borrows and an unnecessary `bool::then` closure, replaced `format!` nested in `println!` with pre-formatted locals, dropped a no-op `1 * KB` identity operation, and replaced three single-literal `concat!` macro uses with plain string literals.
- Upgraded non-breaking dependencies to their latest compatible releases: `clap`, `env_logger`, `log`, `reqwest`, `serde`, `tokio`, `tracing-actix-web`, `serde_json`, `anyhow`, `regex`, `uuid`, `flate2`, `md5`, and `hex`.
- Upgraded breaking (pre-1.0, semver-incompatible) dependencies: `rand` 0.8 → 0.10, `sha2` 0.10 → 0.11, `pbkdf2` 0.12 → 0.13, `rusqlite` 0.39 → 0.41, `base64` 0.22 → 0.23, `aes` 0.8 → 0.9, and `eax` 0.5 → 0.6. Migrated key/nonce generation off the removed `rand::rngs::OsRng` and `eax`/`aes` `generic-array` APIs onto `rand::rng()` and `eax::aead::array::Array`; verified unchanged wire-level crypto behavior (AES-256-EAX ciphertext/tag layout, PBKDF2-HMAC-SHA256 key derivation) against existing cross-implementation test fixtures.

## [3.0.1] - 2026-10-23

### Fixed
- `KeyType` (and therefore `KeyMetadata`/`Key`) serialized as `USER`/`AUTO`/`DIST`/`UNKNOWN`, which did not match stembot-python's lowercase `StrEnum` wire format (`user`/`auto`/`dist`/`unknown`); broad cross-implementation integration testing caught the resulting interop failures in `get_key_metadata` and stored key records. `KeyType`'s `Display` impl (used only for the key-wrapping hash) is unchanged and still renders uppercase.
- `CreateUserKey.passphrase` now serializes/deserializes as `Option<String>` (`null` when absent) instead of defaulting to an empty string, matching stembot-python's `str | None` field.

### Added
- Unit tests in `models::control` and `models::crypto` covering `CreateUserKey` and `GetKeyMetadata` serialization/deserialization, ported from stembot-python's updated protocol contract tests.
- `agt-control test --verbose/-v` and `--print-on-failure/-f` flags to pretty-print tickets, ported from stembot-python's `agt-control test` command.

### Changed
- `scripts/agt-control.sh` now takes a Docker Compose service name as its first argument (e.g. `./scripts/agt-control.sh r1 stat r5`) instead of always targeting `r1`, and uses the `docker compose` (v2) plugin instead of the legacy `docker-compose` binary.

## [3.0.0] - 2026-10-20

### Changed
- **Breaking: removed the shared encryption secret.** `secret_digest`, `AGT_SECRET`, and `agt-configure --secret` are removed. Requests now identify their key with a `Key-UUID` header.
- HTTP clients resolve keys for the destination peer, preferring distributed keys over user keys and auto keys. Rejected distributed keys are removed after HTTP 401 responses.
- Benchmark output now reports paired outbound/inbound values on one row for each payload size and concurrency.

### Added
- Per-agent key management with 200,000-round PBKDF2-HMAC-SHA256 user keys, encrypted key records, 90-day auto keys, and key metadata.
- `ExchangeKeys` network messages and a scheduled task that exchanges and rotates keys with directly connected peers.
- `agt-configure --user-key-objuuid/--user-key-passphrase/--user-key-agtuuid` and matching environment variables.
- `agt-control set-user-key` and `agt-control test` subcommands.
- `scripts/agt-control.sh` for running `agt-control` in the `r1` Docker Compose container.

### Migration
- Provision a matching user-key UUID and passphrase out-of-band on directly connected agents before discovery. The Docker Compose mesh demonstrates environment and CLI provisioning.
- Protect `stembot-master.key` and the `keys.sqlite` database; both are required to retain encrypted key records.
- Rust key storage is implementation-local; Python/Rust compatibility is provided over the wire, not by sharing local key databases.

## [2.1.1] - 2026-08-01

### Changed
- Bumped project version from `2.1.0` to `2.1.1`.
- Separated filtering functionality from `pull_network_messages`.
- Added `pull_filtered_network_messages` and `filter_network_messages` to `messaging`.

## [2.1.0] - 2026-07-26

### Added
- `network_whitelist` and `control_whitelist` fields on `NetworkMessagesRequest`.
  - `network_whitelist`: optional list of network message type strings (e.g. `["ping", "ticket_request"]`); messages whose type is not in the list are dropped. Dropped `ticket_request` messages are automatically serviced with a `ticket_response` error reply (src/dest swapped, `error` set to `"… is not allowed by whitelist."`).
  - `control_whitelist`: optional list of control form type strings (e.g. `["sync_process"]`); `ticket_request` messages whose form type is not in the list are dropped and an error `ticket_response` is generated. All other message types pass through unchanged.
  - Both fields are backward-compatible: peers that omit them are handled identically to previous behaviour.
- Unit tests in `messaging` and `models::network` covering whitelist serialization, deserialization (including missing-field backward compat), and end-to-end filtering behaviour.

## [2.0.0] - 2026-05-18

### Added
- `Benchmark` control form for measuring outbound and inbound payload throughput.
  - Wire shape: `{"type":"benchmark","outbound_size":…,"inbound_size":…,"payload":…,"error":…,"objuuid":…,"coluuid":…}`
  - The responding agent fills `payload` with `inbound_size` bytes; the requesting client fills it with `outbound_size` bytes before sending. `payload` is stripped before the ticket is persisted.
- `limit` field on `NetworkMessagesRequest` to cap per-agent message pulls.
  - Wire shape: optional integer field `"limit"` in the `messages_request` network message; omitted or `null` means no cap.
  - Backward-compatible: peers that omit the field are handled identically to the previous behaviour.
- `find_limited` and `pop_limited` methods on `Collection` for bounded queries.
- `RESERVED_ATTRIBUTES` constant (`"limit"`) in the DAO layer; reserved names are rejected by `create_attribute` and `delete_attribute` and are silently skipped in query slices.
- `--help` / `-h` / `-?` flags on `agt-control` and `agt-configure` CLIs.

### Changed
- HTTP request and response bodies for both the `/control` and `/mpi` endpoints are now `Content-Type: application/binary` containing raw AES-256-EAX ciphertext. The AES nonce and MAC authentication tag are transmitted as hex-encoded strings in the `Nonce` and `Tag` HTTP headers respectively.
- `pull_network_messages` respects `request.limit`, applying the cap per destination agent UUID.
- Benchmark sub-command reports directional (OUT / IN) rows only; combined benchmark removed.

## [1.0.1] - 2026-05-09

### Changed
- Updated to rust 1.95
- Updated and refactored dependency versions for compatibility.
- Reduced default dependency feature sets to narrow transitive dependencies.
- Automatic collection vacuum.
- Corrected topology in docker compose file.
- "debian" feature to place sqlite files in /var/agt for installed agents.