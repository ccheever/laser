// Receipt decoding and row loans stay at the provider boundary.
#[derive(serde::Deserialize)]
#[serde(untagged)]
enum Receipt {
    State(EvolutionManifest),
    Native(exact_module_schema::local::Release),
}
fn push_read(path: &Path) -> Result<Receipt, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    serde_json::from_slice(&bytes).map_err(|e| e.to_string())
}
fn push_manifest(buf: &mut Vec<u8>, m: &EvolutionManifest) {
    use exact_delivery::VersionRange;
    fn word(b: &mut Vec<u8>, v: u32) {
        b.extend(v.to_le_bytes())
    }
    fn range(b: &mut Vec<u8>, r: VersionRange) {
        word(b, r.min_reader_version);
        word(b, r.written_version)
    }
    fn opt(b: &mut Vec<u8>, v: Option<VersionRange>) {
        word(b, v.is_some() as u32);
        range(b, v.unwrap_or(VersionRange::new(0, 0)))
    }
    range(buf, m.byte_store);
    opt(buf, m.game_save);
    word(buf, m.collections.len().try_into().unwrap());
    for (name, r) in &m.collections {
        word(buf, name.len().try_into().unwrap());
        buf.extend(name.as_bytes());
        word(buf, r.sourced as u32);
        buf.extend(r.shape_digest.to_le_bytes());
        range(buf, r.shape);
        opt(buf, r.outbox_ops);
    }
}
fn push_packet(op: usize, left: &Receipt, right: &Receipt) -> Vec<u8> {
    use push_schema::Loan;
    use Receipt::*;
    match (op, left, right) {
        (3, State(a), State(b)) => {
            let mut bytes = vec![0; 12];
            bytes[0] = 1;
            push_manifest(&mut bytes, a);
            let offset = u32::try_from(bytes.len()).unwrap();
            bytes[4..8].copy_from_slice(&offset.to_le_bytes());
            push_manifest(&mut bytes, b);
            bytes
        }
        (4, Native(a), Native(b)) => (a, b).ms_bytes(),
        _ => unreachable!(),
    }
}
fn push_diagnostic(r: &mut Reader) -> Diagnostic {
    let id = exact_diag::catalog::find(&r.text()).unwrap().id;
    let mut d = Diagnostic::new(id, r.text());
    if r.num() != 0 {
        d = d.actual(r.text());
    }
    let level = match r.num() {
        0 => return d,
        1 => Applicability::None,
        2 => Applicability::PossiblyWrong,
        _ => unreachable!(),
    };
    let title = r.text();
    d.fix(Fix::command(title, level, (0..r.num()).map(|_| r.text())))
}
fn push_driver(
    req: &Request,
    mut trace: impl FnMut(&[u32], &[String; 2], &[u8], usize),
) -> Outcome {
    let profile = req.string("profile");
    let paths = [req.path("recovery"), req.path("candidate")];
    let names = paths.each_ref().map(|p| {
        p.as_deref()
            .unwrap_or_else(|| Path::new(""))
            .to_string_lossy()
    });
    let mut info = [
        profile.is_some() as u32,
        req.flag("check") as u32,
        paths[0].is_some() as u32,
        paths[1].is_some() as u32,
        0,
        0,
        0,
    ];
    let mut receipts = [None, None];
    let mut errors = [String::new(), String::new()];
    let mut packet = Vec::new();
    let raw = profile.unwrap_or("");
    let mut words = vec![0; raw.len() + 10];
    let mut stage = vec![0; 512];
    let mut parsed = vec![0; 512];
    let mut verdict = vec![0; 512];
    let mut bytes = vec![0; 512];
    loop {
        let n = k::xcli_push(
            &info,
            raw.as_bytes(),
            names[0].as_bytes(),
            names[1].as_bytes(),
            errors[0].as_bytes(),
            errors[1].as_bytes(),
            &packet,
            &mut words,
            &mut stage,
            &mut parsed,
            &mut verdict,
            &mut bytes,
        )
        .unwrap();
        if n == -1 {
            let size = bytes.len() * 2;
            for buf in [&mut bytes, &mut stage, &mut parsed, &mut verdict] {
                buf.resize(size, 0)
            }
            continue;
        }
        let mut r = Reader(&bytes[..usize::try_from(n).unwrap()]);
        let op = r.num();
        trace(&info, &errors, &packet, op);
        match op {
            1 | 2 => {
                let i = op - 1;
                assert_eq!(info[4 + i], 0);
                match push_read(paths[i].as_deref().unwrap()) {
                    Ok(value) => {
                        info[4 + i] = match &value {
                            Receipt::State(_) => 2,
                            Receipt::Native(_) => 3,
                        };
                        receipts[i] = Some(value);
                    }
                    Err(e) => {
                        errors[i] = e;
                        info[4 + i] = 1;
                    }
                }
            }
            3 | 4 => {
                assert_eq!(info[6], 0);
                packet = push_packet(
                    op,
                    receipts[0].as_ref().unwrap(),
                    receipts[1].as_ref().unwrap(),
                );
                info[6] = 1;
            }
            0 | 5 | 6 => {
                let mut out = if op == 0 {
                    Outcome::default()
                } else {
                    let size = r.num();
                    Outcome::new(serde_json::from_slice(r.take(size)).unwrap(), r.text())
                };
                if op != 5 {
                    out.findings.push(push_diagnostic(&mut r))
                }
                assert!(r.0.is_empty());
                return out;
            }
            _ => unreachable!(),
        }
        assert!(r.0.is_empty());
    }
}
pub fn push(request: &Request) -> Outcome {
    push_driver(request, |_, _, _, _| {})
}
