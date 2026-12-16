// Execute a leaf export from a validated Laser Wasm module. The only
// memory is a single u32 output word at address zero. Reject anything
// outside the straight-line i32 subset instead of guessing its meaning.
#[inline(never)]
pub const fn invoke(body: &[u8], args: &[u32]) -> u32 {
    // At runtime keep the instruction fetches even for nullary exports.
    // In a Rust constant expression black_box is the identity.
    let code = std::hint::black_box(body);
    assert!(code[0] == 0, "unexpected Wasm locals");
    let mut pc = 1;
    let mut stack = [0u32; 8];
    let mut top = 0;
    let mut result = None;
    loop {
        let op = code[pc];
        pc += 1;
        match op {
            0x00 => panic!("Wasm unreachable"),
            0x20 => {
                // local.get with a one-byte unsigned index
                assert!(code[pc] < 128);
                stack[top] = args[code[pc] as usize];
                top += 1;
                pc += 1;
            }
            0x41 => {
                // i32.const with a one-byte signed LEB128
                let n = code[pc];
                assert!(n < 128);
                stack[top] = ((n << 1) as i8 >> 1) as u32;
                top += 1;
                pc += 1;
            }
            0x46 => {
                // i32.eq
                assert!(top >= 2);
                top -= 1;
                stack[top - 1] = (stack[top - 1] == stack[top]) as u32;
            }
            0x36 => {
                // i32.store
                assert!(top >= 2 && code[pc] <= 2 && code[pc + 1] == 0);
                pc += 2;
                top -= 2;
                assert!(stack[top] == 0);
                result = Some(stack[top + 1]);
            }
            0x0b => {
                assert!(pc == code.len() && top == 1 && stack[0] == 0);
                return result.expect("no Wasm output");
            }
            _ => panic!("unsupported Wasm opcode"),
        }
    }
}
