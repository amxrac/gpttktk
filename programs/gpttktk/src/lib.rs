pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("AzYburURqg1fodVjapCCHyApZkfPFxw86JsYhCQKzssx");

#[program]
pub mod gpttktk {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.initialize(&ctx.bumps)?;
        Ok(())
    }

    pub fn interact_agent(ctx: Context<InteractAgent>, text: String) -> Result<()> {
        ctx.accounts.interact_agent(text)?;
        Ok(())
    }

    pub fn callback_from_agent(ctx: Context<CallbackFromAgent>, response: String) -> Result<()> {
        ctx.accounts.callback_from_agent(response)?;
        Ok(())
    }

    pub fn schedule_interact(
        ctx: Context<ScheduleInteract>,
        task_id: u16,
        text: String,
    ) -> Result<()> {
        ctx.accounts.schedule_interact(task_id, text, &ctx.bumps)?;
        Ok(())
    }
}
