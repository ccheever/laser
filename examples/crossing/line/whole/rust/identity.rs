#![no_std]
// Identity control only. This assembles Gold verbatim with Rust's assembler.
// Keep the same C symbols as Gold unless renamed after compilation.
core::arch::global_asm!(include_str!("../../gold/asm.S"), options(raw));
