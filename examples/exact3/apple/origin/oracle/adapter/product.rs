fn register(reg: &mut OriginRegistry, action: u32) {
    let flags = k::ao_registry(link_bits(reg), action).unwrap();
    reg.requests = flags & 4 != 0;
    reg.account_requests = flags & 8 != 0;
    reg.lists = flags & 16 != 0;
    reg.list_seek = flags & 32 != 0;
    if k::apple_links_install(action, false).unwrap() == 2 {
        reg.row_pairs = Some(exact_apple_session::default_row_pairs());
    }
}

fn link_bits(r: &OriginRegistry) -> u32 {
    (r.requests as u32) << 2
        | (r.account_requests as u32) << 3
        | (r.lists as u32) << 4
        | (r.list_seek as u32) << 5
        | (r.router as u32) << 6
}

fn check_links(r: &OriginRegistry, plan: &CollectionPlan) -> Result<(), String> {
    let p = plan.plan();
    let kinds: Vec<_> = p.nodes.iter().map(|n| n.node_type).collect();
    let mut names = Vec::new();
    let mut ends = Vec::new();
    for name in p
        .sources
        .iter()
        .map(|s| s.name)
        .chain(p.resources.iter().map(|r| r.source))
    {
        names.extend_from_slice(p.str(name).as_bytes());
        ends.push(names.len().try_into().unwrap());
    }
    let mask = k::apple_links_scan(&kinds, &ends, &names).unwrap();
    let call = |answer| {
        k::apple_links_origin(
            link_bits(r),
            mask & 1 != 0,
            p.fetches.len() as u32,
            p.mutations.len() as u32,
            mask & 2 != 0,
            p.router.is_some(),
            p.resources.len() as u32,
            answer,
        )
        .unwrap()
    };
    let mut code = call(0);
    if code == 16 {
        code = call(1 + plan.needs_account_classification() as u32);
    }
    if code == 0 {
        return Ok(());
    }
    let mut text = vec![0; k::apple_links_diagnostic(code, &mut []).unwrap() as usize];
    k::apple_links_diagnostic(code, &mut text).unwrap();
    Err(String::from_utf8(text).unwrap())
}

// Hold the opaque decoder and selected plan until K asks to transfer them.
fn admission(
    bytes: &[u8],
    path: &std::path::Path,
    registry: impl FnOnce() -> Product,
    selection: Option<CollectionLinks>,
) -> Result<(u32, Option<CollectionPlan>, Product, u128), StartRefused> {
    let mut registry = Some(registry);
    let mut product: Option<Product> = None;
    let mut plan: Option<CollectionPlan> = None;
    let mut selected: Option<exact_engine_origin::SelectedCollection> = None;
    let mut decode_error = None;
    let mut reason = None;
    let mut name = String::new();
    let mut partition = 0;
    let mut stage = 0;
    let mut ok = true;
    loop {
        stage = k::ao_collection(selection.is_some(), stage, ok).unwrap();
        let current = || {
            plan.as_ref()
                .or_else(|| selected.as_ref().map(|s| s.plan()))
                .unwrap()
        };
        match stage {
            1 => product = Some(registry.take().unwrap()()),
            2 => {
                let decoded = match selection {
                    Some(s) => s.decode(bytes, Admission::Open),
                    None => (product.as_ref().unwrap().read)(bytes, Admission::Open),
                };
                ok = decoded.is_ok();
                match decoded {
                    Ok(p) => {
                        name = p.declaration().name.clone();
                        plan = Some(p);
                    }
                    Err(e) => decode_error = Some(e),
                }
            }
            3 => {
                selected = selection.unwrap().select(plan.take().unwrap()).ok();
                ok = selected.is_some();
            }
            4 => {
                let p = product.as_ref().unwrap();
                ok = k::ao_start(
                    true,
                    p.clock.bits().into(),
                    ClockEntries::for_plan(current()).bits().into(),
                    p.wakes,
                )
                .unwrap();
            }
            5 => {
                reason = check_links(&product.as_ref().unwrap().links, current()).err();
                ok = reason.is_none();
            }
            6 => {
                let limb = |upper| {
                    k::ao_partition(current().plan().app_id.as_bytes(), name.as_bytes(), upper)
                        .unwrap() as u128
                };
                partition = (limb(true) << 64) | limb(false);
            }
            7 | 8 => return Ok((stage, plan, product.unwrap(), partition)),
            10 => return Err(StartRefused::envelope(path, decode_error.unwrap())),
            11 => {
                return Err(StartRefused {
                    why: Why::product_links(&name),
                    name,
                    path: path.into(),
                })
            }
            12 => {
                return Err(StartRefused {
                    why: Why::Engine(reason.unwrap()),
                    name,
                    path: path.into(),
                })
            }
            _ => unreachable!(),
        }
    }
}
