pub mod constants;
pub mod errors;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;
pub use instructions::*;

declare_id!("65wPx8u3RL9B4pM3MEbR7dxXXq8wqrvUNHmmPv2QR8Aj");

#[program]
pub mod unruggable_vault {
    use super::*;

    pub fn initialize(
        ctx: Context<Initialize>,
        total_principal_in_lamports: u64,
        redemption_lamports: u64,
        unlock_time: i64,
    ) -> Result<()> {
        ctx.accounts.initialize(
            total_principal_in_lamports,
            redemption_lamports,
            unlock_time,
            &ctx.bumps,
        )?;
        Ok(())
    }

    pub fn sweep_interests(ctx: Context<SweepInterests>) -> Result<()> {
        ctx.accounts.sweep_interests()?;
        Ok(())
    }

    pub fn burn(ctx: Context<BurnAndRedeem>) -> Result<()> {
        ctx.accounts.burn_and_redeem()?;
        Ok(())
    }
}
