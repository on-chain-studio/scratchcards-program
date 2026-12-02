//! Scratch Cards. The `#[program]` block below is the whole wire interface: every instruction, its
//! number, its accounts in order and its arguments. What each one does lives in `instructions`.
//!
//! Everything below the game — the chain, the vault, MagicBlock, the VRF, the treasury
//! instructions — is `casino-core`, shared with the other cabinets on the shelf rather than
//! copied into each program. What is here is scratch cards: the shelf of cards, the card a player
//! buys, and the progressive pot a share of every sale feeds.

use solarium::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use solarium_program::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use solarium_program::{Account, Remaining, Signer};

// Public, so a client generated from the block below finds its argument types where it names them.
pub use casino_core::admin::*;
pub use crate::instructions::*;

pub mod constants;
pub mod migrations {
    pub mod markers;
}
pub mod error;

pub mod instructions {
    pub mod initialize;
    pub mod read_jackpot;
    pub mod set_card;

    pub mod request_purchase;
    pub mod resolve_purchase;
    pub mod request_reveal;
    pub mod request_collect;
    pub mod callback_reveal;
    pub mod resolve_collect;
    pub mod close_card;
    pub mod close_stray_card;
    pub mod upgrade_permissions;
    pub mod fabricate_card;
    pub mod has_played;
    pub mod played_enough;
    pub mod credit_referral;
    pub mod link_referral;
    pub mod claim_referral;
    pub mod pay_referral;
}

pub mod state;

pub mod utils {
    pub mod engine;
}

