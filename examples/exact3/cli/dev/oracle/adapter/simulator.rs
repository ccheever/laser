fn dev_os_label(device: &HumanSimulator) -> String {
    let mut d = vec![0; device.runtime.len() + 40];
    let n = k::at_os_label(device.runtime.as_bytes(), &mut d).unwrap();
    d.truncate(n as usize);
    String::from_utf8(d).unwrap()
}

fn stamped_bundle_id(app: &Path) -> Option<String> {
    let src = fs::read(app.join(label(39))).ok()?;
    let mut tape = vec![0; src.len()];
    let mut canon = vec![0; src.len() + 64];
    let mut d = vec![0; canon.len()];
    loop {
        match k::xcli_bundle(&src, &mut tape, &mut canon, &mut d).unwrap() {
            -2 => return None,
            -1 => {
                canon.resize(2 * canon.len(), 0);
                d.resize(canon.len(), 0);
            }
            n => return Some(detail(40, std::str::from_utf8(&d[..n as usize]).unwrap())),
        }
    }
}

fn installed_for_app(app: &Path, candidates: &[HumanSimulator]) -> BTreeSet<String> {
    let mut booted = Vec::new();
    for sim in candidates {
        if k::at_is_booted(sim.state.as_bytes()).unwrap() {
            booted.push(sim.clone())
        }
    }
    if !k::xcli_sim_probe(booted.len().try_into().unwrap()).unwrap() {
        return BTreeSet::new();
    }
    match stamped_bundle_id(app) {
        Some(id) => interactive::installed_on(&booted, &id),
        None => BTreeSet::new(),
    }
}
fn rank(
    candidates: &[HumanSimulator],
    query: Option<&str>,
    installed: &BTreeSet<String>,
    last: Option<&str>,
    sort: bool,
) -> (u32, Vec<HumanSimulator>, String) {
    fn pack(d: &mut Vec<u8>, s: &str) {
        d.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        d.extend(s.as_bytes())
    }
    let mut rows = vec![];
    for item in candidates {
        for s in [
            &item.udid,
            &item.name,
            &item.runtime,
            &item.state,
            &item.device_type,
        ] {
            pack(&mut rows, s)
        }
    }
    let mut ids = vec![];
    for id in installed {
        pack(&mut ids, id)
    }
    let q = query.unwrap_or("").as_bytes();
    let mut indices = vec![0; candidates.len()];
    let mut d = vec![0; q.len() + 256];
    let word = k::at_rank_rows(
        &rows,
        q,
        &ids,
        last.unwrap_or("").as_bytes(),
        last.is_some(),
        sort,
        &mut indices,
        &mut d,
    )
    .unwrap();
    let n = word as u32 as usize;
    match word >> 32 {
        0 if sort => (
            0,
            indices[..n]
                .iter()
                .map(|&i| candidates[i as usize].clone())
                .collect(),
            String::new(),
        ),
        0 | 256 => (
            0,
            vec![candidates[indices[0] as usize].clone()],
            String::new(),
        ),
        1 => (
            1,
            indices[..n]
                .iter()
                .map(|&i| candidates[i as usize].clone())
                .collect(),
            String::new(),
        ),
        2 => (2, Vec::new(), String::from_utf8(d[..n].to_vec()).unwrap()),
        _ => unreachable!(),
    }
}
fn format_ambiguous(list: &[HumanSimulator]) -> String {
    let mut text = label(41);
    for (i, sim) in list.iter().enumerate() {
        let row = line(42, 0, &sim.name, &dev_os_label(sim), &sim.udid);
        if i > 0 {
            text.push_str(&detail(37, &row))
        } else {
            text.push_str(&row)
        }
    }
    text
}
fn sim_row(index: u64, sim: &HumanSimulator, last: Option<&str>) -> String {
    let tag = k::xcli_sim_tags(
        k::at_is_booted(sim.state.as_bytes()).unwrap(),
        last.is_some(),
        sim.udid.as_bytes(),
        last.unwrap_or("").as_bytes(),
    )
    .unwrap();
    let suffix = if tag == 0 { String::new() } else { label(tag) };
    line(45, index, &sim.name, &dev_os_label(sim), &suffix)
}
fn selection(
    items: &[HumanSimulator],
    ok: bool,
    input: &str,
) -> Result<Option<HumanSimulator>, String> {
    let mut pos = [0; 3];
    match k::xcli_sim_pick(
        ok,
        items.len().try_into().unwrap(),
        input.as_bytes(),
        &mut pos,
    )
    .unwrap()
    {
        0 => Ok(None),
        -43 => Err(label(43)),
        -50 => Err(detail(50, &input[pos[0] as usize..pos[1] as usize])),
        -51 => Err(line(51, pos[2], &items.len().to_string(), "", "")),
        n => Ok(Some(items[n as usize - 1].clone())),
    }
}
fn pick_simulator_interactive(
    items: &[HumanSimulator],
    last: Option<&str>,
    term: &mut Option<TerminalGuard>,
) -> Result<Option<HumanSimulator>, String> {
    if items.is_empty() {
        return selection(items, false, "");
    }
    let prompt = || {
        let mut err = io::stderr();
        let _ = writeln!(err, "{}", label(44));
        for (i, s) in items.iter().enumerate() {
            let _ = writeln!(err, "{}", sim_row(i as u64 + 1, s, last));
        }
        let _ = write!(err, "{}", line(49, items.len() as u64, "", "", ""));
        let _ = err.flush();
        let mut value = String::new();
        let ok = io::stdin().lock().read_line(&mut value).is_ok();
        selection(items, ok, &value)
    };
    match term {
        Some(t) => t.suspend(prompt),
        None => prompt(),
    }
}

