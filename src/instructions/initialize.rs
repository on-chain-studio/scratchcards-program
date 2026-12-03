use borsh::{BorshDeserialize, BorshSerialize};
use casino_core::admin::StandUp;
use casino_core::chain::*;
use casino_core::CoreError;

use crate::state::analytics::{self, Analytics};
use crate::state::config::{self, Config, INITIAL_CARDS};
use crate::ScratchCards;

/// Creates `["config"]`, the treasury PDAs and `["analytics"]`, and stamps the shelf's layout —
/// emptying it when the layout changed. Admin only, idempotent. The house is program-owned so it can be delegated to the rollup (it pays
/// VRF + ephemeral rent); analytics is delegated the same way, since the settle callbacks that
/// write it run there. Analytics gets a TEE permission naming the admins, like a ledger's.
/// Accounts: [initializer, config, house, jackpot, analytics, permission, permission_program,
///            system_program]
#[derive(BorshDeserialize, BorshSerialize)]
pub struct Initialize {
    pub card_count: u8,
}


impl Initialize {
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    pub fn process<'a>(
        &self,
        initializer: &AccountInfo,
        config_account: &AccountInfo,
        house: &AccountInfo,
        jackpot: &AccountInfo,
        analytics_account: &AccountInfo,
        permission: &AccountInfo,
        permission_program: &AccountInfo,
        system_program: &AccountInfo,
    ) -> ProgramResult {
        let stand = StandUp {
            initializer,
            config: config_account,
            treasuries: &[house, jackpot],
            analytics: analytics_account,
            permission,
            permission_program,
            system_program,
        };
        if stand.process::<ScratchCards>(Config::size_for(INITIAL_CARDS), Analytics::SIZE)?.analytics {
            let a = Analytics::load_mut(analytics_account)?;
            a.discriminator = analytics::DISCRIMINATOR;
            a.version = analytics::VERSION;
        }

        let cfg = Config::load_mut(config_account)?;
        // A shelf stamped with another layout holds cards this program reads at the wrong stride.
        // Re-stamping it takes every card off sale in the same breath, so none is ever sold or
        // valued misread; `SetCard` puts the sheet back, growing the shelf as it goes. A re-run at
        // the current layout keeps its cards: declaring fewer (or zero, the fresh-shelf default)
        // must not orphan tickets already sold.
        let stamped = cfg.version;
        cfg.discriminator = config::DISCRIMINATOR;
        cfg.version = config::VERSION;
        cfg.authority = initializer.address().to_bytes();
        cfg.count = if stamped == config::VERSION { cfg.count.max(self.card_count as u64) } else { 0 };
        if cfg.count as usize > Config::capacity(config_account) {
            return Err(CoreError::ShelfFull.into());
        }

        Ok(())
    }
}
