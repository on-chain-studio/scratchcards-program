//! Cards made before markers. All of it is here: once no card from before is left, this file and
//! what names it go. The growing itself is the next purchase's, which brings a card of any other
//! size to the current one.

use casino_core::chain::*;
use casino_core::play::Referred;

use crate::state::card::Card;

/// The size of a card from before the markers: it ends with its quests section, which is read
/// where it is until the next purchase grows the card.
pub const CARD_SIZE: usize = Card::QUESTS_SIZE;

/// Devnet only: the size of a card from the first marker build, before the credit's pending
/// amount. Read like [`CARD_SIZE`]; mainnet never had one.
pub const DEVNET_CARD_SIZE: usize = Card::CREDIT_MARK + casino_core::marker::SIZE;

/// A card just grown holds no marker: nothing is scheduled for a purchase not yet made.
pub fn grown(card: &AccountInfo) -> ProgramResult {
    card.try_borrow_mut_data()?[Card::LINK_MARK..].fill(0);
    Ok(())
}
