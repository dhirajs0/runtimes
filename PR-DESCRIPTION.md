<!--
  Draft PR description for the stable2606 integration, in the format of Oliver's #1159.
  Paste the content below (from "Integrates SDK release" onward) into the GitHub PR body.
  Checkboxes track integration status; @handles are the UPSTREAM PR authors (ping for
  expert input / review). Commit links use short hashes on branch `dhiraj-release-2606`
  and resolve once pushed: https://github.com/polkadot-fellows/runtimes/commit/<hash>.
  Backing audit (full 85-PR delta incl. no-ops + reproduction): see integration-log.md.
-->

Integrates SDK release **stable2606** (from `unstable2604`).

Method: enumerated every upstream PR merged between the two releases (85 after resolving
backports; see `integration-log.md` for the full delta and the no-op justifications), then
integrated one-by-one. `psvm` handled the version bump (`Cargo.toml`, 187 crates). Owners
below are the **upstream PR authors** — please verify your item.

Only **4** of the 85 upstream PRs needed runtime code changes (#12176, #10742, #12149,
#12158); the rest are no-ops for the runtimes (pallet-internal / node / framework / other
network / already-ahead) — each justified in `integration-log.md`.

## Verification

- ✅ `cargo check` (std): **13/13 runtimes** compile (Encointer excluded — see below).
- ✅ WASM build (`cargo build`, no_std): **13/13 runtimes** produce runtime WASM.
- ✅ Tests: **382 passing, 0 failures** — all 13 per-runtime suites + the Collectives
  emulated suite (the Fellowship tests exercise the #12149 `BadOrigin` change) + `pallet-ah-ops`
  / `pallet-remote-proxy`.
- ✅ `try-runtime on-runtime-upgrade` vs **live Polkadot Asset Hub state**: single-block
  migrations pass `PreAndPost` + idempotency checks; weight safe (PoV 4.0 KiB, 0.21% ref_time).
  (The multi-block-migration phase is not dry-runnable via try-runtime for a parachain — it
  needs the `set_validation_data` inherent — so the pre-existing MBMs are left to CI.)
- ⏳ Deferred to CI / follow-up: the remaining emulated integration suites (asset hubs, bridge
  hubs, coretime, people, governance) and weights regeneration (separate PR, à la #1163).

> **Encointer is temporarily disabled** — the external `encointer-*` crates don't yet support
> `stable2606`. Disabled the same way as the previous bump (#1159 → re-enabled in #1162);
> re-enable once compatible releases are published. cc @clangenb.

## Migrations / XCMP

- [x] @bkchr — [#12176](https://github.com/paritytech/polkadot-sdk/pull/12176) xcmp-queue stores bytes in channel status → storage `v6→v7`; wired `MigrateV6ToV7` into all 10 XcmpQueue runtimes · `97c4944`

## FRAME (deprecations & cleanups)

- [x] @Kanasjnr — [#12149](https://github.com/paritytech/polkadot-sdk/pull/12149) `frame_support::error` module removed → switched to `sp_runtime::traits::BadOrigin` · `2f4ecd8`
- [x] @Kanasjnr — [#12158](https://github.com/paritytech/polkadot-sdk/pull/12158) `sp_core` hashing re-export removed → `sp_core::blake2_256` → `sp_io::hashing::blake2_256` in `pallets/ah-ops` (caught by build) · `2da147e`
- [x] @Kanasjnr — [#12131](https://github.com/paritytech/polkadot-sdk/pull/12131) `ToStakingPot` removed — **no-op** (we use a local `CreditToStakingPot`, not the removed symbol)
- [x] @Kanasjnr — [#12145](https://github.com/paritytech/polkadot-sdk/pull/12145) `NegativeImbalance` removed from `polkadot-runtime-common` — **no-op** (we use `Currency::NegativeImbalance` / `parachains_common`'s, both still present)
- [x] @Kanasjnr — [#12209](https://github.com/paritytech/polkadot-sdk/pull/12209) `AssetsToBlockAuthor` removed — **no-op** (encointer defines its own local struct)

## Consensus / Aura

- [ ] @bkchr — [#12113](https://github.com/paritytech/polkadot-sdk/pull/12113) Aura: fetch slot duration at parent, not best block

## Staking-async

- [ ] @sigurpol — [#12100](https://github.com/paritytech/polkadot-sdk/pull/12100) `div_ceil` for `VoterSnapshotPerBlock`
- [ ] @sigurpol — [#12199](https://github.com/paritytech/polkadot-sdk/pull/12199) gate `reap_stash` by existential deposit

## Nomination pools

- [ ] @rossbulat — [#12297](https://github.com/paritytech/polkadot-sdk/pull/12297) permissionless full unbond of depositor in `destroying` state
- [ ] @sigurpol — [#12402](https://github.com/paritytech/polkadot-sdk/pull/12402) benchmark against staking-async, enable on AHW

## DAP

- [ ] @sigurpol — [#12246](https://github.com/paritytech/polkadot-sdk/pull/12246) pallet-dap: re-export `WeightInfo` at crate root (import-path change)

## Governance / Referenda

- [ ] @bkchr — [#12203](https://github.com/paritytech/polkadot-sdk/pull/12203) pallet-referenda: check before decrementing deciding count

## Transaction extensions

- [ ] @georgepisaltu — [#12027](https://github.com/paritytech/polkadot-sdk/pull/12027) extend PGAS filter to allow batches

## XCM

- [ ] @franciscoaguirre — [#11662](https://github.com/paritytech/polkadot-sdk/pull/11662) Hand-off protocol
- [ ] @franciscoaguirre — [#12222](https://github.com/paritytech/polkadot-sdk/pull/12222) remove stale non-audited warning in pallet-parameters

## pallet-revive

- [ ] @athei — [#11767](https://github.com/paritytech/polkadot-sdk/pull/11767) rework `sp-virtualization` API
- [ ] @0xRVE — [#12069](https://github.com/paritytech/polkadot-sdk/pull/12069) fix execution tracer reporting zero gas for plain transfers
- [ ] @marian-radu — [#12115](https://github.com/paritytech/polkadot-sdk/pull/12115) recalibrate `contains_storage` benchmark
- [ ] @0xRVE — [#12216](https://github.com/paritytech/polkadot-sdk/pull/12216) test dry-run max storage deposit
- [ ] @pgherveou — [#12225](https://github.com/paritytech/polkadot-sdk/pull/12225) map account in `prepare_dry_run`

## Assets precompiles

- [ ] @0xRVE — [#11942](https://github.com/paritytech/polkadot-sdk/pull/11942) EIP-2612 permit integration tests
- [ ] @0xRVE — [#12048](https://github.com/paritytech/polkadot-sdk/pull/12048) replace balance `u64` with `u128` in tests
- [ ] @0xRVE — [#12196](https://github.com/paritytech/polkadot-sdk/pull/12196) saturate permit/approval allowance

## BEEFY / MMR

- [ ] @dharjeezy — [#11734](https://github.com/paritytech/polkadot-sdk/pull/11734) try-state check for pallet-beefy-mmr
- [ ] @Klapeyron — [#8964](https://github.com/paritytech/polkadot-sdk/pull/8964) make BEEFY aware of duplicated authorities

## Benchmarking

- [ ] @pgherveou — [#10992](https://github.com/paritytech/polkadot-sdk/pull/10992) support child-trie key whitelisting

## Parachain / cumulus

- [ ] @sandreim — [#11894](https://github.com/paritytech/polkadot-sdk/pull/11894) enable parachain code size up to 5MiB — **no-op** (relay primitive)
- [x] @eskimor — [#10742](https://github.com/paritytech/polkadot-sdk/pull/10742) candidate descriptor v3: required `Config::SchedulingSignatureVerifier = ()` + `RelayParentOffsetApi::max_claim_queue_offset` across all 12 parachains (v3 disabled) · `eb5fb42` ⚠️ needs @eskimor review

## Misc / to triage

- [ ] @Szegoo — [#12012](https://github.com/paritytech/polkadot-sdk/pull/12012) allow Emergency origin to set PSM max debt (confirm PSM in scope)
- [ ] @bkontur — [#12059](https://github.com/paritytech/polkadot-sdk/pull/12059) pallet-transaction-storage: `publish=false`, drop from umbrella
- [ ] @skunert — [#12084](https://github.com/paritytech/polkadot-sdk/pull/12084) allow calling `runtime_api` with supplied storage overlay
- [ ] @sigurpol — [#12171](https://github.com/paritytech/polkadot-sdk/pull/12171) wire pallet-recovery into benchmark list (KAH recovery was modernized)
- [ ] @sigurpol — [#12140](https://github.com/paritytech/polkadot-sdk/pull/12140) benchmark revive with AH runtime (Westend; pattern may apply)
- [ ] @sigurpol — [#12092](https://github.com/paritytech/polkadot-sdk/pull/12092) move py/trsry drain migration to Westend RC (confirm no PAH/KAH analog)
- [ ] @sandreim — [#10165](https://github.com/paritytech/polkadot-sdk/pull/10165) YAP Gaming (opaque title — read diff)
- [ ] @pepoviola — [#12011](https://github.com/paritytech/polkadot-sdk/pull/12011) refactor share coretime to 3/4 paras (likely zombienet-only)

## General

- [ ] Re-benchmark weights (separate PR, à la #1163)
- [ ] Check for in-code TODOs
- [x] Check for all migrations (`SingleBlockMigrations` / MBM tuples per runtime) — xcmp v7 wired into all 10 XcmpQueue runtimes; single-block set dry-run-verified on live PAH state
- [ ] Bump `spec_version` on all touched runtimes
- [x] CHANGELOG — entries added under `[Unreleased]` (fill in the PR number)
- [x] Enumerate full delta + justify no-ops (`integration-log.md`)
- [ ] 49 upstream PRs classified **no-op** for runtimes (node/CI/release/Westend-only) — see `integration-log.md`
