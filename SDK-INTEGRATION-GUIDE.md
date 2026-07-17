# A beginner's guide to integrating a Polkadot SDK release into the Fellows runtimes

> Written for someone doing this for the **first time**. It teaches the *why* behind each
> step, not just the commands. Worked examples are all real, taken from the in-progress
> `stable2606` integration. Companion files:
> [`INTEGRATION-PLAN.md`](./INTEGRATION-PLAN.md) (the plan for *this* run),
> [`integration-log.md`](./integration-log.md) (the MR list),
> [`psvm-stable2606.diff`](./psvm-stable2606.diff) (the dependency bump).

---

## TL;DR

You are moving the Fellows runtimes from one Polkadot SDK release to a newer one. The job
is **not** "bump version numbers and fix compile errors." It's: **find every upstream change
between the two releases, decide which ones require work in *this* repo, and apply exactly
those** — because the upstream per-PR changelogs ("PrDocs") routinely miss things, and a
missed breaking change becomes a broken runtime.

The five moving parts:

1. **Two endpoints** — the release you're on (FROM) and the one you're going to (TARGET).
2. **A merge-request list** — every SDK PR merged between them, classified.
3. **`psvm`** — a tool that rewrites dependency *versions*. It does the mechanical bump and
   nothing more.
4. **Per-PR diff review** — the real work: read each PR's diff, decide what this repo needs.
5. **Verify** — build, run migrations in a dry-run, test, regenerate weights.

The single most important mental model, which confuses everyone at first, is **how a code
change travels from a contributor to a live chain** — through *release branches*,
*backports*, and *crates.io publishes*. Get that right (section 3) and the rest follows.

---

## 1. Glossary — learn these eight words first

| Term | What it really means |
|---|---|
| **Polkadot SDK** | The upstream monorepo (`paritytech/polkadot-sdk`) with all the `frame-*`, `sp-*`, `pallet-*`, `cumulus-*` crates the runtimes are built from. |
| **Runtime** | The on-chain logic (compiled to WASM) for one chain — e.g. `asset-hub-polkadot`. This repo (`polkadot-fellows/runtimes`) holds them. |
| **SDK release** | A named, tagged snapshot of the SDK, e.g. `polkadot-stable2606`. Cut from a **release branch**, then published to crates.io. |
| **`stable` vs `unstable`** | `stableYYMM` = a maintained release (gets bugfix "point releases"). `unstableYYMM` = an interim dev cut (no maintenance releases — see the footgun in §7). |
| **Release branch** | A branch like `stable2606` forked off `master` at a moment in time. Fixes land on `master` first, then get **backported** onto the release branch. |
| **Backport** | Copying a `master` PR onto a release branch. Appears as a PR titled `[stable2606] Backport #12409`. The number in brackets/subject is the *original* master PR. |
| **PrDoc** | A per-PR changelog fragment in `polkadot-sdk/prdoc/`. Useful, but **incomplete** — never the source of truth for what changed. |
| **`psvm`** | *Polkadot SDK Version Manager.* Rewrites the dependency version strings in `Cargo.toml` to the correct set for a target release. Version bumps only. |

📚 **Mental-model heuristic:** the runtimes depend on the SDK **by crates.io version number**
(e.g. `frame-support = "48.0.0"`), *not* by git commit. So the only changes that can reach
a runtime are ones that have been **published to crates.io** as part of a release. Hold onto
this — it explains section 7 entirely.

---

## 2. What "integrating a release" actually means

