<!-- Draft note to Oliver re: the unstable2604 rc question. Send as Slack DM / PR comment. -->

Hey Oliver — checked the "runtimes on rc2/rc3 vs rc5" point. You were right that the **integration** PR landed on rc2/rc3 — but the **Release 2.3.0** PR then bumped us forward to **rc4**, so `main` today is on rc4. Details:

- **#1159** ("Integrate SDK 2604") pinned `pallet-beefy-mmr 49.0.0` = **rc2/rc3** ← your memory.
- **#1195** ("Release 2.3.0") bumped **27 SDK dep lines** to `pallet-beefy-mmr 49.0.1` = **rc4**.

So the current FROM endpoint is **rc4**. Proof it's rc4 (not rc2/rc3):

1. Our `Cargo.lock` on `main` pins **`pallet-beefy-mmr = 49.0.1`**.
2. `49.0.1` was created by a single commit — `1284936bc9c` ("Post crates release activities for unstable2604", #12265) — bumping `49.0.0 → 49.0.1`.
3. `git tag --points-at 1284936bc9c` → **`polkadot-unstable2604-rc4`**. So `49.0.1` first exists *at rc4*; rc2/rc3 are `49.0.0`.
4. crates.io versions are immutable, so our `49.0.1` pin can only be rc4 (or rc5 — version-identical). rc2/rc3 is ruled out.

Repro:
```bash
git show main:Cargo.lock | grep -A1 'pallet-beefy-mmr'                    # 49.0.1
git show polkadot-unstable2604-rc3:substrate/frame/beefy-mmr/Cargo.toml | grep -m1 -A2 '\[package\]' | grep version   # 49.0.0
git show polkadot-unstable2604-rc4:substrate/frame/beefy-mmr/Cargo.toml | grep -m1 -A2 '\[package\]' | grep version   # 49.0.1
git tag --points-at 1284936bc9c                                          # polkadot-unstable2604-rc4
```

On whether the PR list needs more entries: **no.** I built the "already-in-unstable2604" subtraction from **rc5**. rc4→rc5 is a single commit — the backport of **#12357** ("statement-store: log account when statements get rejected"), which touches only `substrate/client/statement-store/` (node/client, no runtime code). So even if we're on rc4 rather than rc5, the only PR that could have been wrongly excluded is a node-side log line — nothing to integrate.

Net: delta stays **85 PRs → 4 integrated** (#12176 xcmp v7, #10742 candidate-descriptor-v3, #12149 `frame_support::error`, #12158 `sp_core::blake2_256`), #12402 deferred to the weights PR, the rest no-op (full justifications + the compile-invisible re-verification in `integration-log.md`). All 13 runtimes build to WASM, 382 tests pass, and the PAH single-block migrations pass a try-runtime dry-run on live state.

Good call flagging it though — had it actually been rc2/rc3, the excluded window would've spanned several backports and I'd have needed to widen the delta.
