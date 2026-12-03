use bytemuck::{Pod, Zeroable};
use casino_core::chain::*;
use casino_core::marker;
use casino_core::play::{Play, Quested, Referred};
use casino_core::quests::{self, Quests};
use casino_core::referral::{self, Referral};

use crate::constants::PRIVATE_CASINO;
use crate::error::GameError;
use crate::migrations::{referrals, unversioned};
use crate::state::analytics::Analytics;
use crate::state::config::CardConfig;
use crate::ScratchCards;

pub const DISCRIMINATOR: u64 = 3;
/// The layout's number: every change to what a card account holds raises it. A card that says
/// [`unversioned::VERSION`] is from before that was kept, and is told apart by its size there.
pub const VERSION:       u64 = 2;

#[repr(u64)]
#[derive(Clone, Copy, PartialEq)]
pub enum CardStatus {
    Bought    = 0,
    Requested = 1,
    Revealed  = 2,
    Collected = 3,
}

/// `["card", user]` — the player's scratch card, reused: collection retains the resolved result.
/// The VRF seed lands here and the outcome derives from it. Carries its own `terms`, copied from the config at purchase, so a later rebalance
/// can't rewrite a ticket someone already owns.
#[repr(C)]
#[derive(Pod, Zeroable, Clone, Copy)]
pub struct Card {
    pub discriminator: u64,
    pub version:       u64,
    pub user:          [u8; 32],
    pub card_id:       u64,
    pub status:        u64,
    pub seed:          [u8; 32],
}

impl Card {
    pub const SIZE: usize = size_of::<Self>();

    /// A card sold with its terms printed after it, then its generation.
    pub const WITH_TERMS: usize = Self::SIZE + size_of::<CardConfig>();
    pub const PERSISTENT_SIZE: usize = Self::WITH_TERMS + 8;
    /// With the player's referral section after the generation.
    pub const REFERRED_SIZE: usize = Self::PERSISTENT_SIZE + referral::SIZE;
    /// Where the player's [`Quests`] section ends.
    pub const QUESTS_SIZE: usize = Self::REFERRED_SIZE + quests::SIZE;
        /// With the markers last, the credit's with the amount still pending beside it
    /// (`referral::CREDIT_SLOT`): what every card is sold at now, and what [`VERSION`] means. A
    /// card of an earlier layout is brought to this one by its next purchase, keeping the sections
    /// it has. One sold from the retired
    /// v2 shelf reads as having no generation, so it starts again at 1: collected long ago, it
    /// has no randomness or task in flight for the number to meet.
    pub const MARKED_SIZE: usize = <Self as Referred>::CREDIT_MARK + referral::CREDIT_SLOT;

    /// The version written on a card's bytes, whatever layout wrote it.
    fn version_of(data: &[u8]) -> Option<u64> {
        Some(u64::from_le_bytes(data.get(8..16)?.try_into().ok()?))
    }

    /// Whether the account says it is at today's layout.
    pub fn versioned(account: &AccountInfo) -> bool {
        account.try_borrow().is_ok_and(|data| Self::version_of(&data) == Some(VERSION))
    }

    /// Writes today's version on an account just brought to today's layout.
    pub fn stamp(account: &AccountInfo) -> ProgramResult {
        account.try_borrow_mut_data()?.get_mut(8..16).ok_or(ProgramError::InvalidAccountData)?.copy_from_slice(&VERSION.to_le_bytes());
        Ok(())
    }

    /// Whether these bytes are a card with its terms printed after it: one this program sells.
    pub fn has_terms(data: &[u8]) -> bool {
        Self::version_of(data) == Some(VERSION) || unversioned::has_terms(data.len())
    }

    fn has_referral(account: &AccountInfo) -> bool {
        Self::versioned(account) || unversioned::has_referral(account.data_len())
    }

    pub fn write_quests(account: &AccountInfo, section: &Quests) -> ProgramResult {
        if !Self::versioned(account) { return Err(ProgramError::InvalidAccountData); }
        section.write(&mut account.try_borrow_mut_data()?, Self::REFERRED_SIZE)
    }

    // After the terms, so existing offsets are unchanged.
    pub fn generation(account: &AccountInfo) -> Result<u64, ProgramError> {
        let data = account.try_borrow()?;
        if !Self::has_terms(&data) { return Ok(0); }
        let Some(bytes) = data.get(Self::WITH_TERMS..Self::PERSISTENT_SIZE) else { return Ok(0) };
        Ok(u64::from_le_bytes(bytes.try_into().unwrap()))
    }

    pub fn set_generation(account: &AccountInfo, generation: u64) -> ProgramResult {
        let mut data = account.try_borrow_mut_data()?;
        if !Self::has_terms(&data) { return Err(ProgramError::InvalidAccountData); }
        let bytes = data.get_mut(Self::WITH_TERMS..Self::PERSISTENT_SIZE).ok_or(ProgramError::InvalidAccountData)?;
        bytes.copy_from_slice(&generation.to_le_bytes());
        Ok(())
    }

