# stable2606 integration — journey, decisions & findings

> A **chronological record** of *this* integration: what we did, what we found, what we
> decided and why. Distinct from its siblings: [`SDK-INTEGRATION-GUIDE.md`](./SDK-INTEGRATION-GUIDE.md)
> is the timeless how-to; [`integration-log.md`](./integration-log.md) is the PR audit;
> [`PR-DESCRIPTION.md`](./PR-DESCRIPTION.md) is the draft PR body. **This file is the logbook** —
> append to the ledger (§5) as each PR is integrated.

## TL;DR

Moving the Fellows runtimes from SDK `unstable2604` → `stable2606`. 85 upstream PRs to
triage; integrating **one-by-one**. Two done so far (#12176 xcmp-queue migration, #12149
`frame_support::error` fix). The journey's biggest lessons: **grep over-reports** (3 of 4
"we-use-this" deprecations were false positives), **merged ≠ live** (needs backport + point
release), and our method is Oliver's #1159 method — so we aligned our artifacts to his format.

## 1. The journey so far

```mermaid
flowchart TD
  S0["Prompt improved →<br/>plan drafted"] --> S1["Phase 0: endpoints confirmed<br/>(unstable2604 → stable2606)"]
  S1 --> S2["psvm installed +<br/>187-crate bump committed"]
  S2 --> S3["Phase 1: 85-PR delta<br/>enumerated + classified"]
  S3 --> S4["Phase 2 kickoff:<br/>#12149 + #12176 integrated"]
  S4 --> S5["Strategy aligned to<br/>Oliver's #1159 format"]
  S5 --> S6["Integrating one-by-one<br/>(22 review items remain)"]
  S6 -.-> S7["Phase 3: build · try-runtime ·<br/>tests · weights"]
  S3 --> D{"Findings that<br/>changed course"}
  D -.-> F1["grep over-reports:<br/>3 of 4 'deprecations' were no-ops"]
  D -.-> F2["merged ≠ live:<br/>needs backport + point release"]
```

## 2. Chronological log

