fn symbol_refusal(r: &mut Reader) -> Outcome {
    let id = exact_diag::catalog::find(&r.text()).unwrap().id;
    let out = Outcome::refused(vec![Diagnostic::new(id, r.text())]);
    assert!(r.0.is_empty());
    out
}
// Borrow strings and fault IDs directly from the Delivery completion.
// The byte columns are caller-supplied storage owned by the K encoder.
struct SiteInput<'a> {
    kind: u32,
    module: u32,
    ids: &'a [u32],
    code: &'a str,
    number: u64,
    reason: u32,
    exits: u32,
    keys: Vec<u8>,
}
impl<'a> SiteInput<'a> {
    fn borrow(record: &'a FaultRecord) -> Self {
        use exact_delivery::FaultKind::*;
        use std::slice::from_ref;
        let (kind, module, ids, code, number, reason, exits) = match &record.fault {
            ContractPlanSite {
                site_id,
                refusal_code,
            } => (0, 0, from_ref(site_id), refusal_code.as_str(), 0, 0, 0),
            IbexBytecode {
                module_id,
                bytecode_offsets,
                error_code,
            } => (
                1,
                *module_id,
                bytecode_offsets.as_slice(),
                error_code.as_str(),
                0,
                0,
                0,
            ),
            RustPanic { file_id, .. } => (2, 0, from_ref(file_id), "", 0, 0, 0),
            GameFatal {
                frame,
                site_id,
                code,
            } => (3, 0, from_ref(site_id), code.as_str(), *frame, 0, 0),
            OtaRollback(ev) => (
                4,
                0,
                &[][..],
                "",
                ev.demoted_release.sequence,
                ev.reason as u32,
                ev.abnormal_exit_count,
            ),
        };
        Self {
            kind,
            module,
            ids,
            code,
            number,
            reason,
            exits,
            keys: Vec::new(),
        }
    }
}

fn symbol_table(
    table: u32,
    record: &FaultRecord,
    archive: &SymbolArchive,
    keys: &mut Vec<u8>,
    places: &mut Vec<u8>,
) -> usize {
    let mut sizes = [0; 3];
    let mut send =
        |id: u32, name: &str, file: &str, line: u32, column: u32, symbol: Option<&str>| loop {
            let status = k::xcli_archive_site(
                table,
                id,
                name.as_bytes(),
                file.as_bytes(),
                line,
                column,
                symbol.is_some(),
                symbol.unwrap_or_default().as_bytes(),
                &mut sizes,
                keys,
                places,
            )
            .unwrap();
            match status {
                0 => return,
                1 => symbol_grow(keys),
                2 => symbol_grow(places),
                _ => unreachable!(),
            }
        };
    match table {
        1 | 4 => {
            let rows = if table == 1 {
                &archive.plan_sites
            } else {
                &archive.game_sites
            };
            for (id, v) in rows {
                send(*id, "", &v.file, v.line, v.column, v.symbol.as_deref());
            }
        }
        2 => {
            for (name, v) in &archive.ibex_offsets {
                send(0, name, &v.file, v.line, v.column, v.symbol.as_deref());
            }
        }
        3 => {
            let exact_delivery::FaultKind::RustPanic { line, column, .. } = &record.fault else {
                unreachable!()
            };
            for (id, file) in &archive.rust_files {
                send(*id, "", file, *line, *column, None);
            }
        }
        _ => unreachable!(),
    }
    keys.truncate(sizes[0] as usize);
    places.truncate(sizes[1] as usize);
    sizes[2] as usize
}

fn symbol_grow(bytes: &mut Vec<u8>) {
    let n = bytes.len().saturating_mul(2).clamp(128, u32::MAX as usize);
    assert!(n > bytes.len());
    bytes.resize(n, 0);
}

fn symbol_resolve(
    record: &FaultRecord,
    archive: &SymbolArchive,
    mut trace: impl FnMut(&[u32], &SiteInput, &[u8], usize),
) -> Outcome {
    let mut s = SiteInput::borrow(record);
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
            s.ids,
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
            symbol_grow(&mut tmp);
            symbol_grow(&mut d);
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
                let count = symbol_table(request, record, archive, &mut s.keys, &mut places);
                slots.resize(s.ids.len() + count, 0);
            }
            _ => unreachable!(),
        }
    }
}
fn symbol_driver(
    req: &Request,
    mut reads: impl FnMut(u32, &str, usize),
    mut trace: impl FnMut(&FaultRecord, &SymbolArchive, &[u32], &SiteInput, &[u8], usize),
) -> Outcome {
    let target = req.target.as_deref();
    let archive = req.path("symbols");
    let fault = target.unwrap_or_default();
    let file = archive
        .as_deref()
        .unwrap_or_else(|| Path::new(""))
        .to_string_lossy();
    let mut state = k::XcliFaultAndArchive {
        fault_path: if target.is_some() { 4 } else { 0 },
        archive_path: if archive.is_some() { 8 } else { 0 },
        ..Default::default()
    };
    let mut symbols = None;
    let mut record = None;
    let mut error = String::new();
    let mut d = vec![0; 256];
    loop {
        let n = k::xcli_symbolicate(
            fault.as_bytes(),
            file.as_bytes(),
            error.as_bytes(),
            state.fault_path != 0,
            state.archive_path != 0,
            state.phase,
            &mut d,
        )
        .unwrap();
        if n == -1 {
            symbol_grow(&mut d);
            continue;
        }
        let mut r = Reader(&d[..usize::try_from(n).unwrap()]);
        let op = r.num();
        reads(state.phase, &error, op);
        match op {
            0 => return symbol_refusal(&mut r),
            1 => {
                assert_eq!(state.phase, 0);
                match std::fs::read(req.cwd.join(fault))
                    .map_err(|e| e.to_string())
                    .and_then(|b| serde_json::from_slice(&b).map_err(|e| e.to_string()))
                {
                    Ok(value) => {
                        record = Some(value);
                        assert!(k::xcli_archive_advance(&mut state, 12, false).unwrap());
                    }
                    Err(e) => {
                        assert!(k::xcli_archive_advance(&mut state, 20, true).unwrap());
                        error = e;
                    }
                }
            }
            2 => {
                assert_eq!(state.phase, 2);
                match std::fs::read(archive.as_ref().unwrap())
                    .map_err(|e| e.to_string())
                    .and_then(|b| serde_json::from_slice(&b).map_err(|e| e.to_string()))
                {
                    Ok(value) => {
                        symbols = Some(value);
                        assert!(k::xcli_archive_advance(&mut state, 16, false).unwrap());
                    }
                    Err(e) => {
                        assert!(k::xcli_archive_advance(&mut state, 20, true).unwrap());
                        error = e;
                    }
                }
            }
            _ => unreachable!(),
        }
        assert!(r.0.is_empty());
        if state.phase == 4 {
            let f = record.as_ref().unwrap();
            let a = symbols.as_ref().unwrap();
            return symbol_resolve(f, a, |info, s, places, op| trace(f, a, info, s, places, op));
        }
    }
}
pub fn symbolicate(request: &Request) -> Outcome {
    symbol_driver(request, |_, _, _| {}, |_, _, _, _, _, _| {})
}
