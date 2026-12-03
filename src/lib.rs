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
pub use casino_core::play::{ClaimReferral, CreditReferral, HasPlayed, LinkReferral, PayReferral, PlayedEnough, UpgradePermissions};
pub use crate::instructions::*;

pub mod constants;
pub mod migrations {
    pub mod markers;
    pub mod referrals;
    pub mod unversioned;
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
    pub mod fabricate_card;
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
#[program(
    id = "GURqYrHYwoUNRLizD2sgRPFgwaV81C8HHm615HK9vtMC",
    include(
        "casino-core/instructions/admin.rs",
        delegate = 2, undelegate = 3, request_undelegation = 4, open_ledger = 15,
        delegate_treasury = 16, undelegate_treasury = 30, close_ledger = 18,
        authorize_treasury = 20, set_privacy = 22, withdraw_house = 17,
        sync_analytics_permission = 41,
    ),
    include(
        "casino-core/instructions/play.rs",
        upgrade_permissions = 32, has_played = 34, played_enough = 40, credit_referral = 35,
        link_referral = 39, claim_referral = 36, pay_referral = 37,
    ),
)]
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






    #[instruction(discriminator = 21)]
    pub fn read_jackpot<'a>(&self, jackpot: &Account<'a>, ledger: &Account<'a>) -> Result<()> {
        Ok(read_jackpot::ReadJackpot.process(jackpot.info.as_view(), ledger.info.as_view())?)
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



}
