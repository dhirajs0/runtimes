// Copyright (C) Parity Technologies (UK) Ltd.
// SPDX-License-Identifier: Apache-2.0

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
// 	http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! The runtime migrations per release.

/// Unreleased migrations. Add new ones here:
pub type Unreleased = (
	RemoveAhMigratorPallet,
	cumulus_pallet_xcmp_queue::migration::v6::MigrateV5ToV6<crate::Runtime>,
	MigrateBountyAccountAssets,
	cumulus_pallet_parachain_system::migration::Migration<crate::Runtime>,
	// Runs after `MigrateBountyAccountAssets` so balances are read at the current derivation.
	RaiseDotBountyValuesToBalance,
);

/// Migrations/checks that do not need to be versioned and can run on every update.
pub type Permanent = pallet_xcm::migration::MigrateToLatestXcmVersion<crate::Runtime>;

/// All single block migrations that will run on the next runtime upgrade.
pub type SingleBlockMigrations = (Unreleased, Permanent);

/// One-shot: raise the recorded `value` of the DOT-denominated multi-asset bounties to the DOT
/// balance actually held in their accounts, so the funds become spendable (child bounties / award).
///
/// Verified on-chain (2026-07-18): Kusama Asset Hub parent bounties 0, 1 and 2 were each created
/// with `value = 1 DOT` but funded out-of-band with ~76,585 / ~93,335 / ~22,638 DOT respectively.
/// The pallet caps total child-bounty spend at the recorded `value`, so the surplus (~192,558 DOT)
/// is stranded. The in-pallet fix (`increase_value`) is not on the deployed pallet version, so this
/// migration corrects `value` to the live balance; the curator can then allocate the full amount.
///
/// DOT is a foreign asset on KAH (`parents: 2, GlobalConsensus(Polkadot)`), read via `ForeignAssets`.
/// Idempotent: only ever *raises* `value`; a no-op for absent bounties or those already at/above
/// their balance. Scoped to the enumerated bounty ids for auditability.
pub struct RaiseDotBountyValuesToBalance;

impl RaiseDotBountyValuesToBalance {
	/// Enumerated + verified on-chain: the DOT-denominated parent bounties.
	const DOT_BOUNTY_IDS: [pallet_multi_asset_bounties::BountyIndex; 3] = [0, 1, 2];

	/// Derives a bounty's pot account (same scheme the pallet uses).
	fn bounty_account(id: pallet_multi_asset_bounties::BountyIndex) -> crate::AccountId {
		use frame_support::traits::Get;
		use sp_runtime::traits::AccountIdConversion;
		let pallet_id = <crate::Runtime as pallet_treasury::Config>::PalletId::get();
		pallet_id
			.into_sub_account_truncating((pallet_multi_asset_bounties::BountyAccountPrefix::get(), id))
	}

	/// The DOT balance held by `account` (DOT is a foreign asset on KAH).
	fn dot_balance(account: &crate::AccountId) -> crate::Balance {
		use frame_support::traits::fungibles::Inspect;
		let dot = crate::xcm_config::bridging::to_polkadot::DotLocation::get();
		<crate::ForeignAssets as Inspect<crate::AccountId>>::balance(dot, account)
	}
}

impl frame_support::traits::OnRuntimeUpgrade for RaiseDotBountyValuesToBalance {
	fn on_runtime_upgrade() -> frame_support::weights::Weight {
		let db_weight = <crate::Runtime as frame_system::Config>::DbWeight::get();
		let mut weight = frame_support::weights::Weight::zero();

		for id in Self::DOT_BOUNTY_IDS {
			let balance = Self::dot_balance(&Self::bounty_account(id));
			pallet_multi_asset_bounties::Bounties::<crate::Runtime>::mutate(id, |maybe_bounty| {
				if let Some(bounty) = maybe_bounty {
					if bounty.value < balance {
						bounty.value = balance;
					}
				}
			});
			weight = weight.saturating_add(db_weight.reads_writes(2, 1));
		}
		weight
	}

