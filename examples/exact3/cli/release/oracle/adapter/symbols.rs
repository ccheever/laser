fn symbol_refusal(r: &mut Reader) -> Outcome {
    let id = exact_diag::catalog::find(&r.text()).unwrap().id;
    let out = Outcome::refused(vec![Diagnostic::new(id, r.text())]);
    assert!(r.0.is_empty());
    out
}
fn symbol_places(rows: &[exact_delivery::SymbolLocation]) -> Vec<u8> {
    fn text(buf: &mut Vec<u8>, s: &str) {
        buf.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        buf.extend(s.as_bytes())
    }
    let mut b = Vec::new();
    for v in rows {
        text(&mut b, &v.file);
        b.extend(v.line.to_le_bytes());
        b.extend(v.column.to_le_bytes());
        b.extend((v.symbol.is_some() as u32).to_le_bytes());
        text(&mut b, v.symbol.as_deref().unwrap_or_default());
    }
    b
}

fn symbol_resolve(
    record: &FaultRecord,
    archive: &SymbolArchive,
    mut trace: impl FnMut(&[u32], &symbol_packet::SiteInput, &[u8], usize),
) -> Outcome {
    let mut s = symbol_packet::SiteInput::from(record, archive);
    let id = &record.identity;
    let mut request = 0;
    let mut places = Vec::new();
    let mut slots = vec![0; s.ids.len()];
    let mut tmp = vec![0; 128];
    let mut d = vec![0; 256];
    loop {
        let info = [s.kind, s.module, s.reason, s.exits, request];
        let n = k::xcli_symbols(
            &info,
            &s.ids,
            s.number,
            id.release_id.as_bytes(),
            s.code.as_bytes(),
            id.bundle_digest.as_bytes(),
            id.binary_digest.as_bytes(),
            archive.bundle_digest.as_bytes(),
            archive.binary_digest.as_bytes(),
            &s.keys,
            &places,
            &mut slots,
            &mut tmp,
            &mut d,
        )
        .unwrap();
        if n == -1 {
            tmp.resize(tmp.len() * 2, 0);
            d.resize(d.len() * 2, 0);
            continue;
        }
        let mut r = Reader(&d[..usize::try_from(n).unwrap()]);
        let op = r.num();
        trace(&info, &s, &places, op);
        match op {
            0 => return symbol_refusal(&mut r),
            3 => {
                let size = r.num();
                return Outcome::new(
                    serde_json::from_slice(r.take(size)).unwrap(),
                    std::str::from_utf8(r.0).unwrap().to_owned(),
                );
            }
            11..=14 => {
                assert!(r.0.is_empty());
                assert_eq!(request, 0);
                request = op as u32 - 10;
                s.load(request, record, archive);
                places = symbol_places(&s.locations);
                slots.resize(s.ids.len() + s.locations.len(), 0);
            }
            _ => unreachable!(),
        }
    }
}
fn symbol_driver(
    req: &Request,
    mut reads: impl FnMut(u32, &str, usize),
    mut trace: impl FnMut(&FaultRecord, &SymbolArchive, &[u32], &symbol_packet::SiteInput, &[u8], usize),
) -> Outcome {
    let target = req.target.as_deref();
    let archive = req.path("symbols");
    let fault = target.unwrap_or_default();
    let file = archive
        .as_deref()
        .unwrap_or_else(|| Path::new(""))
        .to_string_lossy();
    let mut phase = 0;
    let mut record = None;
    let mut error = String::new();
    let mut d = vec![0; 256];
    loop {
        let n = k::xcli_symbolicate(
            fault.as_bytes(),
            file.as_bytes(),
            error.as_bytes(),
            target.is_some(),
            archive.is_some(),
            phase,
            &mut d,
        )
        .unwrap();
        if n == -1 {
            d.resize(d.len() * 2, 0);
            continue;
        }
        let mut r = Reader(&d[..usize::try_from(n).unwrap()]);
        let op = r.num();
        reads(phase, &error, op);
        match op {
            0 => return symbol_refusal(&mut r),
            1 => {
                assert_eq!(phase, 0);
                match std::fs::read(req.cwd.join(fault))
                    .map_err(|e| e.to_string())
                    .and_then(|b| serde_json::from_slice(&b).map_err(|e| e.to_string()))
                {
                    Ok(value) => {
                        record = Some(value);
                        phase = 2;
                    }
                    Err(e) => {
                        phase = 1;
                        error = e;
                    }
                }
            }
            2 => {
                assert_eq!(phase, 2);
                match std::fs::read(archive.as_ref().unwrap())
                    .map_err(|e| e.to_string())
                    .and_then(|b| serde_json::from_slice(&b).map_err(|e| e.to_string()))
                {
                    Ok(value) => {
                        let f = record.as_ref().unwrap();
                        return symbol_resolve(f, &value, |info, s, places, op| {
                            trace(f, &value, info, s, places, op)
                        });
                    }
                    Err(e) => {
                        phase = 3;
                        error = e;
                    }
                }
            }
            _ => unreachable!(),
        }
        assert!(r.0.is_empty());
    }
}
pub fn symbolicate(request: &Request) -> Outcome {
    symbol_driver(request, |_, _, _| {}, |_, _, _, _, _, _| {})
}
