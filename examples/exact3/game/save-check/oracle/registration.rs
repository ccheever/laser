// Linked only by the additional test-helper replay. The original Cargo
// test and the integrated saves replay stay byte-identical to the pin.
mod k {
    include!(env!("PORT_ABI"));
}
use std::cell::RefCell;
thread_local! { static RECORD:RefCell<Option<Vec<u8>>>=const {RefCell::new(None)}; }

fn refusal(run: impl FnOnce() -> Result<Sim, SimError> + std::panic::UnwindSafe) -> bool {
    let reply = std::panic::catch_unwind(run);
    let (tag, code, n, message) = match &reply {
        Ok(Ok(_)) => (0, "", 0, String::new()),
        Ok(Err(SimError::InitialContent(e))) => {
            (2, e.data.code, e.data.arguments.len(), e.to_string())
        }
        Ok(Err(_)) => (1, "", 0, String::new()),
        Err(_) => (3, "", 0, String::new()),
    };
    let decision = k::gsc_registration(tag, code.as_bytes(), n as u64, message.as_bytes()).unwrap();
    // Lend exactly this outcome to the original predicate, including its
    // own catch_unwind. A panic stays distinct from a typed game error.
    let stock = original::refusal(std::panic::AssertUnwindSafe(|| match reply {
        Ok(v) => v,
        Err(p) => std::panic::resume_unwind(p),
    }));
    assert_eq!(decision, stock, "tag={tag} {code:?} {n} {message:?}");
    RECORD.with_borrow_mut(|out| {
        if let Some(row) = out {
            row.extend([tag as u8, u8::from(stock)]);
            row.extend((n as u64).to_le_bytes());
            row.extend((code.len() as u32).to_le_bytes());
            row.extend((message.len() as u32).to_le_bytes());
            row.extend(code.as_bytes());
            row.extend(message.as_bytes());
        }
    });
    decision
}

fn example(code: &'static str, n: usize, text: String) -> bool {
    let e = data::refusal::Fragment::new(text, code, vec![0u64.into(); n]);
    refusal(|| Err(SimError::InitialContent(e)))
}

fn examples() {
    assert!(!refusal(|| Sim::new::<Direct>(0, 0, NOW)));
    assert!(!refusal(|| Err(SimError::DuplicateList { name: "list" })));
    for code in ["E013", "E0137", "E0138", "E01380"] {
        for n in 5..=7 {
            for text in [
                "",
                "identity",
                "list",
                "identitylist",
                "list identity",
                "identity lis",
                "dentity list",
            ] {
                example(code, n, text.into());
            }
        }
    }
}

fn generated() {
    let mut seed = 0x5ca1ab1eu32;
    let mut draw = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let mut count = 0;
    for _ in 0..1_000_000 {
        let code = match draw() % 8 {
            0 => "E0137",
            1 => "E01380",
            2 => "",
            _ => "E0138",
        };
        let n = match draw() % 4 {
            0 => (draw() % 17) as usize,
            _ => 6,
        };
        let mut text = String::new();
        for _ in 0..draw() % 12 {
            match draw() % 8 {
                0 => text.push_str("list"),
                1 => text.push_str("identity"),
                2 => text.push_str("List"),
                3 => text.push_str("identit"),
                4 => text.push('\0'),
                _ => text.push(char::from_u32(draw() % 0x110000).unwrap_or(' ')),
            }
        }
        example(code, n, text);
        count += 1;
    }
    println!("generated={count}");
}

include!("answers.rs");

fn main() {
    match std::env::args().nth(1).unwrap().as_str() {
        "generated" => generated(),
        "answer" => check_answer(
            || original::refusal(|| Err(SimError::DuplicateList { name: "list" })),
            || refusal(|| Err(SimError::DuplicateList { name: "list" })),
        ),
        case => {
            RECORD.with_borrow_mut(|v| *v = Some(vec![]));
            if case == "examples" {
                examples()
            } else {
                invoke(case)
            }
            let data = RECORD.take().unwrap();
            assert!(!data.is_empty());
            println!(
                "rows={}",
                data.iter().map(|b| format!("{b:02x}")).collect::<String>()
            );
        }
    }
}
