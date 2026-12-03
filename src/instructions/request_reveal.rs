use borsh::{BorshDeserialize, BorshSerialize};
use casino_core::chain::*;
use casino_core::guard;
use casino_core::{pda, vrf, CoreError};

use crate::state::card::{Card, CardStatus};
use crate::constants::HOUSE_SEEDS;

const ORACLE_QUEUE: Pubkey = Pubkey::from_str_const("5hBR571xnXppuCPveTrctfTU7tJLSN94nq7kv7FRK5Tc");
const SLOT_HASHES: Pubkey = Pubkey::from_str_const("SysvarS1otHashes111111111111111111111111111");
const SYSTEM_PROGRAM: Pubkey = Pubkey::from_str_const("11111111111111111111111111111111");

#[derive(BorshDeserialize, BorshSerialize)]
pub struct RequestReveal;


impl RequestReveal {
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    pub fn process<'a>(
        &self,
        user: &AccountInfo,
        house: &AccountInfo,
        card_account: &AccountInfo,
        identity: &AccountInfo,
        oracle_queue: &AccountInfo,
        slot_hashes: &AccountInfo,
        system_program: &AccountInfo,
        vrf_program: &AccountInfo,
    ) -> ProgramResult {
        let program_id = &crate::ID;
        // The house signs this request, so it may only go to MagicBlock's VRF program, on its queue:
        // any other program named here would act with the house's signature.
        if *vrf_program.address() != casino_core::ids::VRF_PROGRAM
            || *oracle_queue.address() != ORACLE_QUEUE
            || *slot_hashes.address() != SLOT_HASHES
            || *system_program.address() != SYSTEM_PROGRAM
        {
            return Err(ProgramError::IncorrectProgramId);
        }

        guard::house::<crate::ScratchCards>(house)?;
        let identity_bump = pda::validate(program_id, identity, &[b"identity"])?;
        pda::validate(program_id, card_account, &[b"card", user.address().as_ref()])?;

        let generation = Card::generation(card_account)?;
        {
            let card = Card::load_mut(card_account)?;
            if card.user != user.address().to_bytes() {
                return Err(CoreError::Unauthorized.into());
            }
            // `Bought` is the first request; `Requested` is a permissionless re-fire for a dropped VRF
            // callback (free on the ER). First seed wins regardless: `callback_reveal` only writes on
            // `Requested` and flips to `Revealed`, so a later callback can't overwrite it.
            if card.status != CardStatus::Bought as u64 && card.status != CardStatus::Requested as u64 {
                return Err(CoreError::WrongStatus.into());
            }
            card.status = CardStatus::Requested as u64;
        }

        // Unique per card bought, so no request repeats an earlier card's input.
        let mut caller_seed = card_account.address().to_bytes();
        for (i, b) in generation.to_le_bytes().iter().enumerate() {
            caller_seed[i] ^= b;
        }

        vrf::request_randomness(
            program_id, house, identity, identity_bump, oracle_queue, system_program,
            slot_hashes, vrf_program,
            caller_seed,
            crate::ScratchCardsInstruction::CALLBACK_REVEAL.to_le_bytes(),
            vec![vrf::SerializableAccountMeta {
                pubkey: *card_account.address(),
                is_signer: false,
                is_writable: true,
            }],
            // Reject delayed answers meant for an earlier card.
            generation.to_le_bytes().to_vec(),
            HOUSE_SEEDS,
            true,
        )
    }
}
