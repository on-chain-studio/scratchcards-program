//! What this program says about itself. Everything else it calls — the vault, MagicBlock, the
//! VRF — is a property of the chain and lives in `casino_core::ids`, and so do the ops and dev keys
//! that operate every game on the shelf.

use casino_core::chain::*;
use casino_core::ids::{CASINO_ADMIN, DEV_KEY, OPS_KEY, OPS_ONLY};
use casino_core::permission;
use casino_core::Casino;

use crate::ScratchCards;

/// The casino floor program. It is top-level over cards, so it must be a member of their permission.
pub const PRIVATE_CASINO: Pubkey = Pubkey::from_str_const("EzQPZpLj8DccG7M7VCyr9kEm4wFLZi6pDGfxrAsLNz6z");

/// The house, then the progressive pot. The order is wire format — it is what every treasury
/// instruction's `which` byte means — so the jackpot is 1 for as long as the program lives.
pub const TREASURIES: [&[u8]; 2] = [b"house", b"jackpot"];

impl Casino for ScratchCards {
    const ID: Pubkey = crate::ID;
    /// The ops key alone signs admin instructions: it is also the upgrade authority and so is
    /// kept private anyway. The dev key is handled like a hot wallet — it may read the books
    /// (see `ANALYTICS_READERS`) but it must never move or reprice anything.
    const ADMINS: &'static [Pubkey] = &OPS_ONLY;
    const TREASURIES: &'static [&'static [u8]] = &TREASURIES;
}

/// Who may read the analytics counters on the TEE: the dev key (its token feeds the hosted
/// analytics watcher) and the ops key.
pub const ANALYTICS_READERS: [Pubkey; 3] = [DEV_KEY, OPS_KEY, CASINO_ADMIN];

/// Who the analytics permission names: the program and the vault, which are top-level over the
/// settles that write the counters, then the analytics readers. `initialize` creates the
/// permission with these; `sync_analytics_permission` brings a live one back to them.
pub fn analytics_members() -> Vec<Pubkey> {
    permission::members(&crate::ID, &ANALYTICS_READERS)
}

/// The key MagicBlock Quests' lookup signs `HasPlayed` with. It holds nothing and signs only
/// simulations; whoever has it learns whether a wallet has bought a card, and nothing else.
pub const QUEST_VERIFIER: Pubkey = Pubkey::from_str_const("4cd9zCgws9FKUmkLudUnyXzszc5zh71i1LFRerWkwcVr");

/// `["analytics"]`, pinned so the referral tasks' instructions need not derive it.
pub const ANALYTICS: Pubkey = Pubkey::from_str_const("5ycEpU85omRuotGgsLBq92i3pF5R4dKZukArCVYyKjcK");

/// The fee share of every card that grows the progressive jackpot, in basis points.
pub const JACKPOT_SHARE_BP: u64 = 1000;