An SDK release changes hundreds of crates. Most changes are invisible to a runtime (node
networking, CI, a pallet you don't use). A few are not:

- A **breaking API change** — a type renamed, a trait bound added, a deprecated item removed.
  If your runtime uses it, it won't compile until you migrate.
- A **storage migration** — the on-chain data layout changed, and your runtime must run a
  migration on upgrade or it will read garbage.
- A **behavioral change** — same API, different semantics; you need to know it happened.

Your task is to find *those* needles in the haystack of ~85 PRs (this release) and handle
them. That's it. Everything else is bookkeeping around this core.

> **Invariant to hold in your head:** *every* breaking change between the two releases is
> either (a) handled in this repo, or (b) consciously confirmed to not apply. There is no
> third "probably fine" category — that's how runtimes break in production.

---

## 3. The big picture: how a change reaches a live chain

This is the diagram to internalize. A change does **not** go contributor → chain directly.
It flows through a release branch and crates.io:

```mermaid
flowchart LR
  subgraph SDK["polkadot-sdk repo"]
    M["master branch"] -->|"monthly cut"| RB["release branch<br/>(stable2606)"]
    M -.->|"backport PR"| RB
    RB -->|"tag + publish"| CR[("crates.io<br/>frame-*, pallet-*, ...")]
  end
  CR -->|"version pin in Cargo.toml<br/>(psvm sets these)"| RT["fellows runtimes repo"]
  RT -->|"fellowship release"| REL["runtime WASM"]
  REL -->|"governance referendum"| CHAIN["live chain"]
```

Read it left to right: work merges to `master` → gets backported onto a release branch →
the branch is tagged and **published to crates.io** → the runtimes repo pins those crate
versions → the fellowship cuts a runtime release → governance enacts it on-chain.

The consequence that surprises everyone: **a PR merged to `master` is not "in" a release**
until it's been backported to that release's branch *and* that branch has published a crate
version containing it. (Section 7 walks a real example.)

---

## 4. The end-to-end process

```mermaid
flowchart TD
  A["Pick TARGET SDK release<br/>(e.g. stable2606)"] --> B["Find the FROM release<br/>the runtimes currently pin"]
  B --> C["Enumerate every PR merged<br/>between FROM and TARGET"]
  C --> D["Classify each PR:<br/>needs-integration / no-op / expert"]
  D --> SC{"Lead sanity-checks<br/>the MR list"}
  SC -->|approved| E["psvm: bump dependency<br/>versions in Cargo.toml"]
  E --> F["Per PR: read the diff,<br/>apply runtime changes"]
  F --> G["Build + try-runtime +<br/>tests + regenerate weights"]
  G --> H["Open the runtimes PR"]
  H --> I["Fellowship review +<br/>governance enactment = LIVE"]
  SC -->|adjust| C
```

The rest of the doc walks each phase with the real commands.

---

## 5. Phase 0 — Endpoints & the `psvm` bump

### 5.1 Find the two endpoints

You cannot list "what changed" without knowing *from what* and *to what*.

- **TARGET** is given (here: `stable2606`). Find its exact commit:
  `git -C polkadot-sdk ls-remote --tags origin | grep stable2606`.
- **FROM** is whatever the runtimes currently pin. **Do not guess from version numbers** —
  the in-repo crate versions don't map cleanly to a release name. Instead read the evidence:
  `CHANGELOG.md` and the last integration PR. For this repo, the CHANGELOG said *"Update all
  runtimes to polkadot-sdk unstable2604"* (PR #1159) — so **FROM = `unstable2604`**.

📚 **Heuristic:** endpoints come from *documented facts* (CHANGELOG, the last integration
PR), not from eyeballing `Cargo.toml`. The version strings lie — see §5.3.

### 5.2 What `psvm` does (and doesn't)

```bash
cargo install psvm                       # one-time
psvm --list                              # show releases psvm knows
psvm -c -v polkadot-stable2606           # CHECK only: are we already on it? (no writes)
psvm -v polkadot-stable2606              # DO IT: rewrite versions in Cargo.toml
```

That last command rewrote **187 dependency lines** here. It leaves local `path = ...` deps
alone. **That's all it does** — it will *not* fix a single line of Rust. After `psvm`, the
workspace will *not* compile until you've done the Phase 2 semantic work. That's expected;
don't panic at the wall of errors.

### 5.3 Two real gotchas from this run

- **`psvm` only knows *stable* releases.** `unstable2604` isn't in its list, so it can't
  validate your FROM endpoint. That's fine — you confirmed FROM from the CHANGELOG anyway.
- **In-repo versions ≠ published versions.** Inside the SDK monorepo, `frame-support`'s
  `Cargo.toml` says `28.0.0`, but the *published* crate the runtimes pin is `47.0.0`. These
  are different numbering schemes. This is *why* you need `psvm`'s mapping table rather than
  reading versions out of the SDK source.

📚 **Calibration:** after `psvm`, almost every crate jumps one major version (e.g.
`frame-support 47 → 48`). That's the SDK's uniform per-release convention — it is **not** a
signal that each crate has a breaking change. The version diff tells you the bump is
complete; it tells you **nothing** about what needs integrating. Only the per-PR review does.

---

## 6. Phase 1 — Build the merge-request list

This is the heart of the method your lead insists on: **go PR-by-PR from git history, not
from the release notes.** PrDocs miss things; the git history doesn't.

### 6.1 The naive approach and why it's wrong

You might try `git log FROM..TARGET` and grab every `(#1234)`. But both `unstable2604` and
`stable2606` are **release branches that each cherry-pick from master**. So the log is full
of `[stable2606] Backport #12526 (#12527)` lines, where:

- `#12527` = the backport PR *on the release branch* (a throwaway number), and
- `#12526` = the **real** `master` PR you actually care about.

If you compare the throwaway numbers, nothing lines up and your list is garbage.

### 6.2 The correct recipe (resolve backports → master origins, then subtract)

```bash
cd polkadot-sdk
git fetch --no-tags origin tag polkadot-stable2606
FROM=polkadot-unstable2604-rc5 ; TO=polkadot-stable2606 ; BASE=$(git merge-base $FROM $TO)

# For each commit subject, emit the ORIGIN master PR number:
#   - "[relX] Backport #ORIG (#BP)"  -> ORIG
#   - "Some title (#N)"              -> N
resolve(){ git log --format='%s' "$1" | while read -r s; do
  if echo "$s" | grep -qE '^\[(un)?stable[0-9]+\] Backport #[0-9]+'; then
    echo "$s" | grep -oE 'Backport #[0-9]+' | grep -oE '[0-9]+';
  else echo "$s" | grep -oE '\(#[0-9]+\)$' | grep -oE '[0-9]+'; fi
 done | grep -E '^[0-9]+$' | sort -un; }

resolve "$BASE..$TO"  > to.txt      # 109 origin PRs in stable2606
resolve "$BASE..$FROM" > from.txt   #  29 origin PRs already in unstable2604
grep -vxF -f from.txt to.txt | sort -n   # -> the 85 PRs you must triage
```

The final set difference is your list. Here it was **85 PRs** (out of 113 raw commits).

📚 **Footgun (I hit it):** don't use `comm` on these files. `comm` needs **lexically** sorted
input, but PR numbers are naturally **numerically** sorted — mixing the two makes `comm`
silently emit wrong results. `grep -vxF -f` doesn't care about sort order; use that.

### 6.3 Classify each PR

Read each PR's title + subsystem and put it in a bucket. Record the *reasoning*, not just the
verdict, so it can be checked:

- 🔴 **needs-integration** — a breaking API/storage/behavior change you use.
- 🟡 **needs-review** — can't tell from the title; must read the diff.
- 🟢 **no-op** — node/CI/release-plumbing/other-network only; runtimes don't care.
- 🔵 **needs-expert-input** — a domain owner (XCM, staking) should weigh in.

A fast, powerful triage trick: `grep` the runtimes repo for the symbol/pallet a PR touches.
If we don't use it, it's usually a no-op. **But treat grep as a *candidate finder*, not
proof** — see the big lesson in §7.

The output is [`integration-log.md`](./integration-log.md): one row per PR, with title,
classification, the *why*, repo-grep evidence, and an owner to ping. **This is the artifact
you send your lead for a sanity check before doing deep work.**

---

## 7. Phase 2 — Per-PR diff review (where the real work and the real lessons are)

For each 🔴/🟡 PR: open the **full master diff**, decide what this repo needs, apply it,
record the outcome in the log. Below are the three shapes you'll meet, each with a real
example from this run.

### 7.1 Deprecation removals — and why grep lies

Upstream removed six deprecated items (e.g. `ToStakingPot`, `NegativeImbalance`,
`frame_support::error`). My grep triage flagged four as "we use these." Reading the diffs,
**three were false positives**:

| PR | Grep matched | Reality |
|---|---|---|
| #12131 `ToStakingPot` | our local struct `Credit**ToStakingPot**` | different symbol — no-op |
| #12145 `NegativeImbalance` | `Currency::NegativeImbalance` (an associated type) and `parachains_common`'s copy (which was *not* removed) | no-op |
| #12209 `AssetsToBlockAuthor` | our *own* `pub struct AssetsToBlockAuthor` | no-op |
| #12149 `frame_support::error` | `frame_support::error::BadOrigin` in a test | **real** — fixed to `sp_runtime::traits::BadOrigin` |

📚 **The lesson, and it's the most important one in this doc:** a substring match is a
*candidate*, never a conclusion. `CreditToStakingPot` contains the string `ToStakingPot`; a
crate-A symbol can share a name with the removed crate-B symbol. You confirm a real hit only
by checking the **import path** (`use ...`) against what the PR actually removed. This cuts
both ways: PrDocs *under*-report (miss real changes), grep *over*-reports (invents fake ones).
The diff is the only truth.

**Debugging method that caught it:** symptom (grep says 4 hits) → hypothesis (maybe not the
same symbol) → probe (`grep -n "use .*ToStakingPot"` for the actual import) → finding (no
import; it's a local name) → verdict (no-op). Same loop for each.

### 7.2 Storage migrations — the xcmp-queue example

PR #12176 bumped `cumulus-pallet-xcmp-queue`'s storage from v6 to v7. When on-chain storage
layout changes, the runtime must run a **migration** on upgrade, or it will mis-read old data.

How you spot it: the PR adds a `migration/v7.rs` and bumps `STORAGE_VERSION`, and the SDK's
*own* runtimes add one line each — a dead giveaway that downstream runtimes must do the same.

The fix: add the migration to each affected runtime's `Unreleased` migrations tuple (the list
`Executive` runs on upgrade). Every parachain runs this pallet, so it went into **all 10**:

```rust
pub type Unreleased = (
    cumulus_pallet_xcmp_queue::migration::v6::MigrateV5ToV6<Runtime>,
    cumulus_pallet_xcmp_queue::migration::v7::MigrateV6ToV7<Runtime>,  // <-- added
    // ...
);
```

Migrations are **versioned and idempotent**: each checks the on-chain version and no-ops if
already applied. Order matters — v6→v7 must come after v5→v6 so a chain still on v5 hops
cleanly through both in one upgrade:

```mermaid
stateDiagram-v2
  [*] --> V5: chain today
  V5 --> V6: MigrateV5ToV6 runs
  V6 --> V7: MigrateV6ToV7 runs
  V7 --> [*]: on-chain version matches code
  note right of V6
    VersionedMigration checks the
    on-chain version and no-ops if
    already past this step (idempotent)
  end note
```

📚 **Heuristic:** a `STORAGE_VERSION` bump + a new `migration/vN.rs` in a pallet you use =
you almost certainly need to wire that migration into every runtime running the pallet. Grep
`construct_runtime!` to find which runtimes those are.

### 7.3 Behavioral changes

Same API, new semantics (e.g. staking-async gating a call by existential deposit). Nothing
breaks the build, so the compiler won't warn you — the *only* protection is having read the
PR and knowing it happened. This is exactly why the exhaustive MR list exists.

---

## 8. "My PR is merged but not live" — the backport model (a real worked example)

This is the part that confused us, so here it is fully. You authored **#12409** (adds
`increase_value` to `pallet-multi-asset-bounties`). It's **merged to master**. Is it in the
runtimes? No — and here's the machinery:

