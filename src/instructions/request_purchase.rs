use borsh::{BorshDeserialize, BorshSerialize};
use casino_core::chain::*;
use casino_core::receipt::Movement;
use casino_core::referral::Referrer;
use casino_core::request::{self, Request};
use casino_core::pda;

use crate::constants::JACKPOT_SHARE_BP;
use crate::state::config;
use crate::ScratchCards;

#[derive(BorshDeserialize, BorshSerialize)]
pub struct RequestPurchase {
    pub card_id: u64,
    /// A referral code: read only while the player's card is not linked yet.
    pub referrer: Referrer,
}


impl RequestPurchase {
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    pub fn process<'a>(
        &self,
        wallet: &AccountInfo,
        user: &AccountInfo,
        config_account: &AccountInfo,
        house: &AccountInfo,
        receipt_account: &AccountInfo,
        ephemeral_vault: &AccountInfo,
        magic_program: &AccountInfo,
        vault_program: &AccountInfo,
        jackpot: &AccountInfo,
        house_ledger: &AccountInfo,
        magic_context: &AccountInfo,
    ) -> ProgramResult {
        let program_id = &crate::ID;

        let request = Request {
            wallet, user, house, receipt: receipt_account, ephemeral_vault, magic_program,
            vault_program, house_ledger, magic_context,
        };
        request.check::<ScratchCards>()?;
        pda::validate(program_id, config_account, &[b"config"])?;
        pda::validate(program_id, jackpot, &[b"jackpot"])?;

        let price = config::shelf_card(config_account, self.card_id)?.price_lamports;
        let take = price.saturating_mul(JACKPOT_SHARE_BP) / 10_000;
        let sol = [0; 32];

        // The jackpot's cut rides the same receipt as the sale, so it lands with the payment or not at all.
        let mut movements = vec![request::to_house(&sol, price - take)];
        if take > 0 {
            movements.push(Movement { mint: Pubkey::default(), amount: take, from: 0, to: 2 });
        }

        request.open_over::<ScratchCards>(
            &[*jackpot.address()],
            crate::ScratchCardsInstruction::RESOLVE_PURCHASE,
            &[&self.card_id.to_le_bytes()[..], self.referrer.bytes()].concat(),
            &movements,
        )
    }
}
