use crate::{constants::AGENT_DESC, state::Agent};
use anchor_lang::prelude::*;
use solana_gpt_oracle::{ContextAccount, Counter, Identity, ID};

#[derive(Accounts)]
pub struct CallbackFromAgent<'info> {
    /// CHECK: Checked in oracle program
    pub identity: Account<'info, Identity>,
}

impl<'info> CallbackFromAgent<'info> {
    pub fn callback_from_agent(&mut self, response: String) -> Result<()> {
        // Check if the callback is from the LLM program
        if !self.identity.to_account_info().is_signer {
            return Err(ProgramError::InvalidAccountData.into());
        }
        // Do something with the response
        msg!("Agent Response: {:?}", response);
        Ok(())
    }
}
