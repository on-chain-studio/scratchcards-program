//! Cards from before the version on the account told its layout: every one of them says version 1
//! (or nothing), whichever layout wrote it, so here — and only here — a card is told apart by its
//! size. A card that says [`crate::state::card::VERSION`] never comes here. No size is ever added:
//! a new layout raises the version. Once no card says 1, this file and what names it go.

use crate::migrations::markers;
use crate::state::card::Card;

/// What every card said before layouts were numbered.
pub const VERSION: u64 = 1;

/// Whether a card of this size has its terms printed after it.
pub fn has_terms(len: usize) -> bool {
    matches!(len, Card::WITH_TERMS | Card::PERSISTENT_SIZE | Card::REFERRED_SIZE | markers::CARD_SIZE | markers::DEVNET_CARD_SIZE | Card::MARKED_SIZE)
}

pub fn has_referral(len: usize) -> bool {
    matches!(len, Card::REFERRED_SIZE | markers::CARD_SIZE | markers::DEVNET_CARD_SIZE | Card::MARKED_SIZE)
}

pub fn has_quests(len: usize) -> bool {
    matches!(len, markers::CARD_SIZE | markers::DEVNET_CARD_SIZE | Card::MARKED_SIZE)
}

/// Whether a card of this size is laid out as today's, short only of the version saying so.
pub fn current(len: usize) -> bool {
    len == Card::MARKED_SIZE
}
