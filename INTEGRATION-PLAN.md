# Draft plan — integrate Polkadot SDK `stable2606` into `polkadot-fellows/runtimes`

> **Status: DRAFT for sanity check.** Phase 1 (the MR enumeration) is done and lives in
> [`integration-log.md`](./integration-log.md). No runtime code has been changed yet.
> Please sanity-check the endpoints and the MR list before I start Phase 2.

## TL;DR

- **Endpoints (verified):** runtimes are currently on SDK **`unstable2604`** (set by
  [runtimes#1159](https://github.com/polkadot-fellows/runtimes/pull/1159), released as
  2.3.0). Target is SDK **`stable2606`** — the **final tag now exists**
  (`polkadot-stable2606` = `660acefe`, identical to `-rc4`).
- **Delta:** `unstable2604 → stable2606` = **85 real upstream PRs** to triage
  (113 raw commits; after resolving release-branch backports to their master origins and
  subtracting the 24 PRs already present in `unstable2604`).
- **Confirmed integration work already found (evidence-backed, from grepping this repo):**
  4 upstream "remove deprecated API" PRs hit code we actually use, and 3 others are
  confirmed no-ops. See the 🔴 rows in the log.
- **Method:** go MR-by-MR from the git delta — *not* from PrDocs/release notes (they miss
  things). `psvm` does the version bumps; it does **not** do semantic integration.

## Glossary / mental model

| Term | Meaning |
|---|---|
| SDK release | A tag like `polkadot-stable2606` cut from a release branch of `polkadot-sdk`. |
| `unstable26xx` | A monthly *unstable* cut; `2604` is what the fellows runtimes currently pin. |
| Backport | `[stable2606] Backport #X (#Y)` — `#Y` is the release-branch PR, `#X` is the **real** master PR. Always integrate against `#X`. |
| PrDoc | Per-PR changelog fragment in `polkadot-sdk`. Useful but **incomplete** — never the source of truth. |
| `psvm` | Parity SDK Version Manager — rewrites `Cargo.toml` dep versions to the set for a given release. Version bumps only. |
| Origin PR | The master PR number a change first landed as (after backport resolution). The unit of triage. |

## How the endpoints & delta were derived (reproducible)

```bash
# In ./polkadot-sdk (a full clone of paritytech/polkadot-sdk):
git fetch --no-tags origin tag polkadot-stable2606          # final tag = 660acefe (== -rc4)
FROM=polkadot-unstable2604-rc5 ; TO=polkadot-stable2606
BASE=$(git merge-base $FROM $TO)

# Resolve each subject to its ORIGIN master PR (backports -> the #X they carry),
# then take (stable2606 origins) MINUS (unstable2604 origins):
#   -> 85 PRs. See scripts/... reproduction in integration-log.md header.
```

**Invariant that must hold:** the integration set = *origin* PRs in `stable2606` and not in
`unstable2604`. Resolving backports to origins is essential — comparing raw
`[stable2606] Backport #Y` numbers against `[unstable2604] Backport #Y'` would compare
release-branch PR numbers that never overlap, silently inflating the delta.
(Footgun hit during derivation: `comm` on numerically-sorted files gives wrong answers —
it needs lexical sort or `grep -vxF`.)

## Workflow

```mermaid
flowchart TD
  P0["Phase 0 · Confirm endpoints + psvm bump"] --> P1
  P1["Phase 1 · Enumerate 85 origin PRs → log"] --> SC{"Sanity check\n(lead)"}
  SC -->|approved| P2
  SC -->|adjust| P1
  P2["Phase 2 · Per-PR diff review + integrate\n(🔴 first, then 🟡, skip 🟢)"] --> P3
  P3["Phase 3 · Build · try-runtime · tests · weights"] --> PR["Open runtimes PR\n(template: #1159)"]
  P2 -->|needs domain owner| EXP["🔵 ping expert, log owner"] --> P2
```

## Phases

### Phase 0 — Endpoints & dependency bump ✅ *(done)*
1. **`psvm` installed** (`cargo install psvm`). Learned: `psvm --list` carries **stable
   releases only** — there is *no* `unstable2604` entry, so psvm cannot validate the FROM
   baseline. The FROM endpoint therefore rests on CHANGELOG + PR #1159 (the authoritative
   source regardless). Open question #1 is resolved this way.
