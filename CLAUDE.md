# scratch-cards-program — folder map

On-chain program for Scratch Cards (crate `scratch-cards`, id `GURqYrHY…`, same id on mainnet and
devnet): a Pinocchio program written with Solarium's `#[program]`, on top of `casino-core`.

## Where things live
- `src/lib.rs` — the whole wire interface; the `include(...)` lists for casino-core's admin and play instructions. Scratch numbers its admin instructions differently from the other games.
- `src/instructions/` — `request_purchase`, `resolve_purchase`, `request_reveal`, `callback_reveal`, `request_collect`, `resolve_collect`, `read_jackpot`, `set_card`, `close_card`, `close_stray_card`, `fabricate_card`, `initialize`.
- `src/state/` — `config.rs` (shelf of cards), `card.rs` (per player), `analytics.rs`.
- `src/migrations/` — `markers.rs`, `referrals.rs`, `unversioned.rs` (the only place a card is told apart by size: cards that still say version 1). `src/utils/engine.rs` — bridge to the engine.
- `engine/` — `scratch-engine`, its own crate: deals a card; shared with the client.
- `cli/` — `scratch-ops`, its own workspace, on `casino-ops`. `play.rs` (smoke play), `sheet.rs`, `float.rs`, `prices.rs`, `probe.rs`.
- `tools/sheet/` — the card-balancing web tool (Vite + TypeScript). `tools/sheet/cards.json` is the sheet the cli publishes.
- `tests/` — `layout.rs`, `vectors.rs`, `referral.rs`, `program.rs`, `v2.rs`, `collect_v3.rs` (the last three run the built `.so` in Mollusk, ignored by default).
- `scripts/devnet.json`, `scripts/prices.json` — cli data.
- `RUNBOOK.md` — operating the live game (balancing, publishing, float). `AUDIT.md` — the money audit.

## Entry points
- Program: the `#[program]` block in `src/lib.rs`.
- Build: `cargo build-sbf` → `target/deploy/scratch_cards.so`.
- Devnet debug build: `cargo build-sbf -- --features devnet-debug` enables `FabricateCard` (33). Without the feature it is refused. Never deploy that build to mainnet.
- Cli: `cd cli && cargo run -- <command>` (`setup`, `publish`, `verify`, `play [cards]`, `top-up`, `status`, `help`). Devnet unless `--mainnet`; TEE unless `--public`.
- Tests: `cargo +1.89.0-sbpf-solana-v1.52 test`; `cargo test --test program -- --ignored`.

## Invariants
- A card's version decides its layout. A layout change raises `card::VERSION`; never add a size check.
- Instruction numbers never move.
- 200k compute units is the hard limit. Never raise it.
- After `cargo build-sbf`, grep the output for `Stack offset`: it still exits 0, and the instruction then aborts on chain with `ProgramFailedToComplete`.
- Check the `.so` size against the mainnet program account before an upgrade (README, "Build & test").
- Direct lamport writes come after the last CPI. Never take a CPI program id from a caller account unpinned.
- `casino-core` carries no rev; `Cargo.lock` pins it. Solarium is pinned by rev.
- `cli play` signs as the persistent test player, never as the admin.
- Keys live in `~/keys` (`$KEYS_DIR`), never in the repo.
- `main` is the development line; released builds are tags (`mainnet-<date>`).

## Never read
- `Cargo.lock`, `cli/Cargo.lock`, `engine/Cargo.lock`, `tools/sheet/package-lock.json`
- `target/`, `node_modules/` (untracked)
- `tests/fixtures/mainnet_shelf_v2.bin` (binary fixture)
- `tools/sheet/cards.json`, `tools/sheet/design.json`, `scripts/prices.json` (data; read only when the task is the sheet)
