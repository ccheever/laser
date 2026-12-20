#![crate_type = "lib"]
core::arch::global_asm!(concat!(
    ".text\n.p2align 6\n.globl _expert_flowline\n.no_dead_strip _expert_flowline\n_expert_flowline:\n",
    include_str!("expert.s")
));
