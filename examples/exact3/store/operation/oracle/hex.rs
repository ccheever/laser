include!(concat!(env!("S"), "/abi/op.rs"));
use exact_operation::CommitReceipt;
use exact_operation::form::{Builder, Form, Instruction, Kind, Refusal, Type};
include!("refusal.rs");
fn main() {
    for i in 0..=255u8 {
        let bytes = [i; 32];
        let mut text = [0; 64];
        assert!(ffi::op_to_hex(&bytes, &mut text).unwrap());
        assert_eq!(text, CommitReceipt(bytes).to_hex());
        for candidate in [
            &text[..],
            &text[..63],
            &text.to_ascii_uppercase()[..],
            &[i & 127; 64][..],
        ] {
            let mut dst = [42; 32];
            let expected = CommitReceipt::from_hex(std::str::from_utf8(candidate).unwrap());
            let ok = ffi::op_from_hex(candidate, &mut dst).unwrap();
            assert_eq!(ok.then_some(CommitReceipt(dst)), expected);
            if !ok {
                assert_eq!(dst, [42; 32]);
            }
        }
    }
    println!("hex: 256 encodes + 1024 decodes");
    generated();
}

// Exercise the raw byte entry points outside the smaller three-arm replay.
// Seed, ordinal and input are enough to reproduce the first mismatch.
fn generated() {
    let mut state = 0x5c64_de71_0010_3001_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut copied = [0; 24900];
    let mut cache = [0; 97];
    let mut complete = 0;
    let max = "x".repeat(256);
    let texts = ["", "a\n\0b", "é界𐐷", &max];
    for i in 0..1_000_000 {
        let mut raw = [0; 32];
        for word in raw.chunks_mut(8) {
            word.copy_from_slice(&next().to_le_bytes());
        }
        let mut digits = CommitReceipt(raw).to_hex();
        let j = (next() % 64) as usize;
        match i % 5 {
            0 => digits.make_ascii_uppercase(),
            1 => digits[j] = b'+',
            2 => digits[j] = raw[0] & 127,
            3 => digits[j] = b'G',
            _ => {}
        }
        let rust = CommitReceipt::from_hex(std::str::from_utf8(&digits).unwrap());
        let mut dst = [42; 32];
        let ok = ffi::op_from_hex(&digits, &mut dst).unwrap_or_else(|e| panic!("{i} {digits:?} {e:?}"));
        assert_eq!(ok.then_some(CommitReceipt(dst)), rust, "{i} {digits:?}");
        if !ok {
            assert_eq!(dst, [42; 32], "{i} {digits:?}");
        }

        let mut builder = Builder::new(&[], 1);
        let text = texts[(raw[0] % 4) as usize];
        for op in [
            Instruction::Text(text),
            Instruction::Int(next() as i64),
            Instruction::Key {
                collection: next() as u16, arity: 2, slot: 0, absent: 0,
            },
            Instruction::Bool(raw[1] % 2 != 0),
            Instruction::Require { code: 0 },
        ] {
            builder.push(op).unwrap();
        }
        let mut data = builder.finish().unwrap();
        let at = next() as usize % data.len();
        match i % 7 {
            0 => data[16] = (i / 7) as u8,
            1 => data.truncate(at),
            2 => data[at] ^= raw[2],
            3 => data.push(raw[3]),
            4 if !text.is_empty() => data[19] = 0xff,
            _ => {}
        }
        let want = Form::decode(&data).err().map_or(0, error);
        let check = |answer| assert_eq!(answer, Ok(want), "{i} {data:?}");
        check(ffi::op_finish(&data));
        check(ffi::op_checked(&data, &mut copied, &mut cache));
        if want == 0 {
            assert_eq!(copied[..data.len()], data, "{i} {data:?}");
        }
        copied[..data.len()].fill(0xa5);
        check(ffi::op_rebuild(&data, &mut copied));
        if want == 0 {
            assert_eq!(copied[..data.len()], data, "{i} {data:?}");
        }
        complete += 1;
    }
    println!("generated: {complete} forms + {complete} receipts");
}
