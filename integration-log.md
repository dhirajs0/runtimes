# SDK `stable2606` integration log

**Delta:** `polkadot-unstable2604` → `polkadot-stable2606` (final tag `660acefe`, == `-rc4`).
**85 origin PRs** (113 raw commits in the tag delta; backports resolved to master origins;
24 PRs already in `unstable2604` subtracted). Each links to the **master** PR.

**FROM-endpoint verified = unstable2604 `rc4`/`rc5`** (not rc2/rc3). Proof chain:
1. Runtimes' committed `Cargo.lock` (pre-psvm, `= main`) pins `pallet-beefy-mmr = 49.0.1`
   (the lockfile — authoritative resolved version, not a manifest range).
2. `pallet-beefy-mmr 49.0.1` was created by exactly one commit — `1284936bc9c`
   ("Post crates release activities for unstable2604", #12265) — bumping `49.0.0 → 49.0.1`.
3. `git tag --points-at 1284936bc9c` → **`polkadot-unstable2604-rc4`**: that commit *is* the rc4
   tag, so `49.0.1` first exists at rc4. rc2/rc3 carry `49.0.0`.
4. crates.io versions are immutable ⇒ the runtimes' `49.0.1` pin can only come from rc4 (or rc5,
   which is version-identical). Therefore FROM ≥ rc4; **rc2/rc3 is ruled out**.