// Each discriminator is the little-endian u64 an instruction starts with, and they are the ones
// this program has always had: dense, append-only, never reused — renumbering would silently
// repoint old clients. The gaps (5, 6, 8, 10, 11, 13, 14, 19, 23) are retired variants that
// have always been no-ops, so they reach `noop`; anything past 40 is refused. The settle and VRF
// callbacks are called back by these numbers, so they can no more move than the rest. Accounts
// are taken in the order listed; any past the last are ignored.
//
// The admin instructions are `casino-core`'s, but not at the numbers the other games give them:
// this program's numbering predates the shared one, and a deployed number cannot move to match.
//
// `Signer` stands only where the handler's first check was that very signature, so a refusal
// still reads MissingRequiredSignature. The callbacks' authorities stay plain accounts: they are
// checked against a known key, and refused with the game's own error.
#[program(id = "GURqYrHYwoUNRLizD2sgRPFgwaV81C8HHm615HK9vtMC")]
impl ScratchCards {
    /// Does nothing with whatever it is given — kept deployed so a transaction can carry an
    /// arbitrary account list with no execution at all, which is how the TEE's admission rules are
    /// probed. Every retired number has always landed here too, and still does.
    #[instruction(
        discriminator = 0,
        alias = 5, alias = 6, alias = 8, alias = 10, alias = 11,
        alias = 13, alias = 14, alias = 19, alias = 23,
    )]
    pub fn noop(&self) -> Result<()> {
        Ok(())
    }

    #[instruction(discriminator = 1)]
    pub fn initialize<'a>(
        &self,
        initializer: &Signer<'a>,
        config: &mut Account<'a>,
        house: &mut Account<'a>,
        jackpot: &mut Account<'a>,
        analytics: &mut Account<'a>,
        permission: &mut Account<'a>,
        permission_program: &Account<'a>,
        system_program: &Account<'a>,
        args: initialize::Initialize,
    ) -> Result<()> {
        Ok(args.process(
            initializer.info.as_view(), config.info.as_view(), house.info.as_view(), jackpot.info.as_view(), analytics.info.as_view(),
            permission.info.as_view(), permission_program.info.as_view(), system_program.info.as_view(),
        )?)
    }

    #[instruction(discriminator = 2)]
    pub fn delegate<'a>(
        &self,
        payer: &Signer<'a>,
        pda: &mut Account<'a>,
        owner_program: &Account<'a>,
        buffer: &mut Account<'a>,
        delegation_record: &mut Account<'a>,
        delegation_metadata: &mut Account<'a>,
        delegation_program: &Account<'a>,
        system_program: &Account<'a>,
        args: delegation::Delegate,
    ) -> Result<()> {
        Ok(args.process::<ScratchCards>(
            payer.info.as_view(), pda.info.as_view(), owner_program.info.as_view(), buffer.info.as_view(), delegation_record.info.as_view(),
            delegation_metadata.info.as_view(), delegation_program.info.as_view(), system_program.info.as_view(),
        )?)
    }

    /// Called by the delegation program with its own fixed tag; 3 is kept as it always was.
    #[instruction(discriminator = 3, alias = "global:process_undelegation")]
    pub fn undelegate<'a>(
        &self,
        delegated_pda: &mut Account<'a>,
        buffer: &mut Account<'a>,
        payer: &mut Account<'a>,
        system_program: &Account<'a>,
        args: delegation::Undelegate,
    ) -> Result<()> {
        Ok(args.process::<ScratchCards>(delegated_pda.info.as_view(), buffer.info.as_view(), payer.info.as_view(), system_program.info.as_view())?)
    }

    #[instruction(discriminator = 4)]
    pub fn request_undelegation<'a>(
        &self,
        payer: &Signer<'a>,
        pda: &mut Account<'a>,
        magic_context: &mut Account<'a>,
        magic_program: &Account<'a>,
        fees_vault: &mut Account<'a>,
    ) -> Result<()> {
        Ok(delegation::RequestUndelegation.process::<ScratchCards>(
            payer.info.as_view(), pda.info.as_view(), magic_context.info.as_view(), magic_program.info.as_view(), fees_vault.info.as_view(),
        )?)
    }

    #[instruction(discriminator = 7)]
    pub fn close_card<'a>(
        &self,
        admin: &Signer<'a>,
        house: &mut Account<'a>,
        card: &mut Account<'a>,
        ephemeral_vault: &mut Account<'a>,
        magic_program: &Account<'a>,
        analytics: &mut Account<'a>,
        args: close_card::CloseCard,
    ) -> Result<()> {
        Ok(args.process(
            admin.info.as_view(), house.info.as_view(), card.info.as_view(), ephemeral_vault.info.as_view(), magic_program.info.as_view(),
            analytics.info.as_view(),
        )?)
    }

    #[instruction(discriminator = 9)]
    pub fn set_card<'a>(
        &self,
        initializer: &Signer<'a>,
        config: &mut Account<'a>,
        system_program: &Account<'a>,
        args: set_card::SetCard,
    ) -> Result<()> {
        Ok(args.process(initializer.info.as_view(), config.info.as_view(), system_program.info.as_view())?)
    }

    /// The VRF oracle's callback.
    #[instruction(discriminator = 12)]
    pub fn callback_reveal<'a>(
        &self,
        vrf_identity: &Signer<'a>,
        card: &mut Account<'a>,
        args: callback_reveal::CallbackReveal,
    ) -> Result<()> {
        Ok(args.process(vrf_identity.info.as_view(), card.info.as_view())?)
    }

    #[instruction(discriminator = 15)]
    pub fn open_ledger<'a>(
        &self,
        admin: &Signer<'a>,
        treasury: &mut Account<'a>,
        ledger: &mut Account<'a>,
        permission: &mut Account<'a>,
        permission_program: &Account<'a>,
        vault_program: &Account<'a>,
        system_program: &Account<'a>,
        args: open_ledger::OpenLedger,
    ) -> Result<()> {
        Ok(args.process::<ScratchCards>(
            admin.info.as_view(), treasury.info.as_view(), ledger.info.as_view(), permission.info.as_view(), permission_program.info.as_view(),
            vault_program.info.as_view(), system_program.info.as_view(),
        )?)
    }

    #[instruction(discriminator = 16)]
    pub fn delegate_treasury<'a>(
        &self,
        admin: &Signer<'a>,
        treasury: &mut Account<'a>,
        buffer: &mut Account<'a>,
        delegation_record: &mut Account<'a>,
        delegation_metadata: &mut Account<'a>,
        ledger: &mut Account<'a>,
        vault_program: &Account<'a>,
        delegation_program: &Account<'a>,
        system_program: &Account<'a>,
        args: delegate_treasury::DelegateTreasury,
    ) -> Result<()> {
        Ok(args.process::<ScratchCards>(
            admin.info.as_view(), treasury.info.as_view(), buffer.info.as_view(), delegation_record.info.as_view(),
            delegation_metadata.info.as_view(), ledger.info.as_view(), vault_program.info.as_view(), delegation_program.info.as_view(),
            system_program.info.as_view(),
        )?)
    }

    #[instruction(discriminator = 17)]
    #[allow(clippy::too_many_arguments)]
    pub fn withdraw_house<'a>(
        &self,
        admin: &Signer<'a>,
        house: &mut Account<'a>,
        house_ledger: &mut Account<'a>,
        receipt: &mut Account<'a>,
        ephemeral_vault: &mut Account<'a>,
        magic_program: &Account<'a>,
        vault_program: &Account<'a>,
        magic_context: &mut Account<'a>,
        args: withdraw_house::WithdrawHouse,
    ) -> Result<()> {
        Ok(args.process::<ScratchCards>(
            admin.info.as_view(), house.info.as_view(), house_ledger.info.as_view(), receipt.info.as_view(),
            ephemeral_vault.info.as_view(), magic_program.info.as_view(), vault_program.info.as_view(), magic_context.info.as_view(),
        )?)
    }

    /// Takes a (reserve token, treasury token) pair per non-zero mint after the named accounts.
    #[instruction(discriminator = 18)]
    pub fn close_ledger<'a>(
        &self,
        admin: &Signer<'a>,
        treasury: &mut Account<'a>,
        ledger: &mut Account<'a>,
        reserve: &mut Account<'a>,
        permission: &mut Account<'a>,
        permission_program: &Account<'a>,
        vault_program: &Account<'a>,
        token_program: &Account<'a>,
        system_program: &Account<'a>,
        token_accounts: &Remaining<'a>,
        args: close_ledger::CloseLedger,
    ) -> Result<()> {
        Ok(args.process::<ScratchCards>(
            admin.info.as_view(), treasury.info.as_view(), ledger.info.as_view(), reserve.info.as_view(), permission.info.as_view(),
            permission_program.info.as_view(), vault_program.info.as_view(), token_program.info.as_view(), system_program.info.as_view(),
            &token_accounts.iter().map(|account| *account.as_view()).collect::<Vec<_>>(),
        )?)
    }

    #[instruction(discriminator = 20)]
    pub fn authorize_treasury<'a>(
        &self,
        admin: &Signer<'a>,
        treasury: &mut Account<'a>,
        ledger: &mut Account<'a>,
        vault_program: &Account<'a>,
        args: authorize_treasury::AuthorizeTreasury,
    ) -> Result<()> {
        Ok(args.process::<ScratchCards>(admin.info.as_view(), treasury.info.as_view(), ledger.info.as_view(), vault_program.info.as_view())?)
    }

    #[instruction(discriminator = 21)]
    pub fn read_jackpot<'a>(&self, jackpot: &Account<'a>, ledger: &Account<'a>) -> Result<()> {
        Ok(read_jackpot::ReadJackpot.process(jackpot.info.as_view(), ledger.info.as_view())?)
    }

    #[instruction(discriminator = 22)]
    pub fn set_privacy<'a>(
        &self,
        admin: &Signer<'a>,
        treasury: &mut Account<'a>,
        ledger: &mut Account<'a>,
        permission: &mut Account<'a>,
        permission_program: &Account<'a>,
        vault_program: &Account<'a>,
        system_program: &Account<'a>,
        args: set_privacy::SetPrivacy,
    ) -> Result<()> {
        Ok(args.process::<ScratchCards>(
            admin.info.as_view(), treasury.info.as_view(), ledger.info.as_view(), permission.info.as_view(), permission_program.info.as_view(),
            vault_program.info.as_view(), system_program.info.as_view(),
        )?)
    }

    #[instruction(discriminator = 24)]
    pub fn request_purchase<'a>(
        &self,
        wallet: &Signer<'a>,
        user: &Account<'a>,
        config: &Account<'a>,
        house: &mut Account<'a>,
        receipt: &mut Account<'a>,
        ephemeral_vault: &mut Account<'a>,
        magic_program: &Account<'a>,
        vault_program: &Account<'a>,
        jackpot: &Account<'a>,
        house_ledger: &mut Account<'a>,
        magic_context: &mut Account<'a>,
        args: request_purchase::RequestPurchase,
    ) -> Result<()> {
        Ok(args.process(
            wallet.info.as_view(), user.info.as_view(), config.info.as_view(), house.info.as_view(), receipt.info.as_view(), ephemeral_vault.info.as_view(),
            magic_program.info.as_view(), vault_program.info.as_view(), jackpot.info.as_view(), house_ledger.info.as_view(),
            magic_context.info.as_view(),
        )?)
    }

    #[instruction(discriminator = 25)]
    pub fn request_collect<'a>(
        &self,
        user: &Account<'a>,
        config: &Account<'a>,
        house: &mut Account<'a>,
        card: &mut Account<'a>,
        receipt: &mut Account<'a>,
        ephemeral_vault: &mut Account<'a>,
        magic_program: &Account<'a>,
        vault_program: &Account<'a>,
        jackpot: &Account<'a>,
        jackpot_ledger: &mut Account<'a>,
        wallet: &Signer<'a>,
        house_ledger: &mut Account<'a>,
        magic_context: &mut Account<'a>,
    ) -> Result<()> {
        Ok(request_collect::RequestCollect.process(
            user.info.as_view(), config.info.as_view(), house.info.as_view(), card.info.as_view(), receipt.info.as_view(), ephemeral_vault.info.as_view(),
            magic_program.info.as_view(), vault_program.info.as_view(), jackpot.info.as_view(), jackpot_ledger.info.as_view(),
            wallet.info.as_view(), house_ledger.info.as_view(), magic_context.info.as_view(),
        )?)
    }

    #[instruction(discriminator = 26)]
    pub fn grow_config<'a>(
        &self,
        admin: &Signer<'a>,
        config: &mut Account<'a>,
        system_program: &Account<'a>,
        args: GrowConfig,
    ) -> Result<()> {
        Ok(args.process::<ScratchCards, state::config::CardConfig, { state::config::VERSION }>(
            admin.info.as_view(), config.info.as_view(), system_program.info.as_view(),
        )?)
    }

    /// The vault's settle callback for a sale.
    #[instruction(discriminator = 27)]
    pub fn resolve_purchase<'a>(
        &self,
        receipt: &Account<'a>,
        vault_authority: &Account<'a>,
        config: &Account<'a>,
        house: &mut Account<'a>,
        card: &mut Account<'a>,
        ephemeral_vault: &mut Account<'a>,
        magic_program: &Account<'a>,
        analytics: &mut Account<'a>,
        card_permission: &mut Account<'a>,
        permission_program: &Account<'a>,
        rest: &Remaining<'a>,
        args: resolve_purchase::ResolvePurchase,
    ) -> Result<()> {
        Ok(args.process(
            receipt.info.as_view(), vault_authority.info.as_view(), config.info.as_view(), house.info.as_view(), card.info.as_view(),
            ephemeral_vault.info.as_view(), magic_program.info.as_view(), analytics.info.as_view(),
            card_permission.info.as_view(), permission_program.info.as_view(),
            &rest.iter().map(|account| *account.as_view()).collect::<Vec<_>>(),
        )?)
    }

    #[instruction(discriminator = 28)]
    pub fn request_reveal<'a>(
        &self,
        user: &Account<'a>,
        house: &mut Account<'a>,
        card: &mut Account<'a>,
        identity: &Account<'a>,
        oracle_queue: &mut Account<'a>,
        slot_hashes: &Account<'a>,
        system_program: &Account<'a>,
        vrf_program: &Account<'a>,
    ) -> Result<()> {
        Ok(request_reveal::RequestReveal.process(
            user.info.as_view(), house.info.as_view(), card.info.as_view(), identity.info.as_view(), oracle_queue.info.as_view(), slot_hashes.info.as_view(),
            system_program.info.as_view(), vrf_program.info.as_view(),
        )?)
    }

    /// The vault's settle callback for a payout.
    #[instruction(discriminator = 29)]
    pub fn resolve_collect<'a>(
        &self,
        receipt: &Account<'a>,
        vault_authority: &Account<'a>,
        house: &mut Account<'a>,
        card: &mut Account<'a>,
        ephemeral_vault: &mut Account<'a>,
        magic_program: &Account<'a>,
        analytics: &mut Account<'a>,
        args: resolve_collect::ResolveCollect,
    ) -> Result<()> {
        Ok(args.process(
            receipt.info.as_view(), vault_authority.info.as_view(), house.info.as_view(), card.info.as_view(), ephemeral_vault.info.as_view(),
            magic_program.info.as_view(), analytics.info.as_view(),
        )?)
    }

    #[instruction(discriminator = 30)]
    pub fn undelegate_treasury<'a>(
        &self,
        admin: &Signer<'a>,
        treasury: &mut Account<'a>,
        ledger: &mut Account<'a>,
        vault_program: &Account<'a>,
        magic_program: &Account<'a>,
        magic_context: &mut Account<'a>,
        fees_vault: &mut Account<'a>,
        args: undelegate_treasury::UndelegateTreasury,
    ) -> Result<()> {
        Ok(args.process::<ScratchCards>(
            admin.info.as_view(), treasury.info.as_view(), ledger.info.as_view(), vault_program.info.as_view(), magic_program.info.as_view(),
            magic_context.info.as_view(), fees_vault.info.as_view(),
        )?)
    }

    #[instruction(discriminator = 31)]
    pub fn close_stray_card<'a>(
        &self,
        admin: &Signer<'a>,
        house: &mut Account<'a>,
        card: &mut Account<'a>,
        ephemeral_vault: &mut Account<'a>,
        magic_program: &Account<'a>,
    ) -> Result<()> {
        Ok(close_stray_card::CloseStrayCard.process(
            admin.info.as_view(), house.info.as_view(), card.info.as_view(), ephemeral_vault.info.as_view(), magic_program.info.as_view(),
        )?)
    }

    /// Devnet only — refused in every build without `devnet-debug`.
    #[instruction(discriminator = 33)]
    pub fn fabricate_card<'a>(
        &self,
        admin: &Signer<'a>,
        house: &mut Account<'a>,
        card: &mut Account<'a>,
        ephemeral_vault: &mut Account<'a>,
        magic_program: &Account<'a>,
        args: fabricate_card::FabricateCard,
    ) -> Result<()> {
        Ok(args.process(
            admin.info.as_view(), house.info.as_view(), card.info.as_view(), ephemeral_vault.info.as_view(), magic_program.info.as_view(),
        )?)
    }

    #[instruction(discriminator = 32)]
    pub fn upgrade_permissions<'a>(
        &self,
        user: &Account<'a>,
        card: &Account<'a>,
        permission: &mut Account<'a>,
        house: &mut Account<'a>,
        ephemeral_vault: &mut Account<'a>,
        magic_program: &Account<'a>,
        permission_program: &Account<'a>,
    ) -> Result<()> {
        Ok(upgrade_permissions::UpgradePermissions.process(
            user.info.as_view(), card.info.as_view(), permission.info.as_view(), house.info.as_view(),
            ephemeral_vault.info.as_view(), magic_program.info.as_view(), permission_program.info.as_view(),
        )?)
    }

    /// MagicBlock Quests' lookup: has this wallet ever bought a card? Simulated on the TEE by the
    /// quest verifier key only; success means yes, `NotPlayed` no.
    #[instruction(discriminator = 34)]
    pub fn has_played<'a>(&self, verifier: &Signer<'a>, card: &Account<'a>, args: has_played::HasPlayed) -> Result<()> {
        Ok(args.process(verifier.info.as_view(), card.info.as_view())?)
    }

    /// The house crediting a referrer their cut of a referred sale. Only its own task fires it.
    #[instruction(discriminator = 35)]
    pub fn credit_referral<'a>(
        &self,
        house: &mut Account<'a>,
        card: &mut Account<'a>,
        analytics: &mut Account<'a>,
        ephemeral_vault: &mut Account<'a>,
        magic_program: &Account<'a>,
        player: &mut Account<'a>,
        args: credit_referral::CreditReferral,
    ) -> Result<()> {
        Ok(args.process(
            house.info.as_view(), card.info.as_view(), analytics.info.as_view(),
            ephemeral_vault.info.as_view(), magic_program.info.as_view(), player.info.as_view(),
        )?)
    }

    /// Names no ledger: anyone asks, and the house's own `PayReferral` task pays the referrer.
    #[instruction(discriminator = 36)]
    pub fn claim_referral<'a>(
        &self,
        claimer: &Signer<'a>,
        user: &Account<'a>,
        house: &mut Account<'a>,
        card: &Account<'a>,
        magic_context: &mut Account<'a>,
        magic_program: &Account<'a>,
    ) -> Result<()> {
        Ok(claim_referral::ClaimReferral.process(
            claimer.info.as_view(), user.info.as_view(), house.info.as_view(), card.info.as_view(),
            magic_context.info.as_view(), magic_program.info.as_view(),
        )?)
    }

    /// The house paying a referrer what they are owed. Only its own task fires it.
    #[instruction(discriminator = 37)]
    pub fn pay_referral<'a>(
        &self,
        house: &mut Account<'a>,
        house_ledger: &mut Account<'a>,
        card: &mut Account<'a>,
        player_ledger: &mut Account<'a>,
        vault_program: &Account<'a>,
        analytics: &mut Account<'a>,
    ) -> Result<()> {
        Ok(pay_referral::PayReferral.process(
            house.info.as_view(), house_ledger.info.as_view(), card.info.as_view(),
            player_ledger.info.as_view(), vault_program.info.as_view(), analytics.info.as_view(),
        )?)
    }

    /// Room for the referral counters on `["analytics"]`, on basenet while it is undelegated.
    #[instruction(discriminator = 38)]
    pub fn grow_analytics<'a>(
        &self,
        admin: &Signer<'a>,
        analytics: &mut Account<'a>,
        system_program: &Account<'a>,
        args: GrowAnalytics,
    ) -> Result<()> {
        Ok(args.process::<ScratchCards>(admin.info.as_view(), analytics.info.as_view(), system_program.info.as_view())?)
    }

    /// Admin: rewrites the analytics permission to exactly the members the program names.
    #[instruction(discriminator = 41)]
    pub fn sync_analytics_permission<'a>(
        &self,
        admin: &Signer<'a>,
        analytics: &Account<'a>,
        permission: &mut Account<'a>,
        permission_program: &Account<'a>,
    ) -> Result<()> {
        Ok(SyncAnalyticsPermission.process::<ScratchCards>(
            admin.info.as_view(), analytics.info.as_view(), permission.info.as_view(), permission_program.info.as_view(),
            constants::analytics_members(),
        )?)
    }

    /// The house finding the referrer behind a referral code. Only its own task fires it.
    #[instruction(discriminator = 39)]
    pub fn link_referral<'a>(
        &self,
        house: &mut Account<'a>,
        code: &Account<'a>,
        card: &mut Account<'a>,
        magic_context: &mut Account<'a>,
        magic_program: &Account<'a>,
        args: link_referral::LinkReferral,
    ) -> Result<()> {
        Ok(args.process(
            house.info.as_view(), code.info.as_view(), card.info.as_view(),
            magic_context.info.as_view(), magic_program.info.as_view(),
        )?)
    }

    /// MagicBlock Quests' lookup: has this wallet bought at least so many cards, on at least so
    /// many days of this week? Asked and answered as `has_played` is.
    #[instruction(discriminator = 40)]
    pub fn played_enough<'a>(&self, verifier: &Signer<'a>, card: &Account<'a>, args: played_enough::PlayedEnough) -> Result<()> {
        Ok(args.process(verifier.info.as_view(), card.info.as_view())?)
    }
}
