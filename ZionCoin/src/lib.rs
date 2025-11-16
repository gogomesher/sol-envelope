
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint,
    entrypoint::ProgramResult,
    msg,
    program_error::ProgramError,
    pubkey::Pubkey,
    sysvar::{rent::Rent, Sysvar},
};
use spl_token::{
    error::TokenError,
    instruction::{initialize_mint, mint_to},
    state::{Account, Mint},
};

// Program entrypoint
entrypoint!(process_instruction);

fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    msg!("ZionCoin program entrypoint");

    let accounts_iter = &mut accounts.iter();

    let mint_account = next_account_info(accounts_iter)?;
    let mint_authority = next_account_info(accounts_iter)?;
    let payer = next_account_info(accounts_iter)?;
    let system_program = next_account_info(accounts_iter)?;
    let token_program = next_account_info(accounts_iter)?;
    let rent_sysvar_account = next_account_info(accounts_iter)?;

    let rent = &Rent::from_account_info(rent_sysvar_account)?;

    if !rent.is_exempt(mint_account.lamports(), mint_account.data_len()) {
        return Err(TokenError::NotRentExempt.into());
    }

    // Initialize the mint
    initialize_mint(
        token_program.key,
        mint_account.key,
        mint_authority.key,
        None, // No freeze authority
        9,    // 9 decimal places
    )?;

    // Create a token account for the recipient
    let token_account = next_account_info(accounts_iter)?;
    let owner = next_account_info(accounts_iter)?;

    // Mint tokens to the recipient's account
    mint_to(
        token_program.key,
        mint_account.key,
        token_account.key,
        mint_authority.key,
        &[],
        1_000_000_000_000, // 1,000,000 tokens with 9 decimals
    )?;

    Ok(())
}