```mermaid
flowchart TD
  PR["#12409 on master<br/>(MERGED)"] --> Q{"Which release line will<br/>the next fellows runtime use?"}
  Q -->|"stable2606"| BP["#12629: backport to<br/>stable2606 branch (OPEN)"]
  BP --> PUB["stable2606-1 point release<br/>PUBLISHED to crates.io"]
  PUB --> PIN["runtimes pin the new<br/>crate version"]
  PIN --> LIVE["feature live after<br/>governance"]
  Q -->|"master only, no backport"| NEXT["arrives only in the<br/>NEXT stable release"]
  BP -.->|"merged but NOT published"| STUCK["nothing for runtimes<br/>to pin yet"]
```

The facts we established:

- `stable2606` was **cut on Jul 3**; #12409 **merged Jul 12** → it missed the release.
- The pallet is `0.6.0` on `stable2606` (no `increase_value`) but `1.0.0` on `master` (has it).
- Three backport PRs exist, all **open**: #12627 (→stable2603), **#12628 (→unstable2604)**,
  #12629 (→stable2606).

**Why merging a backport still isn't enough:** the runtimes pin *published crate versions*
(§1). Landing #12629 puts your code on the `stable2606` branch, but until someone **cuts a
`stable2606-1` point release** that publishes the crate to crates.io, there's nothing new for
the runtimes to pin.

