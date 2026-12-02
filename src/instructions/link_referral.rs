use borsh::{BorshDeserialize, BorshSerialize};
use casino_core::chain::*;
use casino_core::{pda, referral};

use crate::constants::ANALYTICS;
use crate::state::card::Card;

/// Finds the referrer behind a referral code: the house's task, scheduled when an unlinked
/// player's stake settled naming one. The code is the referrer's player account in any game;
/// its owner's card here gets the credit that links the player, if that card exists.
/// Nobody signs it: the player's card holds its marker, and the marker of the credit it schedules.
/// Accounts: [house, code, card (the player's), magic_context, magic_program]
#[derive(BorshDeserialize, BorshSerialize)]
pub struct LinkReferral {
    pub amount: u64,
    pub generation: u64,
}

impl LinkReferral {
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    pub fn process(
        &self,
        house: &AccountInfo,
        code: &AccountInfo,
        card_account: &AccountInfo,
        magic_context: &AccountInfo,
        magic_program: &AccountInfo,
    ) -> ProgramResult {
        let program_id = &crate::ID;
        let house_bump = pda::validate(program_id, house, &[b"house"])?;
        referral::link(
            program_id, house, &[b"house", &[house_bump]], code, card_account,
            magic_context, magic_program, b"card", &ANALYTICS,
            crate::ScratchCardsInstruction::LINK_REFERRAL, crate::ScratchCardsInstruction::CREDIT_REFERRAL,
            self.amount, self.generation, Card::LINK_MARK, Card::CREDIT_MARK,
        )
    }
}
