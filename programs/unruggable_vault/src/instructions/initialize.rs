use crate::{constants::VAULT_SEEDS, errors::UnruggableError, state::UnruggableVault};
use anchor_lang::prelude::*;
use anchor_spl::token_2022::spl_token_2022::extension::BaseStateWithExtensions;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_2022::{
        spl_token_2022::{self, extension::StateWithExtensions},
        transfer_checked, TransferChecked,
    },
    token_interface::{
        spl_token_metadata_interface::borsh::BorshDeserialize, Mint, TokenAccount, TokenInterface,
    },
};
use mpl_core::accounts::BaseCollectionV1;
use spl_stake_pool::{state::StakePool, ID};

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = authority,
        associated_token::token_program = token_program
    )]
    /// The ATA that holds the LST collateral for the UnruggableVault
    pub deposit_ata: InterfaceAccount<'info, TokenAccount>,

    #[account(
        init,
        payer = authority,
        seeds = [VAULT_SEEDS.as_bytes(), metaplex_collection.key().as_ref()],
        bump,
        space = UnruggableVault::INIT_SPACE + 8
    )]
    pub vault: Account<'info, UnruggableVault>,

    #[account(
        init,
        payer = authority,
        associated_token::mint = mint,
        associated_token::authority = vault,
        associated_token::token_program = token_program
    )]
    pub lst_vault: InterfaceAccount<'info, TokenAccount>,

    /// CHECK: can be any pubkey (EOA, multisig, or PDA). We validate via the ATA below.
    pub fee_recipient: UncheckedAccount<'info>,

    #[account(
        init_if_needed,
        payer = authority,
        associated_token::mint = mint,
        associated_token::authority = fee_recipient,
        associated_token::token_program = token_program
    )]
    pub fee_recipient_ata: InterfaceAccount<'info, TokenAccount>,

    /// CHECK: ownership check in handler. Additional checks are done by spl-stake-pool
    pub stake_pool: AccountInfo<'info>,

    #[account(
        owner = mpl_core::ID,
        constraint = metaplex_collection.key == mpl_core::types::Key::CollectionV1 @ UnruggableError::InvalidMetaplexCollection
    )]
    pub metaplex_collection: Account<'info, BaseCollectionV1>,

    /// The LST mint that is the collateral in the UnruggableVault
    /// CHECK: We will check the mint in program
    pub mint: InterfaceAccount<'info, Mint>,

    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

impl<'info> Initialize<'info> {
    /// Only ImmutableOwner, TokenMetadata and TransferHooks are allowed as extensions
    fn validate_token_extensions(&self) -> Result<()> {
        let binding = self.mint.to_account_info();
        let mint_data = binding.try_borrow_data()?;
        let mint_with_extensions =
            StateWithExtensions::<spl_token_2022::state::Mint>::unpack(&mint_data)?;

        let extension_types = mint_with_extensions.get_extension_types()?;
        for extension_type in extension_types.iter() {
            match extension_type {
                spl_token_2022::extension::ExtensionType::ImmutableOwner
                | spl_token_2022::extension::ExtensionType::TokenMetadata
                | spl_token_2022::extension::ExtensionType::TransferHook => {}
                _ => return Err(error!(UnruggableError::InvalidTokenExtension)),
            }
        }

        Ok(())
    }

    pub fn initialize(
        &mut self,
        total_principal_in_lamports: u64,
        redemption_lamports: u64,
        unlock_time: i64,
        bumps: &InitializeBumps,
    ) -> Result<()> {
        self.validate_token_extensions()?;
        require!(
            self.stake_pool.owner.key() == ID,
            UnruggableError::InvalidStakePoolOwner
        );

        let current_time = Clock::get()?.unix_timestamp;
        require!(unlock_time > current_time, UnruggableError::InvalidTime);

        require!(
            redemption_lamports > 0,
            UnruggableError::RedemptionLamportsLessThanZero
        );

        require!(
            total_principal_in_lamports > 0,
            UnruggableError::TotalPrinclpalInLamportsLessThanZero
        );

        let mut stake_pool_data = &self.stake_pool.try_borrow_data()?[..];
        let stake_pool_state = StakePool::deserialize(&mut stake_pool_data)
            .map_err(|_| UnruggableError::InvalidStakePoolState)?;

        require!(
            stake_pool_state.pool_mint == self.mint.key(),
            UnruggableError::WrongMintOnLstVault
        );

        require!(
            redemption_lamports <= total_principal_in_lamports,
            UnruggableError::RedemptionExceedsPrincipal
        );

        self.vault.set_inner(UnruggableVault {
            authority: self.authority.key(),
            fees_collection_account: self.fee_recipient.key(),
            stake_pool: self.stake_pool.key(),
            lst_vault: self.lst_vault.key(),
            core_collection: self.metaplex_collection.key(),
            total_principal_in_lamports,
            redemption_lamports,
            unlock_time,
            bump: bumps.vault,
        });

        let amount_in_lst = stake_pool_state
            .calc_pool_tokens_for_deposit(total_principal_in_lamports)
            .ok_or(UnruggableError::InvalidStakePoolState)?;

        let cpi_program = self.token_program.to_account_info();
        let cpi_instruction = TransferChecked {
            from: self.deposit_ata.to_account_info(),
            mint: self.mint.to_account_info(),
            to: self.lst_vault.to_account_info(),
            authority: self.authority.to_account_info(),
        };

        let cpi_context = CpiContext::new(cpi_program, cpi_instruction);
        transfer_checked(cpi_context, amount_in_lst, self.mint.decimals)?;
        Ok(())
    }
}
