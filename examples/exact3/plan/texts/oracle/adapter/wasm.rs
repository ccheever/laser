// Scalar Wasm interpreter for the const ABI. The build resolves branches,
// leaving the original numeric instructions, locals and data segment.
include!("program.rs");

pub(crate) struct Program<const N: usize>(&'static [(u8, u64)]);

impl<const N: usize> Program<N> {
    pub(crate) const fn run(&self, args: [u64; N]) -> u64 {
        let mut locals = [0u64; 16];
        locals.split_at_mut(N).0.copy_from_slice(&args);
        // The last parameter is a pointer to a single output word at 0.
        let mut result = None;
        let mut stack = [0u64; 16];
        let (mut sp, mut pc) = (0, 0);
        while pc < self.0.len() {
            let (op, imm) = self.0[pc];
            let k = imm as usize;
            pc += 1;
            match op {
                0x0c => pc = k,
                0x0d => {
                    sp -= 1;
                    if stack[sp] != 0 {
                        pc = k;
                    }
                }
                0x0e => {
                    sp -= 1;
                    let i = stack[sp] as usize;
                    pc += if i < k { i } else { k };
                }
                0x1b => {
                    sp -= 2;
                    if stack[sp + 1] == 0 {
                        stack[sp - 1] = stack[sp];
                    }
                }
                0x20 | 0x41 | 0x42 => {
                    stack[sp] = if op == 0x20 { locals[k] } else { imm };
                    sp += 1;
                }
                0x21 | 0x22 => {
                    locals[k] = stack[sp - 1];
                    if op == 0x21 {
                        sp -= 1;
                    }
                }
                0x29 => {
                    let i = stack[sp - 1] as usize + k - BASE;
                    let mut b = [0; 8];
                    b.copy_from_slice(DATA.split_at(i).1.split_at(8).0);
                    stack[sp - 1] = u64::from_le_bytes(b);
                }
                0x37 => {
                    sp -= 2;
                    assert!(stack[sp] + imm == 0);
                    result = Some(stack[sp + 1]);
                }
                0x50 => stack[sp - 1] = (stack[sp - 1] == 0) as u64,
                0xa7 | 0xad => stack[sp - 1] &= 0xffff_ffff,
                _ => {
                    sp -= 1;
                    let (a, b) = (stack[sp - 1], stack[sp]);
                    stack[sp - 1] = match op {
                        0x51 => (a == b) as u64,
                        0x52 => (a != b) as u64,
                        0x54 => (a < b) as u64,
                        0x56 => (a > b) as u64,
                        0x58 => (a <= b) as u64,
                        0x5a => (a >= b) as u64,
                        0x6a => (a as u32).wrapping_add(b as u32) as u64,
                        0x71 | 0x83 => a & b,
                        0x74 => (a as u32).wrapping_shl(b as u32) as u64,
                        0x7c => a.wrapping_add(b),
                        0x7d => a.wrapping_sub(b),
                        0x85 => a ^ b,
                        0x86 => a.wrapping_shl(b as u32),
                        0x88 => a.wrapping_shr(b as u32),
                        _ => panic!("unsupported Wasm instruction"),
                    };
                }
            }
        }
        assert!(sp == 1 && stack[0] == 0, "Laser ABI trap");
        result.unwrap()
    }
}
