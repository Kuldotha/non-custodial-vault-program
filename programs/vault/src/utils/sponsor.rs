use solana_program::{
    account_info::AccountInfo,
    entrypoint::ProgramResult,
    program_error::ProgramError,
    sysvar::{rent::Rent, Sysvar},
};

use crate::error::VaultError;

/// Refuses a sponsor ledger below its rent minimum. [`hold`] only binds an account that began the
/// transaction above it: the runtime lets one that began below stay below. A ledger whose lamports
/// another open receipt holds is refused here too.
pub fn require_funded(ledger: &AccountInfo) -> ProgramResult {
    if !Rent::get()?.is_exempt(ledger.lamports(), ledger.data_len()) {
        return Err(VaultError::SponsorBelowRent.into());
    }
    Ok(())
}

/// Moves all but one lamport of the sponsor ledger onto the receipt. The runtime refuses a
/// transaction that leaves an account below its rent minimum when it began above it, so a receipt
/// has to be settled in the transaction that opened it. One lamport stays because an account at zero passes that check.
///
/// Direct lamport writes: call after the last CPI.
pub fn hold(ledger: &AccountInfo, receipt: &AccountInfo) -> ProgramResult {
    let held = ledger.lamports().checked_sub(1).ok_or(ProgramError::InsufficientFunds)?;
    transfer(ledger, receipt, held)
}

/// Gives the sponsor ledger back what [`hold`] took. It comes right before the receipt's close,
/// which zeroes the receipt's lamports without returning them; that CPI takes both accounts, so
/// the runtime sees them balanced.
pub fn release(receipt: &AccountInfo, ledger: &AccountInfo) -> ProgramResult {
    transfer(receipt, ledger, receipt.lamports())
}

fn transfer(from: &AccountInfo, to: &AccountInfo, lamports: u64) -> ProgramResult {
    **from.try_borrow_mut_lamports()? -= lamports;
    let after = to.lamports().checked_add(lamports).ok_or(ProgramError::ArithmeticOverflow)?;
    **to.try_borrow_mut_lamports()? = after;
    Ok(())
}
