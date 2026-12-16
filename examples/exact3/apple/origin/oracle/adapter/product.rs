fn register(reg: &mut OriginRegistry, action: u32) {
    let mut fields = link_fields(reg);
    let install = k::ao_register(&mut fields, action).unwrap();
    reg.requests = fields[2] != 0;
    reg.account_requests = fields[3] != 0;
    reg.lists = fields[4] != 0;
    reg.list_seek = fields[5] != 0;
    match install {
        2 => reg.row_pairs = Some(exact_apple_session::default_row_pairs()),
        0 => (),
        _ => unreachable!(),
    }
}

fn link_fields(r: &OriginRegistry) -> [u32; 7] {
    [
        r.open_at_creation.into(),
        r.row_pairs.is_some().into(),
        r.requests.into(),
        r.account_requests.into(),
        r.lists.into(),
        r.list_seek.into(),
        r.router.into(),
    ]
}

fn check_links(r: &OriginRegistry, plan: &CollectionPlan) -> Result<(), String> {
    let p = plan.plan();
    let mut facts = 0;
    let mut kinds = [0u8; 256];
    let mut n = 0;
    for node in p.nodes.iter() {
        kinds[n] = node.node_type;
        n += 1;
        if n == kinds.len() {
            facts = k::ao_scan(facts, &kinds, &[], &[]).unwrap();
            n = 0;
        }
    }
    if n != 0 {
        facts = k::ao_scan(facts, &kinds[..n], &[], &[]).unwrap();
    }
    for name in p
        .sources
        .iter()
        .map(|s| s.name)
        .chain(p.resources.iter().map(|r| r.source))
    {
        let bytes = p.str(name).as_bytes();
        let end = u32::try_from(bytes.len()).unwrap();
        facts = k::ao_scan(facts, &[], &[end], bytes).unwrap();
    }
    let fields = link_fields(r);
    let call = |answer| {
        k::ao_check_links(
            &fields,
            facts,
            p.fetches.len() as u32,
            p.mutations.len() as u32,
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
                partition = collection_partition(&current().plan().app_id, &name);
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

fn collection_partition(app: &str, name: &str) -> u128 {
    let limb = |upper| k::ao_partition(app.as_bytes(), name.as_bytes(), upper).unwrap() as u128;
    (limb(true) << 64) | limb(false)
}

// Keep the private oracle probe on the same selection and admission gates.
#[cfg(test)]
fn select_product(
    selection: Result<exact_engine_origin::SelectedCollection, String>,
    name: &str,
    path: &std::path::Path,
    product: Product,
) -> Result<exact_engine_origin::SelectedCollection, StartRefused> {
    let refuse = |why| StartRefused {
        name: name.into(),
        path: path.into(),
        why,
    };
    let expected = selection
        .as_ref()
        .map_or(0, |s| ClockEntries::for_plan(s.plan()).bits());
    if !k::ao_start(
        selection.is_ok(),
        product.clock.bits().into(),
        expected.into(),
        product.wakes,
    )
    .unwrap()
    {
        return Err(refuse(Why::product_links(name)));
    }
    let selected = selection.unwrap();
    check_links(&product.links, selected.plan()).map_err(|s| refuse(Why::Engine(s)))?;
    Ok(selected)
}

// Bind the reader, collection table and writer independently. The projected
// C entry and both private plan fixtures consume the same K mask.
impl Product {
    fn apply_order(&mut self, mask: u32) {
        self.read = match mask & 255 {
            0 => CollectionPlan::decode_flat,
            1 => CollectionPlan::decode,
            _ => unreachable!(),
        };
        self.product_links = ProductLinks {
            collection: match (mask >> 8) & 255 {
                0 => CollectionLinks::FLAT,
                8 => CollectionLinks::FLAT.with_projected_order(),
                _ => unreachable!(),
            },
            writer: match mask >> 16 {
                0 => None,
                1 => ProjectedOrigin::LINKS,
                _ => unreachable!(),
            },
        }
    }
}
