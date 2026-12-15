// The private helpers are the unedited modules staged beside this driver.
#![allow(dead_code)]
mod error;
use contract_syntax::Span;

fn op<T: TryFrom<usize> + Into<u64>>(n: usize) {
    let width = std::mem::size_of::<T>() * 8;
    let (status, value) = match error::operand::<T>(n, Span::default(), |m| format!("past {m}")) {
        Ok(v) => (0, v.into()),
        Err(e) => {
            assert_eq!(e.id, contract_lower::OPERAND_LIMIT);
            (1, e.message.strip_prefix("past ").unwrap().parse().unwrap())
        }
    };
    println!("operand\t{width}\t{n}\t{status}\t{value}");
}

fn main() {
    println!("identity\t{}", contract_lower::compiler_identity());
    // error.rs inline test uses u16::MAX, its successor, 1 << 32,
    // and two consecutive binds starting at 65_534.
    let mut seed = 0x1245_1139_u32;
    for n in [0, 1, 254, 255, 256, 65_534, 65_535, 65_536, (1 << 32) - 1, 1 << 32, usize::MAX]
        .into_iter().chain((0..12).map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed as usize
        }))
    {
        op::<u8>(n);
        op::<u16>(n);
        op::<u32>(n);
        op::<u64>(n);
    }
    for mut locals in [0, 1, 32767, 65534] {
        for _ in 0..2 {
            let before = locals;
            let at = error::next_local(&mut locals, Span::default()).map(u32::from).unwrap_or(u32::MAX);
            println!("local\t{before}\t{at}\t{locals}");
        }
    }
}
