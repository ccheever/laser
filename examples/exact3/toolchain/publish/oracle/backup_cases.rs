use super::*;

fn ledger(raw: &[u8], saved: &[SavedRow], event: u32, data: &[u8], emit: bool) -> bool {
    let encoded = ledger_receipt(raw);
    assert_eq!(driver::ledger_receipt(raw), encoded);
    let mut seen = None;
    let want = backed(
        event,
        SavedLedger {
            bytes: raw,
            heads: saved,
        },
        data,
        |op, kind, n| {
            assert_eq!((op, kind), ("hash", "backed-ledger"));
            assert!(seen.replace(n).is_none());
        },
    )
    .map_err(error);
    let mut actual = None;
    let got = driver::backed(
        event,
        raw,
        data,
        saved.len(),
        |i| saved[i].signature.as_bytes(),
        |n| assert!(actual.replace(n).is_none()),
    )
    .map_err(error);
    assert_eq!(want, got);
    assert_eq!(seen, actual);
    if emit {
        let tag = match &want {
            Ok(v) => *v as u32,
            Err(("toolchain.backup-pending", _, None)) => 2,
            Err(("toolchain.ledger-behind", _, None)) => 3,
            _ => unreachable!(),
        };
        let rows = saved
            .iter()
            .map(|h| h.signature.as_str())
            .collect::<Vec<_>>();
        println!(
            "{}",
            json!([
                "backed",
                event,
                raw,
                encoded.as_slice(),
                data,
                rows,
                seen,
                tag,
                want.as_ref().err()
            ])
        );
    }
    want.is_ok()
}
fn confirm(raw: &[u8], hash: &str, cut: bool, emit: bool) -> bool {
    let want = ack(raw, hash, cut);
    assert_eq!(driver::ack(raw, hash, cut), want);
    if emit {
        println!("{}", json!(["ack", raw, hash, cut, want]));
    }
    want
}
pub fn vectors() {
    let signatures = ["a", "b", "c"].map(|s| SavedRow {
        signature: s.repeat(128),
    });
    for len in [0usize, 1, 7, 55, 56, 63, 64, 65, 256, 257, 513] {
        let raw = (0..len).map(|i| i as u8).collect::<Vec<_>>();
        let current = ledger_receipt(&raw);
        ledger(&raw, &[], 0, &[], true);
        ledger(&raw, &[], 1, &[], true);
        for n in [0, 1, 7, 8, 63, 71, 72] {
            ledger(&raw, &[], 2, &current[..n], true);
        }
        for idx in [0, 6, 7, 8, 71] {
            let mut bad = current;
            bad[idx] ^= 1;
            ledger(&raw, &[], 2, &bad, true);
        }
        for n in [0, len / 2, len.saturating_sub(1)] {
            ledger(&raw, &[], 2, &ledger_receipt(&raw[..n]), true);
        }
    }
    for n in [73, 127, 128, 129] {
        ledger(b"x", &[], 2, &vec![b'a'; n], true);
    }
    for i in 0..=signatures.len() {
        for c in b"abcd" {
            ledger(b"x", &signatures[..i], 2, &[*c; 128], true);
        }
    }
    let hash = "af".repeat(32);
    let ok = format!("exact-trust-backup {hash}");
    for pre in [
        "",
        "\t",
        "\n",
        "\u{a0}",
        "\u{2009}",
        "\u{200b}",
        "\u{3000}",
        "first\r\n",
        "x",
        "first\r",
        "\0",
    ] {
        for post in [
            "",
            "\r\n",
            "\nignored",
            " ",
            "\u{0085}",
            "\u{2028}",
            "\u{feff}",
            "x",
        ] {
            confirm(format!("{pre}{ok}{post}").as_bytes(), &hash, false, true);
        }
    }
    for raw in [
        vec![],
        b"exact-trust-backup ".to_vec(),
        ok[..82].as_bytes().to_vec(),
        ok.to_uppercase().into_bytes(),
        [ok.as_bytes(), b"\n\xff"].concat(),
        [b"\xff\n".as_slice(), ok.as_bytes()].concat(),
        [ok.as_bytes(), b"\r\n\xe2\x80"].concat(),
        format!("bad\n{ok}\n{ok}").into_bytes(),
    ] {
        confirm(&raw, &hash, false, true);
    }
    confirm(ok.as_bytes(), &hash, true, true);
    for n in [65535, 65536, 65537] {
        let mut raw = vec![b' '; n - ok.len()];
        raw.extend_from_slice(ok.as_bytes());
        let want = confirm(&raw, &hash, false, false);
        assert_eq!(want, n <= 65536);
        println!("{}", json!(["ack_limit", n, ok, hash, want]));
    }
}
pub fn generated(i: usize, n: u64, t: u64) -> (usize, usize) {
    let raw = [n.to_le_bytes(), t.to_be_bytes()].concat();
    let mut receipt = ledger_receipt(&raw[..n as usize % 17]);
    if i % 4 == 0 {
        receipt[t as usize % 72] ^= 1;
    }
    let size = if i % 13 == 0 { n as usize % 72 } else { 72 };
    let saved = ledger(
        &raw,
        &[],
        if i % 9 == 0 { (t % 2) as u32 } else { 2 },
        &receipt[..size],
        false,
    );
    let hash = std::str::from_utf8(&receipt[8..]).unwrap();
    let mut line = format!("note\n  exact-trust-backup {hash}\t\r\n").into_bytes();
    if i % 3 != 0 {
        let pos = t as usize % line.len();
        line[pos] ^= (n >> 48) as u8;
    }
    (
        saved as usize,
        confirm(&line, hash, i % 19 == 0, false) as usize,
    )
}
