fn lo_selection_message(code: u32, name: &str) -> String {
    let mut dst = vec![0; name.len() + 96];
    let len = lo_port::ffi::lo_units_select_message(code, name.as_bytes(), &mut dst).unwrap();
    assert!(len > 0 && len as usize <= dst.len());
    dst.truncate(len as usize);
    String::from_utf8(dst).unwrap()
}

fn lo_select_run(
    all: bool,
    rows: &[u8],
    keys: &[u64],
    hits: &[u8],
    text: &mut String,
    mut respond: impl FnMut(u32, usize, usize, &mut String, &mut Vec<u64>) -> u64,
) -> Selection {
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("select") {
        return Selection {
            gate: Vec::new(),
            hourly: Vec::new(),
            widened: None,
        };
    }
    let base = 5 + keys.len() / 2;
    let mut cells = vec![0; base + rows.len()];
    let mut reply = 0;
    let mut answer = 0;
    let mut closure = Vec::new();
    loop {
        reply = lo_port::ffi::lo_units_select(
            reply,
            answer,
            all,
            rows,
            keys,
            hits,
            text.as_bytes(),
            &closure,
            &mut cells,
        )
        .unwrap();
        if reply == 0 {
            break;
        }
        closure.clear();
        answer = respond(
            reply,
            cells[1] as usize,
            cells[2] as usize,
            text,
            &mut closure,
        );
    }
    let name = |key: u64| {
        let start = (key >> 32) as usize;
        &text[start..start + key as u32 as usize]
    };
    let widened = match cells[3] {
        0 => None,
        1 => Some(lo_selection_message(1, "")),
        kind => Some(lo_selection_message(
            kind as u32,
            name(keys[2 * cells[4] as usize]),
        )),
    };
    let mut out = Selection {
        gate: Vec::new(),
        hourly: Vec::new(),
        widened,
    };
    for (row, &value) in cells[base..].iter().enumerate() {
        match value {
            0 => {}
            1 => out.gate.push(row),
            2 => out.hourly.push((row, lo_selection_message(4, ""))),
            id => out.hourly.push((
                row,
                lo_selection_message(5, name(cells[5 + (id - 3) as usize])),
            )),
        }
    }
    out
}

fn lo_select_port(
    catalog: &Units,
    changed: &BTreeSet<String>,
    prose: impl Fn(&str) -> bool,
    all: bool,
    controls: Option<&BTreeMap<String, Vec<bool>>>,
) -> Selection {
    let (rows, keys, hits, mut text) = lo_selection_inputs(&catalog.units, changed, controls);
    let paths: Vec<_> = changed.iter().map(String::as_str).collect();
    lo_select_run(
        all,
        &rows,
        &keys,
        &hits,
        &mut text,
        |op, i, r, text, closure| match op {
            1 => catalog
                .owner(paths[i])
                .map_or(u64::MAX, |value| lo_selection_span(text, value)),
            2 => catalog.undeclared(paths[i], &prose) as u64,
            3 => catalog.reads(&catalog.units[r], paths[i], None).is_some() as u64,
            4 => {
                let names = catalog.closure(catalog.units[r].package.as_deref().unwrap());
                closure.extend(names.iter().map(|value| lo_selection_span(text, value)));
                0
            }
            _ => panic!("invalid selection request {op}"),
        },
    )
}

#[cfg(test)]
fn lo_selection_contract() {
    let mut catalog = budget::lo_empty();
    catalog.units.push(Unit {
        gate: Some(true),
        ..Default::default()
    });
    catalog.units.push(Unit {
        gate: Some(false),
        ..Default::default()
    });
    let out = lo_select_port(&catalog, &BTreeSet::new(), |_| false, true, None);
    assert_eq!(out.gate, [0]);
    assert_eq!(out.hourly, [(1, "declared gate = false".into())]);
    assert_eq!(
        out.widened.as_deref(),
        Some("--all selects every gate unit")
    );
}
