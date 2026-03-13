use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint,
    entrypoint::ProgramResult,
    msg,
    program_error::ProgramError,
    pubkey::Pubkey,
};

/// Define the type of state stored in accounts
#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct GreetingAccount {
    /// number of greetings
    pub counter: u32,
}

// Declare and export the program's entrypoint
entrypoint!(process_instruction);

// Program entrypoint's implementation
pub fn process_instruction(
    program_id: &Pubkey, // Public key of the account the hello world program was loaded into
    accounts: &[AccountInfo], // The account to say hello to
    _instruction_data: &[u8], // Ignored, all helloworld instructions are hellos
) -> ProgramResult {
    msg!("Hello World Rust program entrypoint");

    // Iterating accounts is safer than indexing
    let accounts_iter = &mut accounts.iter();

    // Get the account to say hello to
    let account = next_account_info(accounts_iter)?;

    // The account must be owned by the program in order to modify its data
    if account.owner != program_id {
        msg!("Greeted account does not have the correct program id");
        return Err(ProgramError::IncorrectProgramId);
    }

    // Increment and store the number of times the account has been greeted
    let mut greeting_account = GreetingAccount::try_from_slice(&account.data.borrow())?;
    greeting_account.counter += 1;
    greeting_account.serialize(&mut *account.data.borrow_mut())?;

    msg!("Greeted {} time(s)!", greeting_account.counter);

    Ok(())
}use anchor_lang::prelude::*;

declare_id!("11111111111111111111111111111111");

#[program]
pub mod perrerachain {
    use super::*;

    // CREATE
    pub fn crear_perro(ctx: Context<CrearPerro>, nombre: String, edad: u8, raza: String) -> Result<()> {
        let perro = &mut ctx.accounts.perro;
        perro.nombre = nombre;
        perro.edad = edad;
        perro.raza = raza;
        Ok(())
    }

    // UPDATE
    pub fn actualizar_perro(ctx: Context<ActualizarPerro>, nombre: String, edad: u8, raza: String) -> Result<()> {
        let perro = &mut ctx.accounts.perro;
        perro.nombre = nombre;
        perro.edad = edad;
        perro.raza = raza;
        Ok(())
    }

    // DELETE
    pub fn eliminar_perro(_ctx: Context<EliminarPerro>) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct CrearPerro<'info> {
    #[account(init, payer = usuario, space = 8 + 100)]
    pub perro: Account<'info, Perro>,

    #[account(mut)]
    pub usuario: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ActualizarPerro<'info> {
    #[account(mut)]
    pub perro: Account<'info, Perro>,
}

#[derive(Accounts)]
pub struct EliminarPerro<'info> {
    #[account(mut, close = usuario)]
    pub perro: Account<'info, Perro>,

    #[account(mut)]
    pub usuario: Signer<'info>,
}

#[account]
pub struct Perro {
    pub nombre: String,
    pub edad: u8,
    pub raza: String,
}