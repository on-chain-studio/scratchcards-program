# Runbook

How the live game is operated: changing the card sheet, publishing it, keeping the
house solvent, and shipping the app. `README.md` explains what the program *is*; this
explains what you *do*.

Everything here is `scratch-ops`, the operator CLI in `cli/` — `cargo run -- <command>` from
there, or the built `cli/target/debug/scratch-ops`. Every command takes `--mainnet`; without it
you are on devnet, and mainnet runs print a `■ MAINNET — real funds` banner. Whoever signs and
pays is `--keypair`, else `$CASINO_ADMIN_KEYPAIR`, else the cluster's own in the keys folder (`$KEYS_DIR`, else `~/keys`): devnet's `devk…`, mainnet's `casino_admin`. The rollup is
the TEE unless `--public` names the public ER.

Scratch cards' admins are those two ops keys alone: `setup`, `publish`, `close-card`,
`close-stray-cards --go` and the ledger and treasury commands sign with the cluster's own, and
`scratch-ops` refuses its own admin commands from any other key before the program does. The dev key is handled like a hot wallet: it may read the analytics on the TEE — it is one
of the analytics permission's readers — but never move or reprice anything. `play`, `card`,
`cards`, `verify` and `status` take any key.

---

## Changing the cards

The sheet lives in `tools/sheet/cards.json`; the knobs that generate it live in
`tools/sheet/design.json`. Both are written by the balancing tool — hand-editing them
is not the workflow.

```
cd tools/sheet && npx vite          # http://localhost:5180
```

1. **Update prices** (button, or `scratch-ops fetch-prices`) — re-reads token
   prices. Prizes do not move yet.
2. **Rebalance all** — re-solves every card at the new prices and re-prints the sheet.
3. **Save** — writes `cards.json` and `design.json`.

Rebalance is the whole solve, and it owns more than it used to: `bend` is re-derived
from each card's win-rate aim, and the top prize's odds are derived from its printed
size. Neither is a stored preference any more, so a rebalance cannot drift off the
invariants below. What you actually steer is one number per card — `max`, the top
prize as a multiple of the ticket.

**If the tool has been open across a code change, hard-reload it and discard the
draft.** A stale tab runs old solver code against a `localStorage` draft, which has
silently produced wrong sheets more than once.

### The invariants the solver enforces

| | |
|---|---|
| RTP | exactly 80% on every card |
| Win rate | ~1 in 2.5 (`winOneIn`, per card) |
| Top prize odds | never rarer than 1:300k (`TOP_ONE_IN_CAP`, held at 280k for margin) |
| Top prize cost | 0.1% of every ticket (`TOP_EV_SHARE`) — so prize scales with spend |
| Ladder | monotone: a bigger prize is never more likely than a smaller one |

Consequences worth knowing before you tune:

- **A card's top prize is capped by its multiplier chain.** A card whose value spread
  lives in shallow multipliers cannot carry a big headline — the solver shrinks the
  prize rather than break the odds. The Vault tops out near $238 for this reason. Fixing
  that means deepening its printed line multipliers, not turning a knob.
- **Top prizes are deliberately sub-linear in ticket price.** Pricier cards buy better
  *odds* on the top rather than a proportionally bigger one. This is a decision, not
  drift — see the memory note before "correcting" it.

---

## Publishing the sheet

Devnet first, always. Both clusters run the same sheet.

```
scratch-ops publish --cards-only              # publish to devnet
scratch-ops verify                            # must say: chain matches the sheet exactly
scratch-ops play 3                            # buy/reveal/collect 3 real cards on the TEE

scratch-ops publish --cards-only --mainnet    # publish to mainnet
scratch-ops verify --mainnet
```

`verify` decodes every field of every on-chain card and compares it to the sheet — it is
the only thing that proves a publish landed, so never skip it. `publish` skips a card
already on chain byte for byte (`--force` rewrites it anyway).

`play` plays as the test player (`casino_test_player.json` in the keys folder, sent what a run is
short of by the admin on devnet; or `--wallet <keypair>`) against a ledger that persists
between runs, with a session key the vault authorizes for the run — the app's own path;
`--close` undelegates, withdraws and closes the ledger to reclaim the funds. A card an
earlier run left mid-flow is finished first (`scratch-ops finish` does only that).

### Retiring or adding a card