| # | What we did | Outcome / artifact |
|---|---|---|
| 1 | Rewrote `Prompt.md` into a structured task spec; drafted the phased plan | `INTEGRATION-PLAN.md` |
| 2 | **Phase 0** — confirmed endpoints: FROM `unstable2604` (CHANGELOG/PR #1159), TO `polkadot-stable2606` (`660acefe`, == rc4) | endpoints locked |
| 3 | Fetched final `stable2606` tag (local clone only had `rc1`) | tag present |
| 4 | **Phase 1** — enumerated the delta: 113 raw commits → resolve backports to master origins → subtract the 24 already in `unstable2604` → **85 PRs** | `integration-log.md` |
| 5 | Classified all 85 (🔴/🟡/🟢) with repo-grep evidence | log populated |
| 6 | Installed `psvm`; ran `psvm -v polkadot-stable2606` → **187 crates** bumped in `Cargo.toml` | committed `c055591a`; diff in `psvm-stable2606.diff` |
| 7 | **Phase 2 kickoff** — diff-reviewed the 4 "confirmed" deprecation removals | 1 real (#12149), **3 no-ops** |
| 8 | Fixed #12149 (`frame_support::error::BadOrigin` → `sp_runtime::traits::BadOrigin`) | commit `2f4ecd8` |
| 9 | Integrated #12176 (xcmp-queue `v6→v7`) into all **10** XcmpQueue runtimes | commit `97c4944` |
| 10 | Investigated the user's own PRs (#12409 / backports #12627-#12629) | not in stable2606; see ADR-6 |
| 11 | Compared our strategy vs Oliver's #1159; aligned commit convention + PR format | this doc + `PR-DESCRIPTION.md` |
| 12 | Diff-reviewed the whole 🔴/🟡 set one-by-one; integrated #10742 (candidate-descriptor-v3, 12 runtimes); everything else confirmed no-op for runtime code | commit `eb5fb42`; log Phase-2 table |
| 13 | **Phase 3 start** — `cargo check -p asset-hub-polkadot-runtime` (SKIP_WASM_BUILD). Caught #12158 (`sp_core::blake2_256`) missed by triage; fixed → `sp_io::hashing::blake2_256`. PAH now compiles green. | commit `2da147e` |
| 14 | `cargo check` all remaining runtimes: **12 of 13 green** (both relays + all system parachains). `encointer-kusama-runtime` **blocked** on external `encointer-*` crate version skew (not a code fix). | log + journal §4/§6 |
| 15 | **Disabled encointer** (comment out members/deps + chain-spec-generator + kusama-system network), mirroring Oliver's #1159 `disable encointer`. `chain-spec-generator` compiles green. | commit `ca00950`; lock `93beb6b` |
| 16 | **Full PAH WASM build** (`cargo build`, no_std): first run failed on `pallet-remote-proxy` codec derives; re-run after `Cargo.lock` settled **succeeds** — transient codec version skew, not a code bug. **PAH WASM ✅ (17 MB artifact).** | no code change |
| 17 | **WASM-built all remaining runtimes**: 13/13 (all except disabled encointer) produce WASM, 0 errors. | — |
| 18 | **try-runtime migration dry-run vs real PAH state**: single-block migrations (incl. xcmp v7 #12176) pass PreAndPost + idempotency; weight safe. MBM phase blocked by parachain `set_validation_data` inherent (try-runtime limitation). See §4b. | — |

## 3. Decisions (ADR-style)

### ADR-1 — Enumerate from git history, not PrDocs
**Context:** need the authoritative list of what changed between releases.
**Options:** (a) SDK release notes / PrDocs; (b) reconstruct from git commits.
**Decision:** (b). PrDocs are per-PR and routinely incomplete.
**Consequence:** more upfront work, but nothing slips through. This is the lead's core rule.

### ADR-2 — Resolve backports to master origins; use `grep -vxF`, not `comm`
**Context:** both release branches cherry-pick from master, so raw `(#N)` numbers mix
throwaway backport PRs with real master PRs.
**Decision:** map `[relX] Backport #ORIG (#BP)` → `#ORIG`, then set-difference the two
release sets.
**Consequence:** correct 85-PR delta. **Footgun hit:** `comm` on numerically-sorted files
gives silently-wrong output (it needs lexical sort) — switched to `grep -vxF -f`.

### ADR-3 — Treat `grep` as a candidate-finder, confirm via the import/diff
**Context:** triage grepped the repo per removed symbol.
**Decision:** never classify from a substring match; confirm the actual `use` path against
what the PR removed.
**Consequence:** caught **3 false positives** (§4). Saved us from "fixing" no-ops and,
worse, trusting the grep the other way.

### ADR-4 — `psvm` is the version bump only; the MR log is the change list
**Context:** psvm bumped ~all crates by one major.
**Decision:** treat the uniform major bump as SDK convention, not a per-crate signal.
**Consequence:** we scope integration from the MR log + diffs, not from the version diff.

### ADR-5 — Adopt Oliver's #1159 execution format
**Context:** our method *is* Oliver's (from his tips); #1159 shows his artifacts.
**Decision:** one commit per upstream PR (message = the SDK PR URL); subsystem-grouped PR
checklist tagging the **upstream author**; keep our full-delta audit as the backing doc;
weights in a separate PR.
**Consequence:** git history maps 1:1 to upstream PRs; reviewers track status in the PR;
work routes to the right humans.

### ADR-6 — For our own upstream PRs, chase the point release, not the master merge
**Context:** user's #12409 (`increase_value`) is merged to master but not in stable2606.
**Decision:** to ship it, get the **stable2606 backport (#12629)** merged **and** a
`stable2606-1` point release published; then bump. The `unstable2604` backport (#12628) is a
dead end — that line gets no point releases.
**Consequence:** documented as a release-coordination dependency, not a code item.

## 4. Findings & insights

- **Third-party pallets lag the SDK (encointer blocker).** `cargo check` across all runtimes:
  **11 of 12 parachains + both relays compile green; `encointer-kusama-runtime` fails with
  ~2329 errors.** Cause: the `encointer-*` / `pallet-encointer-*` crates are **external**
  (crates.io `~22.x`, not in polkadot-sdk), so `psvm` didn't touch them — they're still built
  against the old SDK, and after the bump every FRAME trait mismatches (`Callable`, `Inspect`,
  etc.). **Not fixable by editing runtime code.** Resolution = the encointer maintainers publish
  stable2606-compatible `encointer-*` releases, then we bump those versions; meanwhile use
  Oliver's **disable-encointer → integrate rest → re-enable** tactic (same as #1159's
  "Update encointer deps… re-enable encointer #1162"). Owner: @clangenb.
  📚 *A dependency the SDK doesn't own moves on its own clock — it will gate the integration
  until its maintainer ships a compatible release. Isolate it so it doesn't block everything else.*
- **`cargo check` (std) is NOT enough — do a real WASM build; AND let the lockfile settle first.**
  PAH passed `cargo check` (std). The *first* full `cargo build` (WASM/no_std) failed on
  `pallet-remote-proxy` — `Call`/`Error` codec derives "not satisfied". I hypothesised a
  frame-support 48 regression (`DecodeWithMemTracking`). **That hypothesis was wrong.** Re-running
  the WASM build after the `Cargo.lock` had stabilised (committed as `93beb6b`) **succeeds with
  zero code changes** — the PAH wasm artifact builds clean. Root cause: a **transient
  `parity-scale-codec` version skew** in the freshly psvm-bumped, not-yet-settled lockfile
  (a codec-version skew is exactly what makes derived `Encode`/`Decode` impls appear "absent").
  📚 *Two lessons: (1) always WASM-build before calling a runtime green — std `check` misses
  no_std issues; (2) after a big dependency bump, let `cargo` fully resolve/settle the lockfile
  and re-run before concluding a wasm failure is a code bug. Verify the fix with the artifact,
  not the hypothesis.*
- **The build is the backstop; grep under-reports too.** After triage marked #12158 a no-op,
  `cargo check` on PAH failed: `unresolved import sp_core::blake2_256`. The removal PR was
  #12158 ("remove `sp_core` hashing re-export") — I'd grepped `sp_core::hashing` and found
  nothing, but the real usage was the sibling re-export `sp_core::blake2_256`. Fixed to
  `sp_io::hashing::blake2_256`. 📚 *Triage narrows the search; the compiler is the only
  complete check. Always build before believing the no-op list.* (Mirror of the grep
  *over*-report lesson — grep errs in both directions.)
- **"Behavioral change in a pallet" ≠ "runtime integration needed" (the biggest time-saver).**
  Diff-reviewing the whole 🔴/🟡 set, the fast filter is: *does the PR touch a **runtime file**
  (`Config` impl, a public API the runtime calls, a storage migration, or the runtime's own
  tests)?* If it only touches pallet/client/primitive internals, the runtime picks it up via
  the crate bump — **no-op**. Of ~30 reviewed, only **2** needed runtime code: a required
  `Config` type (#10742) and a storage migration (#12176). Everything else rode the bump.
  📚 *Triage by "does a runtime file change upstream?", not by "does this sound important?"*
- **grep over-reports (the headline lesson).** `CreditToStakingPot` matched `ToStakingPot`;
  `Currency::NegativeImbalance` and `parachains_common`'s copy matched the removed
  `polkadot_runtime_common::NegativeImbalance`; encointer's *own* `AssetsToBlockAuthor`
  matched the removed one. 3 of 4 "confirmed" 🔴 deprecations were **no-ops**. Only #12149
  was real. 📚 *A substring is a candidate; the `use` path is the proof.*
- **PrDocs under-report, grep over-reports** — the truth is the diff, read both ways.
- **merged ≠ in a release.** Runtimes pin crates.io *versions*; a change ships only once
  backported to the release branch **and** published. (Full model in the guide, §3/§8.)
- **`unstable` lines get no maintenance releases** — only `-rc` tags. Stable lines get
  point releases. This killed the "backport to unstable2604 for speed" idea.
- **In-repo crate versions ≠ published versions** (SDK `frame-support` = 28.0.0 in-tree vs
  47→48 published) — which is *why* `psvm`'s mapping table is needed.
- **Migrations are the sharp edge.** A `STORAGE_VERSION` bump + new `migration/vN.rs` = wire
  it into every runtime running the pallet; order after the previous version's migration so
  `VersionedMigration` chains cleanly.
- **Two independent methods agreed:** the psvm version deltas (xcmp 0.29→0.30, staking-async
  0.13→0.14, etc.) mapped onto exactly the PRs the git-delta flagged — a good cross-check.

## 4b. Phase-3 verification results

- **All 13 runtimes build to WASM** (`cargo build`, no_std) — 0 errors. encointer excluded (disabled).
- **try-runtime migration dry-run (PAH, real Polkadot Asset Hub state):**
  - ✅ **Single-block migrations pass** — ran with `PreAndPost` checks **and** an idempotency
    re-run; weight safe (PoV 4.0 KiB, ref_time 0.21% of max). This exercises our
    **xcmp v6→v7 (#12176)** `pre_upgrade → migrate → post_upgrade` on real state.
  - ⚠️ **MBM phase not dry-runnable via try-runtime for a parachain** — `on-runtime-upgrade`
    drives multi-block migrations by producing empty blocks, but a parachain block requires the
    `cumulus_pallet_parachain_system::set_validation_data` inherent, which try-runtime's generic
    block builder doesn't inject → `finalize_block` panics. Affects only the *pre-existing* MBMs
    (foreign-assets reserves, precompile mappings), not our changes. Known tooling limitation.
- **Tests (dev profile), directly-affected packages — ✅ all pass:**
  `collectives-polkadot-integration-tests` 16 passed (incl. `fellowship::signed_account_cannot_schedule`
  + `architects_scheduled_root_call_fails_on_dispatch` — exercise the #12149 `BadOrigin` fix in a
  full emulated network); `pallet-ah-ops` 5 passed (covers the #12158 `blake2_256` change);
  `pallet-remote-proxy` 6 passed.
- **Tests — per-runtime suites, all 13 runtimes — ✅ 355 passed, 0 failed** (dev profile).
  Total across both batches: **382 tests, 0 failures.** (Remaining, not yet run: the other
  emulated integration crates — asset hubs, bridge hubs, coretime, people, governance — each
  spins a full emulated network; heavy, deferrable to CI.)
  - 📚 **try-runtime gotchas learned:** (1) `--blocktime` must equal the **Aura `SlotDuration`**
    (PAH = `24_000`), *not* the block interval (`MILLISECS_PER_BLOCK = 6_000`; 4 blocks/slot) —
    a mismatch trips `pallet_aura::on_timestamp_set`. (2) A **scoped snapshot** must include the
    authoring pallets (Aura/Session/CollatorSelection/Authorship/Timestamp) or post-migration
    block production divides by zero on an empty authority set. (3) Public RPCs rate-limit full
    state scrapes — scope with `--pallet` for migration dry-runs.

## 4c. No-op re-verification (compile-invisible risks)

A green `cargo build` + tests catches *required* changes (missing Config, changed signatures —
how #12158/#10742 surfaced) but is **blind** to two things a "no-op" PR could still require:
an **unwired storage migration** and an **unset *defaulted* Config item**. So all 85 PRs were
re-scanned at the diff level:
- Storage migration / `STORAGE_VERSION` bump → only **#12176** (fellows-relevant, wired);
  #12092's migration is Westend-only (`pallet-accumulate-and-forward`, not a fellows dep).
- New Config associated type → only **#10742** (integrated).
- New/changed runtime API → **#10742** (handled) + **#11662** `HopApi` (node-level HOP service,
  no runtime impls it — no-op).
📚 *Trust the build for what it can prove; hand-verify the two things it can't (migrations,
defaulted config). Everything else the compiler+tests already guarantee.*

## 4d. FROM-endpoint verification (which unstable2604 rc?)

Oliver flagged the runtimes might be on `unstable2604` rc2/rc3, not rc5 — which would mean
PRs merged into unstable2604 *after* their rc (but in stable2606) were wrongly subtracted.
**Verified they're on rc4/rc5, not rc2/rc3** (commit-level proof chain):
1. Runtimes' committed `Cargo.lock` (pre-psvm) pins `pallet-beefy-mmr = 49.0.1` — authoritative.
2. Version `49.0.1` was created by one commit, `1284936bc9c` ("Post crates release activities
   for unstable2604", #12265), bumping `49.0.0 → 49.0.1`.
3. `git tag --points-at 1284936bc9c` → **`polkadot-unstable2604-rc4`** — that commit *is* the rc4
   tag, so `49.0.1` first exists at rc4; rc2/rc3 carry `49.0.0`.
4. Immutable crates.io versions ⇒ the pin can only come from rc4 (or rc5, version-identical).
   **rc2/rc3 ruled out.**
- rc4→rc5 = one commit, no version changes: PR **#12357** (`statement-store` logging) —
  node/client only, **no runtime relevance**. So the rc4-vs-rc5 ambiguity is moot.
- **Reconciles the rc2/rc3 recollection:** integration PR #1159 landed on `beefy-mmr 49.0.0`
  (rc2/rc3); release PR #1195 ("Release 2.3.0") then bumped 27 SDK deps to `49.0.1` (rc4). The
  rc2/rc3 memory is of #1159 — #1195 moved `main` forward to rc4. Both are right; different PRs.
📚 *Pin the FROM endpoint with a crate-version fingerprint, not memory. A crate that bumped a
patch version between rcs (here `49.0.0`→`49.0.1`) is the discriminator; immutable crates.io
versions make it airtight.*

## 5. Per-PR integration ledger (append as we go)

| PR | Owner | What we did | Commit | Status |
|---|---|---|---|---|
| [#12176](https://github.com/paritytech/polkadot-sdk/pull/12176) | @bkchr | xcmp-queue `v6→v7`: added `MigrateV6ToV7<Runtime>` after `MigrateV5ToV6` in the `Unreleased` tuple of all 10 XcmpQueue runtimes (`VersionedMigration` chains 5→6→7) | `97c4944` | ✅ done |
| [#12149](https://github.com/paritytech/polkadot-sdk/pull/12149) | @Kanasjnr | `frame_support::error` module removed → `frame_support::error::BadOrigin` swapped to `sp_runtime::traits::BadOrigin` in collectives `fellowship.rs` | `2f4ecd8` | ✅ done |
| [#12131](https://github.com/paritytech/polkadot-sdk/pull/12131) | @Kanasjnr | verified no-op — local `CreditToStakingPot`, not the removed symbol | — | ✅ no-op |
| [#12145](https://github.com/paritytech/polkadot-sdk/pull/12145) | @Kanasjnr | verified no-op — different `NegativeImbalance` symbols | — | ✅ no-op |
| [#12209](https://github.com/paritytech/polkadot-sdk/pull/12209) | @Kanasjnr | verified no-op — encointer's own local struct | — | ✅ no-op |
| [#10742](https://github.com/paritytech/polkadot-sdk/pull/10742) | @eskimor | candidate-descriptor-v3: added **required** `Config::SchedulingSignatureVerifier = ()` + `RelayParentOffsetApi` v2 method `max_claim_queue_offset()` to all **12** parachain runtimes. `()` gives `V3_SCHEDULING_ENABLED=false` (v3 stays off). `SchedulingV3EnabledApi` deferred (optional; node degrades gracefully). ⚠️ consensus-adjacent — flag @eskimor for review. | `eb5fb42` | ✅ done |
| #12113 | @bkchr | no-op — Aura change is in the cumulus collator (node), not runtime | — | ✅ no-op |
| #12100 | @sigurpol | no-op — fellows already use `div_ceil`; PR aligned Westend to us | — | ✅ no-op |
| #12199 / #12297 / #12203 | — | no-op — pallet-internal (staking-async / nom-pools / referenda) | — | ✅ no-op |
| #12027 | @georgepisaltu | no-op — PGAS Revive call-filter is Westend-only; fellows have none | — | ✅ no-op |
| #11662 / #11767 / #12059 | — | no-op — umbrella-crate only; fellows don't use `polkadot-sdk-frame` | — | ✅ no-op |
| revive/precompiles/beefy/framework batch | — | no-op — pallet/node/framework internal (see integration-log.md Phase 2 table) | — | ✅ no-op |
| [#12158](https://github.com/paritytech/polkadot-sdk/pull/12158) | @Kanasjnr | **was mis-triaged no-op**; PAH build failed on `sp_core::blake2_256` in `pallets/ah-ops`. Fixed → `sp_io::hashing::blake2_256` | `2da147e` | ✅ done |

> **Scope note for #10742:** integrated the compile-**required** surface only (a partial
> integration is intentional and documented). The optional `SchedulingV3EnabledApi` is
> deferred because v3 scheduling is disabled (`()`), so a collator that can't find the API
> falls back to the same disabled behavior. Revisit if node/collator testing needs it.

## 6. Open questions / risks

1. Exact FROM cut — used `unstable2604-rc5`; confirm the runtimes pinned the final crate set.
2. Commits are currently **unsigned** (GPG pinentry unavailable in this environment) — re-sign
   before pushing (`git rebase --exec 'git commit --amend --no-edit -S' c055591a^`).
3. `#12145` (`NegativeImbalance`) no-op verdict assumes the 3 usages are the *other* symbol —
   spot-confirm on final review.
4. 22 🟡 review PRs remain; each needs a diff read before its verdict is final.
5. `#12409` (`increase_value`) needs #12629 merged + a `stable2606-1` publish to ride along.
6. **encointer BLOCKED on external deps** — `encointer-*` crates (`~22.x`) need a
   stable2606-compatible release before `encointer-kusama-runtime` can compile. Ping @clangenb;
   consider temporarily disabling encointer to unblock the rest (Oliver's #1159 tactic).
7. Builds so far are `cargo check` with `SKIP_WASM_BUILD=1` (std only). Full `cargo build`
   (WASM/no_std) + `try-runtime` + tests still pending before the runtime PR.
8. ~~`pallet-remote-proxy` WASM build blocked~~ **RESOLVED** — was a transient lockfile codec
   skew, not a code bug. PAH WASM builds clean after `Cargo.lock` settled (`93beb6b`). No code
   change. (Remaining: WASM-build the other 11 runtimes to confirm they're green too.)