	#[cfg(feature = "try-runtime")]
	fn pre_upgrade() -> Result<alloc::vec::Vec<u8>, sp_runtime::TryRuntimeError> {
		use codec::Encode;
		// Snapshot, per target id: (id, recorded value if the bounty exists, current DOT balance).
		let snapshot: alloc::vec::Vec<(
			pallet_multi_asset_bounties::BountyIndex,
			Option<crate::Balance>,
			crate::Balance,
		)> = Self::DOT_BOUNTY_IDS
			.into_iter()
			.map(|id| {
				let value =
					pallet_multi_asset_bounties::Bounties::<crate::Runtime>::get(id).map(|b| b.value);
				let balance = Self::dot_balance(&Self::bounty_account(id));
				(id, value, balance)
			})
			.collect();
		Ok(snapshot.encode())
	}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(state: alloc::vec::Vec<u8>) -> Result<(), sp_runtime::TryRuntimeError> {
		use codec::Decode;
		use frame_support::ensure;

		let snapshot: alloc::vec::Vec<(
			pallet_multi_asset_bounties::BountyIndex,
			Option<crate::Balance>,
			crate::Balance,
		)> = Decode::decode(&mut &state[..])
			.map_err(|_| "RaiseDotBountyValuesToBalance: cannot decode pre-upgrade state")?;

		for (id, pre_value, pre_balance) in snapshot {
			match pallet_multi_asset_bounties::Bounties::<crate::Runtime>::get(id) {
				// A bounty present before must end with `value == max(old_value, balance)`:
				// raised to cover the pot, but never lowered.
				Some(bounty) => {
					let expected = core::cmp::max(pre_value.unwrap_or_default(), pre_balance);
					ensure!(
						bounty.value == expected,
						"RaiseDotBountyValuesToBalance: value not set to max(old_value, balance)"
					);
					ensure!(
						bounty.value >= pre_balance,
						"RaiseDotBountyValuesToBalance: value still below the pot balance"
					);
				},
				// A bounty absent before must remain absent (the migration must not create one).
				None => ensure!(
					pre_value.is_none(),
					"RaiseDotBountyValuesToBalance: a bounty disappeared during the migration"
				),
			}
		}
		Ok(())
	}
}

frame_support::parameter_types! {
	pub const AhMigratorPalletName: &'static str = "AhMigrator";

	/// Assets that the multi-asset bounty migration must sweep from the old
	/// derivation to the new one. Extends `treasury::BountyRelevantAssets`
	/// (the legacy bounties' sweep set: KSM, USDT) with DOT, since
	/// multi-asset bounties on KAH are also funded in DOT — a foreign asset
	/// the legacy bounties pallet does not need to handle.
	///
	/// Kept local to the migration so the legacy `BountyRelevantAssets`
	/// stays focused on the legacy bounties pallet's needs.
	pub BountyMigrationAssets: alloc::vec::Vec<xcm::latest::Location> = {
		let mut assets = crate::treasury::BountyRelevantAssets::get();
		assets.push(crate::xcm_config::bridging::to_polkadot::DotLocation::get());
		assets
	};
}

pub type RemoveAhMigratorPallet = frame_support::migrations::RemovePallet<
	AhMigratorPalletName,
	<crate::Runtime as frame_system::Config>::DbWeight,
>;