2. **Bump applied:** `psvm -v polkadot-stable2606` rewrote **187 dep versions** in the root
   `Cargo.toml`. Full diff saved to [`psvm-stable2606.diff`](./psvm-stable2606.diff). Local
   path-deps (`pallet-rc-migrator`, `pallet-ah-ops`) correctly left untouched. `psvm -c`
   beforehand confirmed the tree did **not** already match stable2606.
   - Anchors: `frame-support/system/executive` 47→48, `sp-core` 41→43, `sp-io` 46→48,
     `polkadot-runtime-common` 28→29, `cumulus-pallet-xcmp-queue` 0.29→0.30,
     `pallet-staking-async` 0.13→0.14, `pallet-nomination-pools` 46→47, `pallet-revive`
     0.18→0.19 — each maps to a flagged PR in the log.
   - ⚠️ **Footgun / calibration:** ~all crates got a uniform **+1 major** bump. That's the
     SDK's per-release convention, **not** a per-crate breaking-change signal — the version
     delta does *not* tell you what needs integrating. Only the MR-by-MR diff review (the
     log) discriminates. Don't let the big major-bump diff lull you into "just bump and
     compile."
   - State: `Cargo.toml` is modified in the working tree (still on `main`). It will **not
     compile** until Phase 2. Phase 2 should start by cutting an integration branch.

### Phase 1 — Enumerate MRs → log ✅ *(done; awaiting sanity check)*
- Output: [`integration-log.md`](./integration-log.md), 85 rows, each classified
  `needs-integration` / `needs-review` / `no-op` / `needs-expert-input`, with the *why*
  and (where checked) grep evidence from this repo.
- **Checkpoint: send this list to the lead before Phase 2.**

### Phase 2 — Per-PR integration *(the bulk of the work)*
- Order: 🔴 confirmed integration → 🟡 review (diff-read each) → 🔵 expert-owned → skip 🟢.
- For each PR: open the **full master diff**, decide what the runtimes need, implement,
  and update the row's status + owner in the log. Dependencies/migrations first
  (e.g. `xcmp-queue` storage change #12176 before things that touch queues).

### Phase 3 — Verify
- `cargo build` all runtimes → `try-runtime` migration dry-run → integration tests →
  regenerate weights → runtime WASM size check (the guard added in
  [#1177](https://github.com/polkadot-fellows/runtimes/pull/1177)).
- Open the PR using [#1159](https://github.com/polkadot-fellows/runtimes/pull/1159) as the
  template for structure and CHANGELOG style.

## Failure modes / footguns
- **Trusting PrDocs/release notes.** They miss changes; the git delta is source of truth.
- **Not resolving backports.** Integrating against the release-branch PR number instead of
  the master origin loses the real diff.
- **Silent deprecation removals.** "Remove deprecated X" PRs only bite if we use `X` — must
  grep this repo per symbol (done for 6; see log). A miss here = a build break at Phase 2.
- **Westend-only noise.** Many PRs touch `westend-asset-hub`/Westend RC only — not fellows
  runtimes — but the *pattern* (e.g. staking-async/nomination-pools bench wiring) often
  applies to PAH/KAH. Marked, not blindly dropped.

## Open questions (need your confirmation)
1. **Exact FROM cut.** I used `unstable2604-rc5` as the baseline. Do the runtimes pin the
   final `unstable2604` crate set, or an earlier rc? (Affects whether a handful of late
   `unstable2604` backports should be in-scope.)
2. **Final vs rc tag.** Target the final `polkadot-stable2606` (`660acefe`, == `-rc4`) —
   confirm you don't want an even-later point release.
3. **Node scope.** Fellows ships *runtimes*, not nodes. I've marked client/networking-only
   PRs (litep2p, paritydb, statement-store, etc.) as `no-op` for runtime integration —
   confirm that's the right scope.
4. **`psvm` install** — OK to install it locally for Phase 0?
