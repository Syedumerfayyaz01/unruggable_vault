use anchor_lang::prelude::*;

#[error_code]
pub enum UnruggableError {
    #[msg("lst_vault has a different mint than the provided LST mint")]
    WrongMintOnLstVault,
    #[msg("redemption lamports cannot exceed total principal")]
    RedemptionExceedsPrincipal,

    #[msg("Invalid stake pool state")]
    InvalidStakePoolState,
    #[msg("Invalid stake pool owner")]
    InvalidStakePoolOwner,
    #[msg("Calculation overflow")]
    CalculationOverflow,

    #[msg("Invalid metaplex collection")]
    InvalidMetaplexCollection,
    #[msg("Invalid metaplex data")]
    InvalidMetaplexMetadata,
    #[msg("Metaplex collection unverified")]
    MetaplexCollectionUnverified,

    #[msg("NFT is frozen and can't be burnt")]
    NFTFrozen,

    #[msg("Error burning NFT")]
    ErrorBurningNFT,

    #[msg("Vault is still locked")]
    VaultStillLocked,
    #[msg("Invalid NFT")]
    InvalidNFT,
    #[msg("Invalid time")]
    InvalidTime,
    #[msg("Insufficient principal")]
    InsufficientPrincipal,
    #[msg("Invalid Vault")]
    InvalidVault,
    #[msg("Invalid Token Extension")]
    InvalidTokenExtension,

    #[msg("Insufficient amount")]
    InsufficientAmount,
    #[msg("Total Principal in Lamports amount should be greater than zero.")]
    TotalPrinclpalInLamportsLessThanZero,
    #[msg("Redemption Lamport amount should be greater than zero.")]
    RedemptionLamportsLessThanZero,
}
