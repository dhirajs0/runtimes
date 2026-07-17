# Task: Draft an integration plan for Polkadot SDK `stable2606`

## Role & objective

You are helping me integrate the latest Polkadot SDK **stable release `stable2606`**
(from https://github.com/paritytech/polkadot-sdk) into the Polkadot Fellows runtimes
repo (https://github.com/polkadot-fellows/runtimes).

**Your first deliverable is a written draft plan**, not code changes. Do not start
editing runtime code until the plan (and especially the MR list in Phase 1) has been
reviewed. Ask clarifying questions before making assumptions.

## Context

- The runtimes repo currently tracks an older SDK release; I need it moved to
  `stable2606`.
- A local checkout of `polkadot-sdk` is available in `./polkadot-sdk/` — use it to
  inspect diffs, tags, and merge commits directly instead of relying only on the
  GitHub UI.
- **Reference PR:** https://github.com/polkadot-fellows/runtimes/pull/1159 is a good
  template for what a release-integration PR looks like. Study it first to learn the
  expected shape, file touch-points, and conventions.
- **Dependency bumping:** the [`psvm`](https://github.com/paritytech/psvm) tool updates
  dependencies to the correct crates.io versions for a given SDK release. `psvm` handles
  the version bumps, but it does **not** handle semantic/behavioral integration — that
  still has to be done by hand, MR by MR.

## Method (this is the important part)

My lead's hard-won guidance — follow it precisely:

1. **Enumerate every merge request** merged into `polkadot-sdk` between the SDK release
   the runtimes repo currently uses and `stable2606`. Determine both endpoints first
   (which release is currently pinned, and the exact tag/commit for `stable2606`), state
   them explicitly, then derive the MR list from the git history between them.
2. **Do not rely on PrDocs / release notes alone** — they frequently miss things. The
   authoritative source is the actual set of merged MRs and their diffs. Going
   MR-by-MR is what guarantees nothing slips through.
3. **For each MR**, pull up the full diff and assess: does this change require any
   corresponding integration work in the runtimes repo (new pallet config, changed
   trait bounds, migrations, renamed items, feature flags, weights, etc.)? Classify
   each MR as e.g. `needs-integration` / `no-op-for-runtimes` / `needs-expert-input`
   and record *why*.
4. **Keep a running logfile** capturing the integration status of every MR (MR number,
   title, author, classification, what's needed, current status, and any owner I'll
   need to ping for expert input). This log is a first-class deliverable — I use it to
   follow up with the people who own each change.
5. Once the MR list is compiled, **stop and send it to me for a sanity check** before
   deep integration work begins.

## Deliverables

1. **Draft plan** — phased, showing the overall integration strategy:
   - Phase 0: confirm endpoints (current SDK release ↔ `stable2606`) and run/plan `psvm`.
   - Phase 1: enumerate MRs → produce the MR list + logfile (checkpoint: my review).
   - Phase 2: per-MR integration, ordered sensibly (dependencies/migrations first).
   - Phase 3: build, test, and verification strategy.
2. **The MR list / logfile** in a durable file (e.g. `integration-log.md`) with the
   columns described above.
3. A short list of **open questions / assumptions** you need me to confirm.

## Constraints & notes

- Prefer inspecting the local `./polkadot-sdk/` checkout and `git log` over guessing.
- Be explicit about confidence: mark anything inferred vs. verified from a diff.
- Don't silently skip MRs — if you cap or sample the list for any reason, say so.