/// Moves the funds of every `pallet-multi-asset-bounties` bounty and child-bounty
/// from the previous account derivation to the new one introduced by
/// <https://github.com/paritytech/polkadot-sdk/pull/11052>.
///
/// Until v2.2.2 the local wrapper in `system-parachains-common` derived the
/// bounty pot accounts as
/// `Treasury::PalletId.into_sub_account_truncating(("mbt", id))`, with `"mbt"`
/// passed as a `&str` (SCALE-encoded as a length-prefixed sequence). Starting
/// from `pallet-multi-asset-bounties` 0.4.0 the prefix is supplied as a fixed
/// `[u8; 3]` (`*b"mbt"`), which encodes as 3 raw bytes — a different seed and
/// therefore a different sub-account. Same story for child bounties (`"mcb"`).
///
/// Without this migration, any funds sitting at the old (`&str`-derived)
/// accounts at the moment of the runtime upgrade would no longer be reachable
/// by the pallet, which after the upgrade only knows the new (`[u8; 3]`-derived)
/// accounts. This is not theoretical: Kusama referenda funding multi-asset
/// bounties on KAH (some with DOT, some with USDT) are expected to enact
/// shortly before this runtime ships.
///
/// Sweeps every asset listed in [`BountyMigrationAssets`] (the legacy
/// `BountyRelevantAssets` plus DOT) from the old to the new account. Native
/// account collisions with the legacy bounties pallet are not possible —
/// legacy uses `"bt"`/`"cb"` prefixes, multi-asset uses `"mbt"`/`"mcb"`, so
/// the derived accounts are disjoint.
pub struct MigrateBountyAccountAssets;
impl frame_support::traits::OnRuntimeUpgrade for MigrateBountyAccountAssets {
	fn on_runtime_upgrade() -> frame_support::weights::Weight {
		use frame_support::traits::Get;
		use pallet_bounties::TransferAllAssets;
		use sp_runtime::traits::AccountIdConversion;

		let pallet_id = <crate::Runtime as pallet_treasury::Config>::PalletId::get();
		let assets_per_bounty = BountyMigrationAssets::get().len() as u64;

		type Transferer = pallet_bounties::TransferAllFungibles<
			crate::AccountId,
			crate::NativeAndAssets,
			BountyMigrationAssets,
		>;

		let db_weight = <crate::Runtime as frame_system::Config>::DbWeight::get();
		let mut weight = frame_support::weights::Weight::zero();

		for bounty_id in pallet_multi_asset_bounties::Bounties::<crate::Runtime>::iter_keys() {
			// Old: `&str "mbt"` (length-prefixed encoding).
			let old: crate::AccountId = pallet_id.into_sub_account_truncating(("mbt", bounty_id));
			// New: `[u8; 3] *b"mbt"` (raw 3 bytes).
			let new: crate::AccountId = pallet_id.into_sub_account_truncating((
				pallet_multi_asset_bounties::BountyAccountPrefix::get(),
				bounty_id,
			));
			let _ = Transferer::force_transfer_all_assets(&old, &new);
			// `TransferAllFungibles` iterates the relevant assets twice and does at
			// most one read + one write per asset.
			weight = weight.saturating_add(
				db_weight.reads_writes(2 * assets_per_bounty, 2 * assets_per_bounty),
			);
		}

		for (parent_id, child_id) in
			pallet_multi_asset_bounties::ChildBounties::<crate::Runtime>::iter_keys()
		{
			let old: crate::AccountId =
				pallet_id.into_sub_account_truncating(("mcb", parent_id, child_id));
			let new: crate::AccountId = pallet_id.into_sub_account_truncating((
				pallet_multi_asset_bounties::ChildBountyAccountPrefix::get(),
				parent_id,
				child_id,
			));
			let _ = Transferer::force_transfer_all_assets(&old, &new);
			weight = weight.saturating_add(
				db_weight.reads_writes(2 * assets_per_bounty, 2 * assets_per_bounty),
			);
		}

		weight
	}
}

#[cfg(not(feature = "runtime-benchmarks"))]
pub use multiblock_migrations::MbmMigrations;

#[cfg(not(feature = "runtime-benchmarks"))]
mod multiblock_migrations {
	use crate::{
		xcm_config::bridging::to_polkadot::{AssetHubPolkadot, DotLocation, EthereumEcosystem},
		*,
	};
	use alloc::{vec, vec::Vec};
	use assets_common::{
		local_and_foreign_assets::ForeignAssetReserveData,
		migrations::foreign_assets_reserves::ForeignAssetsReservesProvider,
	};
	use frame_support::traits::Contains;
	use xcm::v5::{Junction, Location};
	use xcm_builder::StartsWith;

	/// MBM migrations to apply on runtime upgrade.
	pub type MbmMigrations = (
		assets_common::migrations::foreign_assets_reserves::ForeignAssetsReservesMigration<
			Runtime,
			ForeignAssetsInstance,
			AssetHubKusamaForeignAssetsReservesProvider,
		>,
		pallet_assets_precompiles::MigrateForeignAssetPrecompileMappings<
			Runtime,
			ForeignAssetsInstance,
			pallet_assets_precompiles::weights::SubstrateWeight<Runtime>,
		>,
		// Not added: we do it with a manual TX
		//pallet_revive::migrations::v3::Migration<Runtime>,
		pallet_recovery::migrations::v1::MigrateV0ToV1<crate::Runtime>,
	);

