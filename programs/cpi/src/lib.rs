use anchor_lang::prelude::*;

declare_id!("4WoWDLiMcrdEuVQ2YEeFCCkDoa1BJkob23uBfYSCDZo5");

#[program]
pub mod cpi {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
