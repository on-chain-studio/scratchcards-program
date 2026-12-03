//! Cards sold before referrals. All of it is here: once no card from before is left, this file
//! and what names it go.

use casino_core::chain::*;
use casino_core::magicblock::resize_ephemeral_account;
use casino_core::play::Referred;
use casino_core::referral::{self, Referral};

use crate::constants::HOUSE_SEEDS;
use crate::state::analytics::Analytics;
use crate::state::card::{Card, CardStatus};

/// Brings a referrer's card from before referrals to the current layout, unlinked, and counts its
/// player, so no credit waits on their next purchase: one that only lacks the section grows in
/// place; an older one is rewritten once its card is collected, keeping the generation it has.
/// False for an old layout whose card is still in play, which only its own next purchase may
/// change.
pub fn bring_up(
    card_account: &AccountInfo,
    house: &AccountInfo,
    analytics_account: &AccountInfo,
    ephemeral_vault: &AccountInfo,
    magic_program: &AccountInfo,
) -> Result<bool, ProgramError> {
    let in_place = card_account.data_len() == Card::PERSISTENT_SIZE;
    if !in_place && Card::load(card_account)?.status != CardStatus::Collected as u64 {
        return Ok(false);
    }
    let generation = (!in_place).then(|| Card::generation(card_account).unwrap_or(0));
    resize_ephemeral_account(house, card_account, ephemeral_vault, magic_program,
        Card::MARKED_SIZE as u32, &[HOUSE_SEEDS])?;
    // An old layout's terms are of another shape; its card is collected, and its next purchase
    // prints the shelf's terms afresh.
    card_account.try_borrow_mut_data()?[if in_place { Card::PERSISTENT_SIZE } else { Card::SIZE }..].fill(0);
    Card::stamp(card_account)?;
    if let Some(generation) = generation {
        Card::set_generation(card_account, generation)?;
    }
    Card::write_referral(card_account, &Referral::unlinked())?;
    referral::count_player(Analytics::referrals(analytics_account));
    Ok(true)
}