**Why the `unstable2604` backport (#12628) is a trap for "faster":** `unstable2604` has only
`-rc1..rc5` tags — **no final tag, no point releases, ever**. Stable lines get maintenance
publishes; the unstable line does not. So a backport there likely never becomes an
installable crate, *and* it pushes against the whole point of moving onto a stable release.

📚 **Principle:** to get an upstream fix into a runtime, don't ask "is it merged?" Ask "is it
**published in a release the fellows will adopt**?" The fast path is: backport to the branch
the next runtime targets (`stable2606`) **and** get a point release cut. Merging alone is a
no-op for downstream.

---

## 9. Phase 3 — Verify (don't skip)

Once the workspace compiles again:

1. **Build every runtime** — `cargo build` across the workspace (features matter; build the
   runtime crates, not just the workspace default).
2. **`try-runtime`** — dry-run the migrations against real chain state. This is how you catch
   a migration that decodes old storage wrongly *before* it hits a live chain.
3. **Integration + unit tests** — `cargo test`, and the `emulated` integration tests.
4. **Regenerate weights** — benchmark changes mean stale weights; regenerate for touched
   pallets.
5. **Runtime WASM size check** — this repo has a guard (PR #1177); make sure you're under it.

Then open the PR, using a prior integration PR (here, #1159) as the template for structure
and CHANGELOG style.

---

## 10. Failure modes / footguns (consolidated)

| Footgun | How it bites | Defense |
|---|---|---|
| Trusting PrDocs/release notes | A real breaking change isn't listed → runtime breaks | Enumerate from git history (§6) |
| Not resolving backports | You diff a throwaway release-branch PR number | Resolve `[relX] Backport #ORIG` → `#ORIG` (§6.2) |
| `comm` on numeric-sorted files | Set difference is silently wrong | Use `grep -vxF -f` (§6.2) |
| Grep = proof | 3 fake "we use this" hits (§7.1) | Confirm the `use` path against the removed symbol |
| Ignoring a `STORAGE_VERSION` bump | Runtime reads old storage as garbage | Wire the migration into every affected runtime (§7.2) |
| "Merged = live" | Feature never ships | Chase the *point release*, on the right branch (§8) |
| Uniform major bumps look scary | You over-scope, or under-scope | The version diff isn't the change list; the MR log is (§5.3) |
| Skipping `try-runtime` | Migration bug found on mainnet | Dry-run migrations against real state (§9) |

---

## 11. Command cheat-sheet

```bash
# --- endpoints ---
git -C polkadot-sdk ls-remote --tags origin | grep stable2606       # find TARGET tag
grep -n "polkadot-sdk\|Update .* to" CHANGELOG.md                    # find FROM (documented)

# --- psvm ---
cargo install psvm
psvm --list
psvm -c -v polkadot-stable2606        # check only
psvm -v polkadot-stable2606           # apply the bump

# --- MR list (see §6.2 for the resolve() function) ---
resolve "$BASE..$TO" > to.txt ; resolve "$BASE..$FROM" > from.txt
grep -vxF -f from.txt to.txt | sort -n

# --- inspect one PR ---
gh pr view <PR> --repo paritytech/polkadot-sdk \
   --json title,state,baseRefName,mergedAt,labels     # merged? backported? where?
git -C polkadot-sdk show <commit> -- '<path>'         # read the actual diff

# --- is a PR in a release? ---
git -C polkadot-sdk merge-base --is-ancestor <commit> polkadot-stable2606 \
  && echo "in stable2606" || echo "NOT in stable2606"

# --- does THIS repo use a symbol? (candidate finder, then confirm the import!) ---
grep -rn --include='*.rs' --exclude-dir=polkadot-sdk 'SymbolName' .
```

---

## 12. Where the artifacts for *this* run live

| File | What it is |
|---|---|
| [`INTEGRATION-PLAN.md`](./INTEGRATION-PLAN.md) | The phased plan for the stable2606 run + open questions |
| [`integration-log.md`](./integration-log.md) | The 85-PR MR list, classified — the thing you sanity-check with your lead |
| [`psvm-stable2606.diff`](./psvm-stable2606.diff) | The exact `Cargo.toml` version bump `psvm` produced |
| branch `dhiraj-release-2606` | Work branch; first commit is the psvm bump |

Read this guide top-to-bottom once, then keep `integration-log.md` open and work it row by
row. When in doubt about whether something is "in", trace it through the diagram in §3.