    /// Read-only, for the paths that must not write — `request_collect` reads a card it is
    /// deliberately forbidden to mark, since anyone may ask for a payout.
    pub fn load<'a>(account: &AccountInfo) -> Result<&'a Self, ProgramError> {
        let data = account.try_borrow()?;
        // Long enough, not exactly: a pre-terms card is shorter and must still load.
        if data.len() < Self::SIZE { return Err(ProgramError::InvalidAccountData); }
        let s = bytemuck::try_from_bytes::<Self>(&data[..Self::SIZE])
            .map_err(|_| ProgramError::InvalidAccountData)
            .map(|r| unsafe { &*(r as *const Self) })?;
        if s.version != 0 && s.version != VERSION && s.version != unversioned::VERSION { return Err(ProgramError::InvalidAccountData); }
        Ok(s)
    }

    pub fn load_mut<'a>(account: &AccountInfo) -> Result<&'a mut Self, ProgramError> {
        let mut data = account.try_borrow_mut_data()?;
        // Long enough, not exactly: a pre-terms card is shorter and must still load.
        if data.len() < Self::SIZE { return Err(ProgramError::InvalidAccountData); }
        let s = bytemuck::try_from_bytes_mut::<Self>(&mut data[..Self::SIZE])
            .map_err(|_| ProgramError::InvalidAccountData)
            .map(|r| unsafe { &mut *(r as *mut Self) })?;
        if s.version != 0 && s.version != VERSION && s.version != unversioned::VERSION { return Err(ProgramError::InvalidAccountData); }
        Ok(s)
    }

    /// The terms this card was sold under, or `None` for a card without them (falls back to the
    /// shelf).
    // On the heap: the terms are 1.3 KB, and the instructions reading them sit near the 4 KB SBF
    // stack limit — a few copies on the stack overflowed `request_collect`'s frame.
    pub fn terms(account: &AccountInfo) -> Result<Option<Box<CardConfig>>, ProgramError> {
        let data = account.try_borrow()?;
        if !Self::has_terms(&data) { return Ok(None); }
        let bytes = &data[Self::SIZE..Self::WITH_TERMS];
        Ok(Some(Box::new(*bytemuck::try_from_bytes::<CardConfig>(bytes).map_err(|_| ProgramError::InvalidAccountData)?)))
    }

    pub fn write_terms(account: &AccountInfo, terms: &CardConfig) -> ProgramResult {
        let bytes = bytemuck::bytes_of(terms);
        let mut data = account.try_borrow_mut_data()?;
        if !Self::has_terms(&data) {
            return Err(ProgramError::AccountDataTooSmall);
        }
        data[Self::SIZE..Self::SIZE + bytes.len()].copy_from_slice(bytes);
        Ok(())
    }
}

impl Play for Card {
    type Game = ScratchCards;
    const SEED: &'static [u8] = b"card";

    /// The player, and the casino floor that plays on the player's behalf.
    fn members(human: &Pubkey) -> Vec<Pubkey> {
        casino_core::permission::ephemeral_members(&[*human, PRIVATE_CASINO])
    }

    fn owner(account: &AccountInfo) -> Result<[u8; 32], ProgramError> {
        Ok(Self::load(account)?.user)
    }
}

impl Quested for Card {
    const NOT_PLAYED: u32 = GameError::NotPlayed as u32;

    fn quests(account: &AccountInfo) -> Option<Quests> {
        if !Self::versioned(account) && !unversioned::has_quests(account.data_len()) { return None; }
        Quests::read(&account.try_borrow().ok()?, Self::REFERRED_SIZE)
    }
}

impl Referred for Card {
    /// After the quests section: the link of the card's player to a referrer, then the credit of
    /// the sale's cut.
    const LINK_MARK: usize = Self::QUESTS_SIZE;
    const CREDIT_MARK: usize = Self::LINK_MARK + marker::SIZE;
    const LINK: u64 = crate::ScratchCardsInstruction::LINK_REFERRAL;
    const CREDIT: u64 = crate::ScratchCardsInstruction::CREDIT_REFERRAL;
    const PAY: u64 = crate::ScratchCardsInstruction::PAY_REFERRAL;

    fn current(account: &AccountInfo) -> bool {
        account.owned_by(&crate::ID) && (Self::versioned(account) || unversioned::current(account.data_len()))
    }

    fn exists(account: &AccountInfo) -> bool {
        account.data_len() >= Self::SIZE && account.owned_by(&crate::ID)
    }

    fn referral(account: &AccountInfo) -> Option<Referral> {
        if !Self::has_referral(account) { return None; }
        Referral::read(&account.try_borrow().ok()?, Self::PERSISTENT_SIZE)
    }

    fn write_referral(account: &AccountInfo, section: &Referral) -> ProgramResult {
        if !Self::has_referral(account) { return Err(ProgramError::InvalidAccountData); }
        section.write(&mut account.try_borrow_mut_data()?, Self::PERSISTENT_SIZE)
    }

    fn counters<'a>(analytics: &AccountInfo) -> Option<&'a mut referral::Counters> {
        Analytics::referrals(analytics)
    }

    fn bring_up(
        account: &AccountInfo,
        house: &AccountInfo,
        analytics: &AccountInfo,
        ephemeral_vault: &AccountInfo,
        magic_program: &AccountInfo,
    ) -> Result<bool, ProgramError> {
        referrals::bring_up(account, house, analytics, ephemeral_vault, magic_program)
    }
}
