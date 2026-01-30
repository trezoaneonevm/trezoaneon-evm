use std::collections::BTreeMap;

use crate::executor::OwnedAccountInfo;
use solana_program::{
    account_info::{AccountInfo, IntoAccountInfo},
    entrypoint::ProgramResult,
    instruction::AccountMeta,
    program_error::ProgramError,
    pubkey::Pubkey,
};
use tpl_token::instruction::TokenInstruction;

#[rustfmt::skip]
pub fn emulate(
    instruction: &[u8],
    meta: &[AccountMeta],
    accounts: &mut BTreeMap<Pubkey, OwnedAccountInfo>,
) -> ProgramResult {
    let accounts_info = accounts
        .iter_mut()
        .map(|(key, a)| (*key, a.into_account_info()))
        .collect::<BTreeMap<Pubkey, AccountInfo>>();

    let instruction_accounts: Vec<AccountInfo> = meta
        .iter()
        .map(|a| {
            let mut info = accounts_info[&a.pubkey].clone();
            info.is_writable = a.is_writable;
            info.is_signer = a.is_signer;
            info
        })
        .collect();
    
    // tpl_token::processor::Processor::process(&tpl_token::ID, &instruction_accounts, instruction)
    let instruction = TokenInstruction::unpack(instruction)?;

    match instruction {
        TokenInstruction::InitializeMint { decimals, mint_authority, freeze_authority } => {
            tpl_token::processor::Processor::process_initialize_mint(&instruction_accounts, decimals, mint_authority, freeze_authority)
        }
        TokenInstruction::InitializeMint2 { decimals, mint_authority, freeze_authority } => {
            tpl_token::processor::Processor::process_initialize_mint2(&instruction_accounts, decimals, mint_authority, freeze_authority)
        }
        TokenInstruction::InitializeAccount => {
            tpl_token::processor::Processor::process_initialize_account(&tpl_token::ID, &instruction_accounts)
        }
        TokenInstruction::InitializeAccount2 { owner } => {
            tpl_token::processor::Processor::process_initialize_account2(&tpl_token::ID, &instruction_accounts, owner)
        }
        TokenInstruction::InitializeAccount3 { owner } => {
            tpl_token::processor::Processor::process_initialize_account3(&tpl_token::ID, &instruction_accounts, owner)
        }
        TokenInstruction::InitializeMultisig { m } => {
            tpl_token::processor::Processor::process_initialize_multisig(&instruction_accounts, m)
        }
        TokenInstruction::InitializeMultisig2 { m } => {
            tpl_token::processor::Processor::process_initialize_multisig2(&instruction_accounts, m)
        }
        TokenInstruction::Transfer { amount } => {
            tpl_token::processor::Processor::process_transfer(&tpl_token::ID, &instruction_accounts, amount, None)
        }
        TokenInstruction::Approve { amount } => {
            tpl_token::processor::Processor::process_approve(&tpl_token::ID, &instruction_accounts, amount, None)
        }
        TokenInstruction::Revoke => {
            tpl_token::processor::Processor::process_revoke(&tpl_token::ID, &instruction_accounts)
        }
        TokenInstruction::SetAuthority { authority_type, new_authority } => {
            tpl_token::processor::Processor::process_set_authority(&tpl_token::ID, &instruction_accounts, authority_type, new_authority)
        }
        TokenInstruction::MintTo { amount } => {
            tpl_token::processor::Processor::process_mint_to(&tpl_token::ID, &instruction_accounts, amount, None)
        }
        TokenInstruction::Burn { amount } => {
            tpl_token::processor::Processor::process_burn(&tpl_token::ID, &instruction_accounts, amount, None)
        }
        TokenInstruction::CloseAccount => {
            tpl_token::processor::Processor::process_close_account(&tpl_token::ID, &instruction_accounts)
        }
        TokenInstruction::FreezeAccount => {
            tpl_token::processor::Processor::process_toggle_freeze_account(&tpl_token::ID, &instruction_accounts, true)
        }
        TokenInstruction::ThawAccount => {
            tpl_token::processor::Processor::process_toggle_freeze_account(&tpl_token::ID, &instruction_accounts, false)
        }
        TokenInstruction::TransferChecked { amount, decimals } => {
            tpl_token::processor::Processor::process_transfer(&tpl_token::ID, &instruction_accounts, amount, Some(decimals))
        }
        TokenInstruction::ApproveChecked { amount, decimals } => {
            tpl_token::processor::Processor::process_approve(&tpl_token::ID, &instruction_accounts, amount, Some(decimals))
        }
        TokenInstruction::MintToChecked { amount, decimals } => {
            tpl_token::processor::Processor::process_mint_to(&tpl_token::ID, &instruction_accounts, amount, Some(decimals))
        }
        TokenInstruction::BurnChecked { amount, decimals } => {
            tpl_token::processor::Processor::process_burn(&tpl_token::ID, &instruction_accounts, amount, Some(decimals))
        }
        TokenInstruction::SyncNative => {
            tpl_token::processor::Processor::process_sync_native(&tpl_token::ID, &instruction_accounts)
        }
        _ => {
            Err!(ProgramError::InvalidInstructionData; "TPL Token: unknown instrtuction")
        }
    }
}
