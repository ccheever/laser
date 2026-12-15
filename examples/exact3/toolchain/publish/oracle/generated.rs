use super::*;
pub fn run() {
    let seed = 0x7075626c69736821u64;
    let mut x = seed;
    let mut rand = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let mut hits = [0; 27];
    let mut trials = 0;
    let valid = "abcde012".repeat(8);
    let mut bytes = [b'x'; 521];
    let mut cmd = Command {
        command: "cargo".into(),
        units: vec![],
        status: "passed".into(),
        exit_code: None,
        execution: ExecutionKind::Artifacts,
        artifact_sha256: None,
        capability_scope: String::new(),
    };
    for i in 0..1_000_000 {
        let n = rand();
        let t = rand();
        let (saved, ack) = backup_cases::generated(i as usize, n, t);
        trials += 1;
        hits[23] += check_durable::compare(n, t) as usize;
        hits[24] += check_headlog::compare(n, t) as usize;
        hits[25] += check_held::compare(n, t) as usize;
        hits[26] += check_staged::compare(n, t) as usize;
        hits[22] += check_trustledger::compare(n, t) as usize;
        hits[21] += check_install::compare(n, t) as usize;
        hits[20] += check_signer::compare(n, t) as usize;
        hits[19] += check_reader::compare(n, t) as usize;
        hits[18] += check_pages::compare(n, t) as usize;
        hits[17] += check_record::compare(n,t,i as u64) as usize;
        hits[16] += legs::generated(i as usize,n,t);
        hits[14] += saved;
        hits[15] += ack;
        hits[0] += sequence(if i % 31 == 0 { u64::MAX } else { n }, false) as usize;
        let pos = n as usize % 521;
        if n & 1024 != 0 {
            bytes[pos] = 10;
        }
        hits[1] += frame(&bytes[..(t % 522) as usize], false) as usize;
        bytes[pos] = b'x';
        let rows = (n % 5) as usize;
        hits[2] += row(
            rows,
            rows as u64 + t % 3,
            "a",
            if n & 8 == 0 { "a" } else { "ab" },
            false,
        ) as usize;
        let text = match i % 5 {
            0 => format!("0{n}"),
            1 => format!("{n}0"),
            2 => format!("{n}x"),
            _ => n.to_string(),
        };
        hits[3] += age(&text, false) as usize;
        let prefix = match t % 3 {
            0 => "automated:",
            1 => "signed-head:",
            _ => "auto:",
        };
        hits[4] += freshness(&format!("{prefix}{text}"), false) as usize;
        let mut args = vec![String::new(); 1 + (t % 12) as usize];
        args[0] = [
            "--trust-init",
            "--trust-rotate-root",
            "--withdraw",
            "--backup",
            "--repair-head",
            "pack",
        ][(n % 6) as usize]
            .into();
        let j = [3, 4, 6, 8][(n >> 11) as usize % 4];
        if j < args.len() {
            args[j] = "--trust-bridge".into();
        }
        hits[5] += dispatch(&args, false) as usize;
        let v = [n, t, n.rotate_left(7), t.rotate_left(9)];
        let h = [n as u8, t as u8, (n >> 8) as u8];
        let a = checkpoint(v, h, n & 8 != 0);
        let mut w = v;
        let mut k = h;
        let j = (t % 4) as usize;
        w[j] = w[j].wrapping_add((n % 3).wrapping_sub(1));
        if j < 3 && t & 64 != 0 {
            k[j] ^= 1;
        }
        let mut b = checkpoint(w, k, t & 16 != 0);
        if t % 13 == 1 {
            b.domain.push('x');
        }
        if t % 13 == 2 {
            b.channel.clear();
        }
        hits[6] += high(&a, &b, false) as usize;
        let hs = format!("{n:016x}{t:016x}");
        hits[7] += hex_check(&hs, if t & 128 == 0 { hs.len() } else { 31 }, false) as usize;
        cmd.execution = if i % 2 == 0 {
            ExecutionKind::Artifacts
        } else {
            ExecutionKind::Shell
        };
        cmd.exit_code = match n % 3 {
            0 => None,
            1 => Some(0),
            _ => Some(-1),
        };
        cmd.artifact_sha256 = match t % 3 {
            0 => None,
            1 => Some(valid.clone()),
            _ => Some(hs),
        };
        hits[8] += command(&cmd, false) as usize;
        hits[9] += backup(&text, &valid[..(t % 65) as usize], false) as usize;
        hits[13] += stage_cases::one(
            2 + (t % 5) as u32,
            (n % 15) as u32,
            (n >> 16) as usize % 45,
            false,
        ) as usize;
        hits[12] += receipts::generated(i as u64, n, t) as usize;
        hits[11] += bridge(n, t, false) as usize;
        hits[10] += name(((n as u128) << 64 | t as u128).to_le_bytes(), false) as usize;
    }
    for (kind, ok) in [
        "sequence",
        "line",
        "accept",
        "age",
        "freshness",
        "action",
        "floor",
        "hex",
        "command",
        "backup",
        "name",
        "clock",
        "receipt",
        "stage",
        "backed",
        "ack",
        "legs",
        "record_path",
        "pages",
        "reader",
        "signer",
        "install",
        "trustledger",
        "durable",
        "headlog",
        "held",
        "staged",
    ]
    .into_iter()
    .zip(hits)
    {
        println!(
            "{}",
            json!({"kind":kind,"ok":ok,"refused":trials-ok,"seed":seed})
        );
    }
}