A card names its kind on chain (`kind`, its position in `KINDS` + 1), and the app names a
card by that, never by its slot — so the shelf can add or reorder cards without an app
release. The shelf never shrinks except when it is re-stamped, so a card is retired by
overwriting its slot: delete it from `cards.json` and `design.json`, and the cards after it
move up a slot on the next `publish`; a slot past the end of the sheet keeps its old card on
sale until it is overwritten or the shelf is re-stamped (`publish` says so). Its `CardDef` in
`Cards.ALL` (`Symbols.kt`) can stay until the next app release; a kind the app has no text
for is skipped by the shop.

Devnet publishes `DEVNET_CARDS` only (straight and five): devnet pays SOL alone, every tier
offers one coin, and four plates cannot fill a losing triple or vault.

### Upgrading past a layout change

The program reads a shelf at whichever layout it is stamped with, and a ticket at the layout
it was sold in — so the program goes first, the app whenever it is ready, the shelf last:

```
solana program write-buffer … && solana program upgrade …   # the shelf stays as it was; nothing breaks
scratch-ops setup --restamp                                  # Initialize: re-stamps the shelf, which empties it
scratch-ops publish --cards-only                             # the sheet at the new layout
scratch-ops verify
```

The emptying is the program's own rule, not the CLI's: `Initialize` on a shelf stamped with
another layout sets its count to 0 in the same instruction, so no slot is ever sold or valued
at the wrong stride, whatever is sent around it. `publish` and `verify` refuse a shelf at
another layout and say to re-stamp first. Tickets bought before the restamp still collect
under the terms they carry, and a returning player's first purchase resizes their card to the
new layout in place (exercised on the devnet TEE, see AUDIT.md). Re-stamp mainnet only once
the app that reads the new layout has shipped.

### Driving a path no purchase reaches

`cargo build-sbf -- --features devnet-debug` adds `FabricateCard` (33): admin-only, devnet
only, it writes a player's card account from given bytes; `scratch-ops fabricate-v2-card`
writes a collected v2 ticket. Every build without the feature refuses 33, so never deploy a
debug build to mainnet, and redeploy devnet without it afterwards. A card is private to its
player on the TEE, so the admin's read of it says "none" even while it is there — `close-card`
sends without reading first for that reason.

---

## Keeping the house solvent

The house must be able to pay the worst single collect of every token on the sheet.
Policy is a float of ×1.5 of that worst case, the default of both commands below.

```
scratch-ops ledger house --mainnet                        # what the house holds
scratch-ops top-up --mainnet --fill --check    # what it needs

scratch-ops acquire-float --mainnet            # plan the SOL → token swaps
scratch-ops acquire-float --mainnet --swap     # execute them
scratch-ops top-up --mainnet --fill            # move them into the house
```

One flag is load-bearing:

- **`--fill`** on `top-up`. Its default refills only below *half* target — right for
  routine drift, wrong straight after `acquire-float`, which buys the exact shortfall
  to full target. Without `--fill` the tokens you just bought stay stranded in the
  admin wallet and the run reports "nothing to do".

Run the float check after any sheet change: bigger prizes mean bigger worst cases.

Devnet needs none of this — its tiers pay SOL alone, and the stand-in tokens are minted
by `top-up` rather than bought.

---

## The app

```
cd ../scratch-cards
./gradlew installDevnetDebug        # devnet build
./gradlew installMainnetRelease     # signed mainnet build (~/interstellar-dapps.keystore)
```

Both flavors share one application id, so only one is installed at a time.

**A sheet republish does not need an app build.** Prices, prizes, odds and which cards
exist all come from the on-chain config; the app carries only per-card copy and art.
Rebuild when app code changes.

---

## Watching it run

The sheet tool's **Analytics** tab shows the live counters (cards sold, SOL in, payouts,
jackpots) and graphs a chosen time range. History is recorded only while that dev server
is running — the chain holds lifetime totals, not a time series.

```
scratch-ops analytics --mainnet     # same counters, one shot (--json for a machine)
```

The tab's recorder is `scratch-ops analytics --watch`, which the dev server runs through cargo.

---

## Stray cards

Cards from before the current card layout sit on the rollup at addresses `close-card` cannot
derive from a player. `scratch-ops close-stray-cards` lists every card account the admin can see
there, marking each current-layout card as live; `--go` closes the strays by address through
`close_stray_card` (31), their rent going back to the house. The program refuses a card of the
current size, so a live ticket is never touched.