	/// This type provides reserves information for `asset_id`. Meant to be used in a migration
	/// running on the Asset Hub Kusama upgrade which changes the Foreign Assets reserve-transfers
	/// and teleports from hardcoded rules to per-asset configured reserves.
	///
	/// The hardcoded rules (see `xcm_config.rs`) migrated here:
	/// 1. Foreign Assets native to sibling parachains are teleportable between the asset's native
	///    chain and Asset Hub ==> `ForeignAssetReserveData { reserve: "Asset's native chain",
	///    teleport: true }`
	/// 2. Foreign assets native to Ethereum Ecosystem have Polkadot Asset Hub as trusted reserve
	///    ==> `ForeignAssetReserveData { reserve: "Asset Hub Polkadot", teleport: false }`
	/// 3. Foreign assets native to Polkadot Ecosystem have Asset Hub Polkadot as trusted reserve
	///    ==> `ForeignAssetReserveData { reserve: "Asset Hub Polkadot", teleport: false }`
	pub struct AssetHubKusamaForeignAssetsReservesProvider;
	impl ForeignAssetsReservesProvider for AssetHubKusamaForeignAssetsReservesProvider {
		type ReserveData = ForeignAssetReserveData;
		fn reserves_for(asset_id: &Location) -> Vec<Self::ReserveData> {
			let reserves = if StartsWith::<DotLocation>::contains(asset_id) {
				// rule 3: Polkadot asset, Asset Hub Polkadot reserve, non teleportable
				vec![(AssetHubPolkadot::get(), false).into()]
			} else if StartsWith::<EthereumEcosystem>::contains(asset_id) {
				// rule 2: Ethereum asset, Asset Hub Polkadot reserve, non teleportable
				vec![(AssetHubPolkadot::get(), false).into()]
			} else {
				match asset_id.unpack() {
					(1, interior) => {
						match interior.first() {
							Some(Junction::Parachain(sibling_para_id))
								if sibling_para_id.ne(
									&kusama_runtime_constants::system_parachain::ASSET_HUB_ID,
								) =>
							{
								// rule 1: sibling parachain asset, sibling parachain reserve,
								// teleportable
								vec![ForeignAssetReserveData {
									reserve: Location::new(
										1,
										Junction::Parachain(*sibling_para_id),
									),
									teleportable: true,
								}]
							},
							_ => vec![],
						}
					},
					_ => vec![],
				}
			};
			if reserves.is_empty() {
				log::error!(
					target: "runtime::AssetHubKusamaForeignAssetsReservesProvider::reserves_for",
					"unexpected asset id {asset_id:?}",
				);
			}
			reserves
		}

		#[cfg(feature = "try-runtime")]
		fn check_reserves_for(asset_id: &Location, reserves: Vec<Self::ReserveData>) -> bool {
			if StartsWith::<DotLocation>::contains(asset_id) {
				let expected = ForeignAssetReserveData {
					reserve: AssetHubPolkadot::get(),
					teleportable: false,
				};
				// rule 3: Polkadot asset
				reserves.len() == 1 && expected.eq(reserves.get(0).unwrap())
			} else if StartsWith::<EthereumEcosystem>::contains(asset_id) {
				let expected = ForeignAssetReserveData {
					reserve: AssetHubPolkadot::get(),
					teleportable: false,
				};
				// rule 2: Ethereum asset
				reserves.len() == 1 && expected.eq(reserves.get(0).unwrap())
			} else {
				match asset_id.unpack() {
					(1, interior) => {
						match interior.first() {
							Some(Junction::Parachain(sibling_para_id))
								if sibling_para_id.ne(
									&kusama_runtime_constants::system_parachain::ASSET_HUB_ID,
								) =>
							{
								let expected = ForeignAssetReserveData {
									reserve: Location::new(
										1,
										Junction::Parachain(*sibling_para_id),
									),
									teleportable: true,
								};
								// rule 1: sibling parachain asset
								reserves.len() == 1 && expected.eq(reserves.get(0).unwrap())
							},
							// unexpected asset
							_ => false,
						}
					},
					// unexpected asset
					_ => false,
				}
			}
		}
	}
}

