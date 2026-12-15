// A fast, checked mutation harness. Link the same Pilot and K front end
// as the installed compiler. This never elides a runtime check.
use laser_pilot::{ExecOutcome, PilotState, Val};
fn word(b: &[u8]) -> u32 {
    u32::from_le_bytes(b[..4].try_into().unwrap())
}
fn main() {
    let mut args = std::env::args().skip(1);
    let source = std::fs::read_to_string(args.next().unwrap()).unwrap();
    let beam = laser_syntax::compact::lower(&source).unwrap();
    let module = laser_ir::elaborate_source("analysis", &beam);
    assert!(!module.has_errors(), "{:?}", module.diagnostics);
    let prod = std::env::var("PA_PRODUCTION").as_deref() == Ok("1");
    for function in &module.functions {
        if function.name.starts_with("test_pa_") {
            assert_eq!(
                PilotState::new(&module, 5_000_000).eval_fn(&function.name, &mut []),
                ExecOutcome::Return(Val::Bool(true)),
                "{}",
                function.name
            );
        }
    }
    for name in args {
        let f = format!("pa_{name}");
        let mut data = std::fs::read(format!("oracle/{name}.bin")).unwrap();
        if let Ok(p) = std::fs::read(format!("oracle/{name}.panic")) {
            data.extend(p)
        }
        let mut b = data.as_slice();
        let mut index = 0;
        while !b.is_empty() {
            let op = word(b);
            let n = word(&b[4..]) as usize;
            let m = word(&b[8..]) as usize;
            let input = &b[12..12 + n];
            let mut answer = &b[12 + n..12 + n + m];
            if prod && (op == 2 || op == 6) {
                answer = &[0]
            }
            let expect = match op >> 30 {
                2 => 0xfffffffe,
                1 => 0xfffffffd,
                _ => u32::try_from(m).unwrap(),
            };
            let mut size = 128usize.max(m);
            loop {
                let mut a = [
                    Val::Int((op & 0x3fffffff).into()),
                    Val::Bytes(input.to_vec()),
                    Val::Bytes(vec![0; size]),
                    Val::Slice(vec![Val::Int(0); size]),
                ];
                let result = PilotState::new(&module, 1_000_000).eval_fn(&f, &mut a);
                if result == ExecOutcome::Return(Val::Int(4294967295)) && size < 4096 {
                    size = (size * 2).min(4096);
                    continue;
                }
                assert_eq!(
                    result,
                    ExecOutcome::Return(Val::Int(expect.into())),
                    "{name} #{index}"
                );
                let Val::Bytes(bytes) = &a[2] else {
                    panic!("output is not bytes")
                };
                assert_eq!(&bytes[..m], answer, "{name} #{index}");
                break;
            }
            b = &b[12 + n + m..];
            index += 1;
        }
        println!("{name}: {index}");
    }
}