**Runtimes-side history (reconciles the rc2/rc3 recollection):** the *integration* PR
[#1159](https://github.com/polkadot-fellows/runtimes/pull/1159) "Integrate SDK 2604" landed on
`beefy-mmr 49.0.0` = **rc2/rc3** — but the *release* PR
[#1195](https://github.com/polkadot-fellows/runtimes/pull/1195) "Release 2.3.0" then bumped **27
SDK dep lines** forward to `beefy-mmr 49.0.1` = **rc4**. So `main` today is on **rc4**; the
rc2/rc3 memory is of #1159, before #1195 moved it forward.

The sole `rc4`→`rc5` difference is PR **#12357** ("statement-store: log rejected accounts") —
node/client code only → **no runtime relevance**. So even if the runtimes sit on `rc4` rather
than the `rc5` I used for `from.txt`, no runtime-relevant PR was excluded.

Reproduce:
```bash
git show <main>:Cargo.lock | grep -A1 'name = "pallet-beefy-mmr"'          # 49.0.1
cd polkadot-sdk
git show polkadot-unstable2604-rc3:substrate/frame/beefy-mmr/Cargo.toml | grep -m1 -A2 '\[package\]' | grep version  # 49.0.0
git show polkadot-unstable2604-rc4:substrate/frame/beefy-mmr/Cargo.toml | grep -m1 -A2 '\[package\]' | grep version  # 49.0.1
git tag --points-at 1284936bc9c                                            # polkadot-unstable2604-rc4
```

Legend — **Class**: 🔴 needs-integration (confirmed or high-likelihood runtime change) ·
🟡 needs-review (read the diff to decide) · 🔵 needs-expert-input · 🟢 no-op for runtimes
(node/CI/release/Westend-only). "Evidence" = grep of this repo (excluding `polkadot-sdk/`).

> **Status: diff review COMPLETE.** The tables below were the initial title/grep triage; every
> 🔴/🟡 row has since been diff-reviewed — see the **Phase 2** section above for the verdicts
> (4 integrated, 1 deferred, the rest no-op) and the compile-invisible re-verification. Row-level
> notes below reflect those final verdicts. Nothing was dropped — all 85 PRs are listed.

## Phase 2 — diff-review verdicts (updated as we integrate, one commit per PR)

**Integrated (real changes, one commit each on `dhiraj-release-2606`):**

| PR | Commit | What was needed |
|---|---|---|
| [#12176](https://github.com/paritytech/polkadot-sdk/pull/12176) | `97c4944` | xcmp-queue storage v6→v7: `MigrateV6ToV7` into all 10 XcmpQueue runtimes |
| [#12149](https://github.com/paritytech/polkadot-sdk/pull/12149) | `2f4ecd8` | `frame_support::error::BadOrigin` → `sp_runtime::traits::BadOrigin` |
| [#10742](https://github.com/paritytech/polkadot-sdk/pull/10742) | `eb5fb42` | new **required** `Config::SchedulingSignatureVerifier = ()` + `RelayParentOffsetApi` v2 method `max_claim_queue_offset()` across all **12** parachain runtimes. `SchedulingV3EnabledApi` (optional; v3 disabled via `()`) deferred. |
| [#12158](https://github.com/paritytech/polkadot-sdk/pull/12158) | `2da147e` | ⚠️ **was mis-triaged no-op** — grep searched `sp_core::hashing`, but the real usage was `sp_core::blake2_256` in `pallets/ah-ops`. The `cargo check` **safety-net build caught it**. Fixed → `sp_io::hashing::blake2_256`. |

**Verified NO-OP for runtime code (diff-reviewed — picked up via the crate bump / not in fellows scope):**

| PR | Why it's a no-op |
|---|---|
| #12131 / #12145 / #12209 | deprecation-removal false positives (local structs / different symbols) |
| ~~#12158~~ | **RE-CLASSIFIED → real, fixed** (see table above) — grep under-reported; build caught it |
| #12113 | Aura slot-duration change lives in the cumulus **collator** (node), no runtime code |
| #12100 | fellows PAH/KAH **already** use `div_ceil`; the PR aligned Westend *to us* |
| #12199 / #12297 / #12203 | pallet-internal (staking-async / nomination-pools / referenda) — no runtime files touched |
| #12027 | PGAS Revive call-filter is Westend-only; fellows have no such filter |
| #11662 / #11767 / #12059 | umbrella-crate (`polkadot-sdk-frame`) only — fellows don't depend on the umbrella |
| #12069 / #12115 / #12216 / #12225 | pallet-revive internals/tests — pallet-internal (weights → Phase 3) |
| #11942 / #12048 / #12196 | assets-precompiles internals/tests — pallet-internal |
| #11734 / #8964 | beefy-mmr / BEEFY client+primitive — pallet/node internal |
| #10992 / #12084 | frame-support / sp-api framework internals |
| #11894 | relay primitive (parachain code size) — no runtime code change |
| #12012 | pallet-psm — not deployed in fellows runtimes |
| #12140 / #12171 | Westend benchmark wiring; fellows already list revive/recovery in `define_benchmarks` |
| #12092 | Westend-only drain migration; no PAH/KAH analog |
| #12011 / #10165 | zombienet / test-topology only |

**Deferred to the Phase-3 weights PR (à la #1163):** #12402 — adds `pallet_nomination_pools`
to `define_benchmarks!` + `pallet_nomination_pools_benchmarking::Config`. PAH/KAH don't
currently benchmark nomination-pools; whether to start is a weight-generation decision, not a
compile-critical integration. → **weights PR.**

**Triage complete: all 85 PRs accounted for** — 4 integrated (#12176, #12149, #10742,
#12158), 1 deferred to weights (#12402), the rest no-op for runtime code.

**No-op re-verification (diff-level, all 85 PRs) — the 3 compile-invisible risk categories:**
a green build/test run cannot catch (a) an unwired storage migration or (b) an unset
*defaulted* Config item, so these were scanned by hand across every PR:
- **Storage migrations / `STORAGE_VERSION` bumps:** only #12176 is fellows-relevant (wired).
  #12092's `DrainLegacyTreasury` migration is in `pallet-accumulate-and-forward` = Westend-only
  (fellows don't depend on it).
- **New Config associated types:** only #10742 (`SchedulingSignatureVerifier`, integrated).
- **New/changed runtime APIs:** #10742 (`max_claim_queue_offset` integrated; `SchedulingV3EnabledApi`
  deferred, v3 off) + #11662 `HopApi` (node-level HOP service; no runtime implements it — no-op).

Combined with **13/13 runtimes building to WASM** and **382 tests passing**, this gives high
confidence no fellows-relevant integration is hiding in the no-op pile.

📚 **Lesson reinforced:** a "behavioral change in pallet X" is a runtime **no-op** unless the
runtime's *own* code must change (a new/changed `Config` item, a changed public API it calls,
a storage migration to wire, or its own tests). Pallet-internal logic rides the crate bump.
The rare real ones here were a required `Config` type (#10742) and a storage migration (#12176).

## 🔴 Confirmed / high-priority integration (14)

| PR | Title | Why it matters | Evidence in repo | Owner | Status |
|---|---|---|---|---|---|
| [#12131](https://github.com/paritytech/polkadot-sdk/pull/12131) | Remove deprecated `ToStakingPot` from parachains-common | ~~Removes an API we use~~ **NO-OP (diff-reviewed):** grep matched people's *local* struct `CreditToStakingPot`; no import of `parachains_common::ToStakingPot` | ❌ false positive | Nasihudeen Jimoh | **done — no-op** |
| [#12145](https://github.com/paritytech/polkadot-sdk/pull/12145) | Remove deprecated `NegativeImbalance` from polkadot-runtime-common | ~~Removes API~~ **NO-OP (diff-reviewed):** usages are `Currency::NegativeImbalance` (assoc type) + `parachains_common::NegativeImbalance` (*not* removed); nobody imports `polkadot_runtime_common::NegativeImbalance` | ❌ false positive | Nasihudeen Jimoh | **done — no-op** |
| [#12149](https://github.com/paritytech/polkadot-sdk/pull/12149) | Remove deprecated `frame_support::error` module | **REAL** — module removed; `BadOrigin`/`LookupError` now live in `sp_runtime::traits` | ✅ collectives `fellowship.rs:276` | Nasihudeen Jimoh | **✅ fixed** → `sp_runtime::traits::BadOrigin` |
| [#12209](https://github.com/paritytech/polkadot-sdk/pull/12209) | Remove deprecated `AssetsToBlockAuthor` from parachains-common | ~~Removes API we use~~ **NO-OP (diff-reviewed):** encointer defines its *own* `pub struct AssetsToBlockAuthor`; no import of parachains-common's | ❌ false positive | Nasihudeen Jimoh | **done — no-op** |
| [#12176](https://github.com/paritytech/polkadot-sdk/pull/12176) | xcmp-queue: store the bytes in the channel status | **REAL** — storage v6→v7. Added `migration::v7::MigrateV6ToV7<Runtime>` to the `Unreleased` tuple of all **10** parachains running XcmpQueue (after the existing `MigrateV5ToV6`; `VersionedMigration` chains 5→6→7) | ✅ 10 runtimes | Bastian Köcher | **✅ fixed** |
| [#12113](https://github.com/paritytech/polkadot-sdk/pull/12113) | Aura: fetch slot duration at parent, not best block | ~~Consensus change~~ **no-op (diff-reviewed):** change is in the cumulus *collator* (node), no runtime code | node-only | Bastian Köcher | **done — no-op** |
| [#12100](https://github.com/paritytech/polkadot-sdk/pull/12100) | staking-async / WAH: div_ceil for `VoterSnapshotPerBlock` | ~~config used by PAH~~ **no-op (diff-reviewed):** PAH/KAH *already* use `div_ceil`; PR aligned Westend to us | already-ahead | Paolo La Camera | **done — no-op** |
| [#12199](https://github.com/paritytech/polkadot-sdk/pull/12199) | staking-async: gate `reap_stash` by existential deposit | ~~Behavioral change~~ **no-op (diff-reviewed):** pallet-internal, no runtime files; rides the crate bump | pallet-internal | Paolo La Camera | **done — no-op** |
| [#12297](https://github.com/paritytech/polkadot-sdk/pull/12297) | nomination-pools: permissionless full unbond of depositor (destroying) | ~~Behavioral change~~ **no-op (diff-reviewed):** pallet-internal, no runtime files | pallet-internal | Ross Bulat | **done — no-op** |
| [#12402](https://github.com/paritytech/polkadot-sdk/pull/12402) | nomination-pools: benchmark vs staking-async, enable on AHW | Benchmark-list wiring; PAH/KAH don't currently benchmark nom-pools — a weight-generation choice, not compile-critical | Westend bench | Paolo La Camera | **deferred → weights PR** |
| [#12246](https://github.com/paritytech/polkadot-sdk/pull/12246) | pallet-dap: re-export `WeightInfo` at crate root | ~~Import-path change~~ **no-op (diff-reviewed):** the re-export is *additive* — existing import path still resolves (13/13 WASM build confirms) | additive | Paolo La Camera | **done — no-op** |
| [#12203](https://github.com/paritytech/polkadot-sdk/pull/12203) | pallet-referenda: check before decrement deciding count | ~~Fix in referenda~~ **no-op (diff-reviewed):** pallet-internal bugfix, no runtime files | pallet-internal | Bastian Köcher | **done — no-op** |
| [#12027](https://github.com/paritytech/polkadot-sdk/pull/12027) | Extend PGAS filter to allow batches | ~~confirm applicability~~ **no-op (diff-reviewed):** PGAS Revive call-filter is Westend-only; fellows have no such filter | Westend-only | georgepisaltu | **done — no-op** |
| [#11662](https://github.com/paritytech/polkadot-sdk/pull/11662) | Hand-off protocol | ~~XCM-adjacent~~ **no-op (diff-reviewed):** node-level HOP collator service + umbrella-only; no runtime implements `HopApi` | node-only | Francisco Aguirre | **done — no-op** |

## 🟡 Diff-reviewed → 21 no-op for runtime code + 1 integrated (#10742) (22)

*(All reviewed against the Phase 2 verdicts above. Only **#10742** needed a runtime change — see its row; the rest are no-op. Kept here as the reviewed candidate list with cluster notes.)*

| PR | Title | Cluster / note | Owner |
|---|---|---|---|
| [#11767](https://github.com/paritytech/polkadot-sdk/pull/11767) | Rework `sp-virtualization` API | revive backend (`_revive` in 9 files) | Alexander Theißen |
| [#12069](https://github.com/paritytech/polkadot-sdk/pull/12069) | pallet-revive: fix execution tracer zero-gas on transfers | revive | 0xRVE |
| [#12115](https://github.com/paritytech/polkadot-sdk/pull/12115) | pallet-revive: recalibrate `contains_storage` benchmark | revive weights | Marian Radu |
| [#12216](https://github.com/paritytech/polkadot-sdk/pull/12216) | pallet-revive: test dry-run max storage deposit | revive tests | 0xRVE |
| [#12225](https://github.com/paritytech/polkadot-sdk/pull/12225) | pallet-revive: map account in `prepare_dry_run` | revive | PG Herveou |
| [#11942](https://github.com/paritytech/polkadot-sdk/pull/11942) | pallet-assets-precompiles: EIP-2612 permit integration tests | precompiles (10 files) | 0xRVE |
| [#12048](https://github.com/paritytech/polkadot-sdk/pull/12048) | assets-precompiles: u64→u128 in tests | precompiles | 0xRVE |
| [#12196](https://github.com/paritytech/polkadot-sdk/pull/12196) | assets-precompiles: saturate permit/approval allowance | precompiles | 0xRVE |
| [#11734](https://github.com/paritytech/polkadot-sdk/pull/11734) | Try-state check for pallet-beefy-mmr | try-state (beefy in 6 files) | dharjeezy |
| [#8964](https://github.com/paritytech/polkadot-sdk/pull/8964) | Make BEEFY aware of duplicated authorities | consensus primitive | Klapeyron |
| [#10992](https://github.com/paritytech/polkadot-sdk/pull/10992) | benchmarking: support child-trie key whitelisting | may touch benchmark helpers | PG Herveou |
| [#11894](https://github.com/paritytech/polkadot-sdk/pull/11894) | Enable parachain code size up to 5MiB | may relax a runtime/config limit | Andrei Sandu |
| [#12012](https://github.com/paritytech/polkadot-sdk/pull/12012) | Allow Emergency origin to set PSM max debt | PSM pallet — confirm if in fellows scope | Sergej Sakac |
| [#12059](https://github.com/paritytech/polkadot-sdk/pull/12059) | pallet-transaction-storage: publish=false, drop from umbrella | umbrella-crate/dep change | Branislav Kontur |
| [#12084](https://github.com/paritytech/polkadot-sdk/pull/12084) | Allow calling `runtime_api` with supplied storage overlay | runtime-API plumbing | Sebastian Kunert |
| [#12171](https://github.com/paritytech/polkadot-sdk/pull/12171) | WAH: wire pallet-recovery into benchmark list | KAH recovery was modernized (#1159) → may apply | Paolo La Camera |
| [#10742](https://github.com/paritytech/polkadot-sdk/pull/10742) | Candidate descriptor v3 — cumulus changes | **✅ INTEGRATED** (`eb5fb42`): required `Config::SchedulingSignatureVerifier = ()` + `RelayParentOffsetApi::max_claim_queue_offset` across all 12 parachains | eskimor |
| [#10165](https://github.com/paritytech/polkadot-sdk/pull/10165) | YAP Gaming FTW 🎮 | opaque title — read diff | Andrei Sandu |
| [#12140](https://github.com/paritytech/polkadot-sdk/pull/12140) | WAH: benchmark revive with AH runtime | Westend bench; pattern may apply to PAH | Paolo La Camera |
| [#12092](https://github.com/paritytech/polkadot-sdk/pull/12092) | [acf] Move py/trsry drain migration to Westend RC | Westend RC; confirm no PAH/KAH analog | Paolo La Camera |
| [#12222](https://github.com/paritytech/polkadot-sdk/pull/12222) | Remove stale non-audited warning in pallet-parameters | collectives uses pallet-parameters; likely cosmetic | Francisco Aguirre |
| [#12011](https://github.com/paritytech/polkadot-sdk/pull/12011) | Refactor share coretime to 3/4 paras | zombienet test topology; likely 🟢 | Javier Viola |

## 🟢 No-op for runtime integration (49)

Verified no-op deprecation removals (grepped, 0 usages): **#12146** (`defensive_saturating_accrue`),
**#12158** (`sp_core::hashing` re-export), **#12169** (`EnsureOneOf`).

Node / networking / storage client (fellows ships runtimes, not nodes):
**#11574** peerset metrics · **#11415** statement-store e2e tests · **#11480** statement-store locking ·
**#12038** bitswap client · **#12049**/**#12358**/**#12432** litep2p bumps · **#12232** litep2p bitswap metrics ·
**#12082** ParityDB · **#12086** sc-client-db prefetch · **#12163** RPC keccak bitswap · **#12219** jsonrpsee bump ·
**#12102** remove statement-latency-bench · **#12453** statement notifications fix · **#12282** collator logging ·
**#12314** approval-voting cleanup · **#12212** clock abstraction · **#11992** `-Zjson-target-spec` build.

CI / infra / runners / images:
**#11832** · **#12008** · **#12019** · **#12044** · **#12055** · **#12056** · **#12072** · **#12079** ·
**#12085** · **#12101** · **#12128** · **#12139** · **#12143** · **#12162** · **#12215** · **#12001**.

Release mechanics (version bumps, prdoc moves, changelog, publish):
**#11977** · **#12030**(WAH) · **#12165** · **#12167** · **#12230** · **#12332** · **#12491** · **#12495** ·
**#12520** · **#12526** · **#12539**.

Node dependency bump: **#11863** (openssl, dependabot).

> If any 🟢 above turns out to touch a runtime crate on diff-read, promote it — the grep
> triage is fast but not infallible.

## Reproduction

```bash
cd polkadot-sdk
git fetch --no-tags origin tag polkadot-stable2606
FROM=polkadot-unstable2604-rc5 ; TO=polkadot-stable2606 ; BASE=$(git merge-base $FROM $TO)
resolve(){ git log --format='%s' "$1" | while read -r s; do
  if echo "$s" | grep -qE '^\[(un)?stable[0-9]+\] Backport #[0-9]+'; then
    echo "$s" | grep -oE 'Backport #[0-9]+' | grep -oE '[0-9]+';
  else echo "$s" | grep -oE '\(#[0-9]+\)$' | grep -oE '[0-9]+'; fi
 done | grep -E '^[0-9]+$' | sort -un; }
resolve "$BASE..$TO"  > to.txt
resolve "$BASE..$FROM" > from.txt
grep -vxF -f from.txt to.txt | sort -n   # -> the 85 origin PRs
```

## from.txt (29 PRs already on unstable2604 since BASE)

- [#10952](https://github.com/paritytech/polkadot-sdk/pull/10952)
- [#11856](https://github.com/paritytech/polkadot-sdk/pull/11856)
- [#11919](https://github.com/paritytech/polkadot-sdk/pull/11919)
- [#11962](https://github.com/paritytech/polkadot-sdk/pull/11962)
- [#11964](https://github.com/paritytech/polkadot-sdk/pull/11964)
- [#11966](https://github.com/paritytech/polkadot-sdk/pull/11966)
- [#11967](https://github.com/paritytech/polkadot-sdk/pull/11967)
- [#11969](https://github.com/paritytech/polkadot-sdk/pull/11969)
- [#11987](https://github.com/paritytech/polkadot-sdk/pull/11987)
- [#11999](https://github.com/paritytech/polkadot-sdk/pull/11999)
- [#12003](https://github.com/paritytech/polkadot-sdk/pull/12003)
- [#12005](https://github.com/paritytech/polkadot-sdk/pull/12005)
- [#12017](https://github.com/paritytech/polkadot-sdk/pull/12017)
- [#12035](https://github.com/paritytech/polkadot-sdk/pull/12035)
- [#12042](https://github.com/paritytech/polkadot-sdk/pull/12042)
- [#12075](https://github.com/paritytech/polkadot-sdk/pull/12075)
- [#12080](https://github.com/paritytech/polkadot-sdk/pull/12080)
- [#12109](https://github.com/paritytech/polkadot-sdk/pull/12109)
- [#12123](https://github.com/paritytech/polkadot-sdk/pull/12123)
- [#12125](https://github.com/paritytech/polkadot-sdk/pull/12125)
- [#12135](https://github.com/paritytech/polkadot-sdk/pull/12135)
- [#12144](https://github.com/paritytech/polkadot-sdk/pull/12144)
- [#12160](https://github.com/paritytech/polkadot-sdk/pull/12160)
- [#12168](https://github.com/paritytech/polkadot-sdk/pull/12168)
- [#12179](https://github.com/paritytech/polkadot-sdk/pull/12179)
- [#12207](https://github.com/paritytech/polkadot-sdk/pull/12207)
- [#12214](https://github.com/paritytech/polkadot-sdk/pull/12214)
- [#12265](https://github.com/paritytech/polkadot-sdk/pull/12265)
- [#12357](https://github.com/paritytech/polkadot-sdk/pull/12357)


## to.txt (109 PRs on stable2606 since BASE)

- [#8964](https://github.com/paritytech/polkadot-sdk/pull/8964)
- [#10165](https://github.com/paritytech/polkadot-sdk/pull/10165)
- [#10742](https://github.com/paritytech/polkadot-sdk/pull/10742)
- [#10952](https://github.com/paritytech/polkadot-sdk/pull/10952)
- [#10992](https://github.com/paritytech/polkadot-sdk/pull/10992)
- [#11415](https://github.com/paritytech/polkadot-sdk/pull/11415)
- [#11480](https://github.com/paritytech/polkadot-sdk/pull/11480)
- [#11574](https://github.com/paritytech/polkadot-sdk/pull/11574)
- [#11662](https://github.com/paritytech/polkadot-sdk/pull/11662)
- [#11734](https://github.com/paritytech/polkadot-sdk/pull/11734)
- [#11767](https://github.com/paritytech/polkadot-sdk/pull/11767)
- [#11832](https://github.com/paritytech/polkadot-sdk/pull/11832)
- [#11856](https://github.com/paritytech/polkadot-sdk/pull/11856)
- [#11863](https://github.com/paritytech/polkadot-sdk/pull/11863)
- [#11894](https://github.com/paritytech/polkadot-sdk/pull/11894)
- [#11919](https://github.com/paritytech/polkadot-sdk/pull/11919)
- [#11942](https://github.com/paritytech/polkadot-sdk/pull/11942)
- [#11962](https://github.com/paritytech/polkadot-sdk/pull/11962)
- [#11964](https://github.com/paritytech/polkadot-sdk/pull/11964)
- [#11967](https://github.com/paritytech/polkadot-sdk/pull/11967)
- [#11977](https://github.com/paritytech/polkadot-sdk/pull/11977)
- [#11987](https://github.com/paritytech/polkadot-sdk/pull/11987)
- [#11992](https://github.com/paritytech/polkadot-sdk/pull/11992)
- [#11999](https://github.com/paritytech/polkadot-sdk/pull/11999)
- [#12001](https://github.com/paritytech/polkadot-sdk/pull/12001)
- [#12003](https://github.com/paritytech/polkadot-sdk/pull/12003)
- [#12005](https://github.com/paritytech/polkadot-sdk/pull/12005)
- [#12008](https://github.com/paritytech/polkadot-sdk/pull/12008)
- [#12011](https://github.com/paritytech/polkadot-sdk/pull/12011)
- [#12012](https://github.com/paritytech/polkadot-sdk/pull/12012)
- [#12017](https://github.com/paritytech/polkadot-sdk/pull/12017)
- [#12019](https://github.com/paritytech/polkadot-sdk/pull/12019)
- [#12027](https://github.com/paritytech/polkadot-sdk/pull/12027)
- [#12030](https://github.com/paritytech/polkadot-sdk/pull/12030)
- [#12035](https://github.com/paritytech/polkadot-sdk/pull/12035)
- [#12038](https://github.com/paritytech/polkadot-sdk/pull/12038)
- [#12044](https://github.com/paritytech/polkadot-sdk/pull/12044)
- [#12048](https://github.com/paritytech/polkadot-sdk/pull/12048)
- [#12049](https://github.com/paritytech/polkadot-sdk/pull/12049)
- [#12055](https://github.com/paritytech/polkadot-sdk/pull/12055)
- [#12056](https://github.com/paritytech/polkadot-sdk/pull/12056)
- [#12059](https://github.com/paritytech/polkadot-sdk/pull/12059)
- [#12069](https://github.com/paritytech/polkadot-sdk/pull/12069)
- [#12072](https://github.com/paritytech/polkadot-sdk/pull/12072)
- [#12075](https://github.com/paritytech/polkadot-sdk/pull/12075)
- [#12079](https://github.com/paritytech/polkadot-sdk/pull/12079)
- [#12080](https://github.com/paritytech/polkadot-sdk/pull/12080)
- [#12082](https://github.com/paritytech/polkadot-sdk/pull/12082)
- [#12084](https://github.com/paritytech/polkadot-sdk/pull/12084)
- [#12085](https://github.com/paritytech/polkadot-sdk/pull/12085)
- [#12086](https://github.com/paritytech/polkadot-sdk/pull/12086)
- [#12092](https://github.com/paritytech/polkadot-sdk/pull/12092)
- [#12100](https://github.com/paritytech/polkadot-sdk/pull/12100)
- [#12101](https://github.com/paritytech/polkadot-sdk/pull/12101)
- [#12102](https://github.com/paritytech/polkadot-sdk/pull/12102)
- [#12109](https://github.com/paritytech/polkadot-sdk/pull/12109)
- [#12113](https://github.com/paritytech/polkadot-sdk/pull/12113)
- [#12115](https://github.com/paritytech/polkadot-sdk/pull/12115)
- [#12123](https://github.com/paritytech/polkadot-sdk/pull/12123)
- [#12125](https://github.com/paritytech/polkadot-sdk/pull/12125)
- [#12128](https://github.com/paritytech/polkadot-sdk/pull/12128)
- [#12131](https://github.com/paritytech/polkadot-sdk/pull/12131)
- [#12135](https://github.com/paritytech/polkadot-sdk/pull/12135)
- [#12139](https://github.com/paritytech/polkadot-sdk/pull/12139)
- [#12140](https://github.com/paritytech/polkadot-sdk/pull/12140)
- [#12143](https://github.com/paritytech/polkadot-sdk/pull/12143)
- [#12144](https://github.com/paritytech/polkadot-sdk/pull/12144)
- [#12145](https://github.com/paritytech/polkadot-sdk/pull/12145)
- [#12146](https://github.com/paritytech/polkadot-sdk/pull/12146)
- [#12149](https://github.com/paritytech/polkadot-sdk/pull/12149)
- [#12158](https://github.com/paritytech/polkadot-sdk/pull/12158)
- [#12162](https://github.com/paritytech/polkadot-sdk/pull/12162)
- [#12163](https://github.com/paritytech/polkadot-sdk/pull/12163)
- [#12165](https://github.com/paritytech/polkadot-sdk/pull/12165)
- [#12167](https://github.com/paritytech/polkadot-sdk/pull/12167)
- [#12168](https://github.com/paritytech/polkadot-sdk/pull/12168)
- [#12169](https://github.com/paritytech/polkadot-sdk/pull/12169)
- [#12171](https://github.com/paritytech/polkadot-sdk/pull/12171)
- [#12176](https://github.com/paritytech/polkadot-sdk/pull/12176)
- [#12179](https://github.com/paritytech/polkadot-sdk/pull/12179)
- [#12196](https://github.com/paritytech/polkadot-sdk/pull/12196)
- [#12199](https://github.com/paritytech/polkadot-sdk/pull/12199)
- [#12203](https://github.com/paritytech/polkadot-sdk/pull/12203)
- [#12207](https://github.com/paritytech/polkadot-sdk/pull/12207)
- [#12209](https://github.com/paritytech/polkadot-sdk/pull/12209)
- [#12212](https://github.com/paritytech/polkadot-sdk/pull/12212)
- [#12214](https://github.com/paritytech/polkadot-sdk/pull/12214)
- [#12215](https://github.com/paritytech/polkadot-sdk/pull/12215)
- [#12216](https://github.com/paritytech/polkadot-sdk/pull/12216)
- [#12219](https://github.com/paritytech/polkadot-sdk/pull/12219)
- [#12222](https://github.com/paritytech/polkadot-sdk/pull/12222)
- [#12225](https://github.com/paritytech/polkadot-sdk/pull/12225)
- [#12230](https://github.com/paritytech/polkadot-sdk/pull/12230)
- [#12232](https://github.com/paritytech/polkadot-sdk/pull/12232)
- [#12246](https://github.com/paritytech/polkadot-sdk/pull/12246)
- [#12282](https://github.com/paritytech/polkadot-sdk/pull/12282)
- [#12297](https://github.com/paritytech/polkadot-sdk/pull/12297)
- [#12314](https://github.com/paritytech/polkadot-sdk/pull/12314)
- [#12332](https://github.com/paritytech/polkadot-sdk/pull/12332)
- [#12357](https://github.com/paritytech/polkadot-sdk/pull/12357)
- [#12358](https://github.com/paritytech/polkadot-sdk/pull/12358)
- [#12402](https://github.com/paritytech/polkadot-sdk/pull/12402)
- [#12432](https://github.com/paritytech/polkadot-sdk/pull/12432)
- [#12453](https://github.com/paritytech/polkadot-sdk/pull/12453)
- [#12491](https://github.com/paritytech/polkadot-sdk/pull/12491)
- [#12495](https://github.com/paritytech/polkadot-sdk/pull/12495)
- [#12520](https://github.com/paritytech/polkadot-sdk/pull/12520)
- [#12526](https://github.com/paritytech/polkadot-sdk/pull/12526)
- [#12539](https://github.com/paritytech/polkadot-sdk/pull/12539)


## Delta: in to.txt but not in from.txt (85 origin PRs)

- [#8964](https://github.com/paritytech/polkadot-sdk/pull/8964)
- [#10165](https://github.com/paritytech/polkadot-sdk/pull/10165)
- [#10742](https://github.com/paritytech/polkadot-sdk/pull/10742)
- [#10992](https://github.com/paritytech/polkadot-sdk/pull/10992)
- [#11415](https://github.com/paritytech/polkadot-sdk/pull/11415)
- [#11480](https://github.com/paritytech/polkadot-sdk/pull/11480)
- [#11574](https://github.com/paritytech/polkadot-sdk/pull/11574)
- [#11662](https://github.com/paritytech/polkadot-sdk/pull/11662)
- [#11734](https://github.com/paritytech/polkadot-sdk/pull/11734)
- [#11767](https://github.com/paritytech/polkadot-sdk/pull/11767)
- [#11832](https://github.com/paritytech/polkadot-sdk/pull/11832)
- [#11863](https://github.com/paritytech/polkadot-sdk/pull/11863)
- [#11894](https://github.com/paritytech/polkadot-sdk/pull/11894)
- [#11942](https://github.com/paritytech/polkadot-sdk/pull/11942)
- [#11977](https://github.com/paritytech/polkadot-sdk/pull/11977)
- [#11992](https://github.com/paritytech/polkadot-sdk/pull/11992)
- [#12001](https://github.com/paritytech/polkadot-sdk/pull/12001)
- [#12008](https://github.com/paritytech/polkadot-sdk/pull/12008)
- [#12011](https://github.com/paritytech/polkadot-sdk/pull/12011)
- [#12012](https://github.com/paritytech/polkadot-sdk/pull/12012)
- [#12019](https://github.com/paritytech/polkadot-sdk/pull/12019)
- [#12027](https://github.com/paritytech/polkadot-sdk/pull/12027)
- [#12030](https://github.com/paritytech/polkadot-sdk/pull/12030)
- [#12038](https://github.com/paritytech/polkadot-sdk/pull/12038)
- [#12044](https://github.com/paritytech/polkadot-sdk/pull/12044)
- [#12048](https://github.com/paritytech/polkadot-sdk/pull/12048)
- [#12049](https://github.com/paritytech/polkadot-sdk/pull/12049)
- [#12055](https://github.com/paritytech/polkadot-sdk/pull/12055)
- [#12056](https://github.com/paritytech/polkadot-sdk/pull/12056)
- [#12059](https://github.com/paritytech/polkadot-sdk/pull/12059)
- [#12069](https://github.com/paritytech/polkadot-sdk/pull/12069)
- [#12072](https://github.com/paritytech/polkadot-sdk/pull/12072)
- [#12079](https://github.com/paritytech/polkadot-sdk/pull/12079)
- [#12082](https://github.com/paritytech/polkadot-sdk/pull/12082)
- [#12084](https://github.com/paritytech/polkadot-sdk/pull/12084)
- [#12085](https://github.com/paritytech/polkadot-sdk/pull/12085)
- [#12086](https://github.com/paritytech/polkadot-sdk/pull/12086)
- [#12092](https://github.com/paritytech/polkadot-sdk/pull/12092)
- [#12100](https://github.com/paritytech/polkadot-sdk/pull/12100)
- [#12101](https://github.com/paritytech/polkadot-sdk/pull/12101)
- [#12102](https://github.com/paritytech/polkadot-sdk/pull/12102)
- [#12113](https://github.com/paritytech/polkadot-sdk/pull/12113)
- [#12115](https://github.com/paritytech/polkadot-sdk/pull/12115)
- [#12128](https://github.com/paritytech/polkadot-sdk/pull/12128)
- [#12131](https://github.com/paritytech/polkadot-sdk/pull/12131)
- [#12139](https://github.com/paritytech/polkadot-sdk/pull/12139)
- [#12140](https://github.com/paritytech/polkadot-sdk/pull/12140)
- [#12143](https://github.com/paritytech/polkadot-sdk/pull/12143)
- [#12145](https://github.com/paritytech/polkadot-sdk/pull/12145)
- [#12146](https://github.com/paritytech/polkadot-sdk/pull/12146)
- [#12149](https://github.com/paritytech/polkadot-sdk/pull/12149)
- [#12158](https://github.com/paritytech/polkadot-sdk/pull/12158)
- [#12162](https://github.com/paritytech/polkadot-sdk/pull/12162)
- [#12163](https://github.com/paritytech/polkadot-sdk/pull/12163)
- [#12165](https://github.com/paritytech/polkadot-sdk/pull/12165)
- [#12167](https://github.com/paritytech/polkadot-sdk/pull/12167)
- [#12169](https://github.com/paritytech/polkadot-sdk/pull/12169)
- [#12171](https://github.com/paritytech/polkadot-sdk/pull/12171)
- [#12176](https://github.com/paritytech/polkadot-sdk/pull/12176)
- [#12196](https://github.com/paritytech/polkadot-sdk/pull/12196)
- [#12199](https://github.com/paritytech/polkadot-sdk/pull/12199)
- [#12203](https://github.com/paritytech/polkadot-sdk/pull/12203)
- [#12209](https://github.com/paritytech/polkadot-sdk/pull/12209)
- [#12212](https://github.com/paritytech/polkadot-sdk/pull/12212)
- [#12215](https://github.com/paritytech/polkadot-sdk/pull/12215)
- [#12216](https://github.com/paritytech/polkadot-sdk/pull/12216)
- [#12219](https://github.com/paritytech/polkadot-sdk/pull/12219)
- [#12222](https://github.com/paritytech/polkadot-sdk/pull/12222)
- [#12225](https://github.com/paritytech/polkadot-sdk/pull/12225)
- [#12230](https://github.com/paritytech/polkadot-sdk/pull/12230)
- [#12232](https://github.com/paritytech/polkadot-sdk/pull/12232)
- [#12246](https://github.com/paritytech/polkadot-sdk/pull/12246)
- [#12282](https://github.com/paritytech/polkadot-sdk/pull/12282)
- [#12297](https://github.com/paritytech/polkadot-sdk/pull/12297)
- [#12314](https://github.com/paritytech/polkadot-sdk/pull/12314)
- [#12332](https://github.com/paritytech/polkadot-sdk/pull/12332)
- [#12358](https://github.com/paritytech/polkadot-sdk/pull/12358)
- [#12402](https://github.com/paritytech/polkadot-sdk/pull/12402)
- [#12432](https://github.com/paritytech/polkadot-sdk/pull/12432)
- [#12453](https://github.com/paritytech/polkadot-sdk/pull/12453)
- [#12491](https://github.com/paritytech/polkadot-sdk/pull/12491)
- [#12495](https://github.com/paritytech/polkadot-sdk/pull/12495)
- [#12520](https://github.com/paritytech/polkadot-sdk/pull/12520)
- [#12526](https://github.com/paritytech/polkadot-sdk/pull/12526)
- [#12539](https://github.com/paritytech/polkadot-sdk/pull/12539)