#[cfg(test)]
mod raise_dot_bounty_values_tests {
	use super::RaiseDotBountyValuesToBalance;
	use crate::{AccountId, Balance, ForeignAssets, Runtime};
	use frame_support::traits::{
		fungibles::{Create, Mutate},
		Get, OnRuntimeUpgrade,
	};
	use pallet_multi_asset_bounties::{Bounties, Bounty, BountyStatus};
	use polkadot_runtime_common::impls::VersionedLocatableAsset;
	use sp_runtime::traits::AccountIdConversion;
	use xcm::v5::{Junction::*, Location, NetworkId};

	// The DOT foreign-asset location the migration reads balances in.
	fn dot() -> Location {
		crate::xcm_config::bridging::to_polkadot::DotLocation::get()
	}

	// Same derivation the pallet (and the migration) use for a bounty pot account.
	fn bounty_account(id: u32) -> AccountId {
		let pallet_id = <Runtime as pallet_treasury::Config>::PalletId::get();
		pallet_id.into_sub_account_truncating((
			pallet_multi_asset_bounties::BountyAccountPrefix::get(),
			id,
		))
	}

	fn seed_bounty(id: u32, value: Balance) {
		let curator: AccountId = [0u8; 32].into();
		// asset_kind is irrelevant to the migration (it reads DOT via ForeignAssets), but a
		// well-formed value is needed to construct the bounty. Use the real DOT asset kind.
		let asset_kind = VersionedLocatableAsset::V5 {
			location: Location::new(1, [Parachain(1000)]),
			asset_id: Location::new(2, [GlobalConsensus(NetworkId::Polkadot)]).into(),
		};
		Bounties::<Runtime>::insert(
			id,
			Bounty { asset_kind, value, metadata: Default::default(), status: BountyStatus::Active { curator } },
		);
	}

	fn new_ext() -> sp_io::TestExternalities {
		let mut ext = sp_io::TestExternalities::new_empty();
		ext.execute_with(|| {
			// Sufficient asset so pot accounts need no native ED to hold DOT.
			let admin: AccountId = [1u8; 32].into();
			<ForeignAssets as Create<AccountId>>::create(dot(), admin, true, 1).unwrap();
		});
		ext
	}

	#[test]
	fn raises_value_only_upward_and_skips_absent() {
		new_ext().execute_with(|| {
			// #0: nominal value, funded pot -> value must be raised to the pot balance.
			seed_bounty(0, 1);
			<ForeignAssets as Mutate<AccountId>>::mint_into(dot(), &bounty_account(0), 1_000_000)
				.unwrap();
			// #1: recorded value already above pot balance -> must NOT be lowered.
			seed_bounty(1, 5_000_000);
			<ForeignAssets as Mutate<AccountId>>::mint_into(dot(), &bounty_account(1), 1_000).unwrap();
			// #2: absent from storage -> migration must be a no-op (not panic / not create it).

			let _ = RaiseDotBountyValuesToBalance::on_runtime_upgrade();

			assert_eq!(
				Bounties::<Runtime>::get(0).unwrap().value,
				1_000_000,
				"value raised to actual pot balance"
			);
			assert_eq!(
				Bounties::<Runtime>::get(1).unwrap().value,
				5_000_000,
				"value above balance is left unchanged"
			);
			assert!(Bounties::<Runtime>::get(2).is_none(), "absent bounty stays absent");
		});
	}

	#[test]
	fn is_idempotent() {
		new_ext().execute_with(|| {
			seed_bounty(0, 1);
			<ForeignAssets as Mutate<AccountId>>::mint_into(dot(), &bounty_account(0), 1_000_000)
				.unwrap();

			let _ = RaiseDotBountyValuesToBalance::on_runtime_upgrade();
			let after_first = Bounties::<Runtime>::get(0).unwrap().value;
			let _ = RaiseDotBountyValuesToBalance::on_runtime_upgrade();
			let after_second = Bounties::<Runtime>::get(0).unwrap().value;

			assert_eq!(after_first, 1_000_000);
			assert_eq!(after_second, after_first, "second run makes no further change");
		});
	}
}