fn select_device(
    app: &Path,
    sim_arg: Option<&str>,
    pick: bool,
    term: &mut Option<TerminalGuard>,
) -> Result<Option<HumanSimulator>, String> {
    let mut env = String::new();
    let mut devices = vec![];
    let mut last = None;
    let mut installed = BTreeSet::new();
    let mut result = vec![];
    let mut message = String::new();
    let mut op = 0;
    let mut status = 0;
    let mut st = [0; 2];
    loop {
        op = k::xcli_sim(
            op,
            status,
            pick,
            sim_arg.is_some(),
            term.is_some(),
            env.as_bytes(),
            &mut st,
        )
        .unwrap();
        status = 0;
        match op {
            1 => env = std::env::var(label(38)).unwrap_or_default(),
            2 => match interactive::list_available() {
                Ok(items) => devices = items,
                Err(e) => {
                    status = 2;
                    message = e.to_string()
                }
            },
            3 => installed = installed_for_app(app, &devices),
            4 => last = interactive::read_remembered(app),
            5 => {
                let query = match st[1] {
                    1 => sim_arg,
                    2 => Some(env.as_str()),
                    _ => None,
                };
                (status, result, message) =
                    rank(&devices, query, &installed, last.as_deref(), pick);
            }
            6 => match pick_simulator_interactive(&result, last.as_deref(), term) {
                Ok(Some(s)) => result = vec![s],
                Ok(None) => status = 1,
                Err(e) => {
                    status = 2;
                    message = e
                }
            },
            7 => {
                let _ = interactive::write_remembered(app, &result[0].udid);
            }
            8 => return Ok(Some(result.remove(0))),
            9 => return Ok(None),
            10 => return Err(message),
            11 => return Err(format_ambiguous(&result)),
            _ => unreachable!(),
        }
    }
}
fn resolve_simulator_noninteractive(
    app: &Path,
    sim_arg: Option<&str>,
) -> Result<HumanSimulator, String> {
    Ok(select_device(app, sim_arg, false, &mut None)?.expect("no prompt"))
}
