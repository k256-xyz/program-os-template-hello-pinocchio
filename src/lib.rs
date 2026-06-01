//! Hello world — Pinocchio program.
//!
//! A k256 Program OS starter built on [Pinocchio](https://github.com/anza-xyz/pinocchio)
//! — the optimized, low-overhead direction. The `entrypoint!` macro wires up the
//! program entrypoint, global allocator and panic handler.

use pinocchio::{entrypoint, AccountView, Address, ProgramResult};
use solana_program_log::log;

entrypoint!(process_instruction);

pub fn process_instruction(
    _program_id: &Address,
    _accounts: &mut [AccountView],
    _instruction_data: &[u8],
) -> ProgramResult {
    log("hello from k256 Program OS — Pinocchio program");
    Ok(())
}
