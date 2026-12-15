use web_sources_abi as k;

fn portable_count(value: usize) -> u32 {
    let count = k::web_sources_count(u64::try_from(value).unwrap()).unwrap();
    u32::try_from(count).expect("source count exceeds the portable slice limit")
}

// Adapt the vendored K plan reader to the expression owner's opcode API.
struct Instruction {
    pc: usize,
    op: exact_plan::Opcode,
    args: [u64; 3],
}
fn instructions(data: &[u8]) -> impl Iterator<Item = Result<Instruction, usize>> + '_ {
    let mut pos = 0;
    std::iter::from_fn(move || {
        if pos >= data.len() {
            return None;
        }
        let mut row = [0; 6];
        let pc = pos;
        let status = k::project::plan_code_decode(data, pos.try_into().unwrap(), &mut row).unwrap();
        if status != 0 {
            pos = data.len();
            return Some(Err(pc));
        }
        pos = row[0] as usize;
        Some(Ok(Instruction {
            pc,
            op: exact_plan::Opcode::from_wire(u8::try_from(row[1]).unwrap()).unwrap(),
            args: [row[2], row[3], row[4]],
        }))
    })
}

fn write_k(
    size: usize,
    mut call: impl FnMut(&mut [u8]) -> Result<i64, k::LaserError>,
) -> Checked<String> {
    let mut buf = vec![0; size.clamp(128, u32::MAX as usize)];
    loop {
        let n = call(&mut buf).expect("K emission trapped");
        if n == -1 {
            assert!(
                buf.len() < u32::MAX as usize,
                "source output exceeds the portable slice limit"
            );
            buf.resize((buf.len() * 2).min(u32::MAX as usize), 0);
            continue;
        }
        if n < 0 {
            let mut message = [0; 512];
            let size = k::web_sources_error(n, &mut message).unwrap();
            assert!(size > 0, "unexpected K result {n}");
            return Err(String::from_utf8(message[..size as usize].into()).unwrap());
        }
        return Ok(String::from_utf8(buf[..n as usize].into()).unwrap());
    }
}

pub(crate) fn selected(plan: &Plan, pointer: exact_plan::StrId, value: &str) -> String {
    write_k(128, |out| {
        k::web_sources_selected(plan.str(pointer).as_bytes(), value.as_bytes(), out)
    })
    .unwrap()
}

pub(crate) fn carrier(row: Carrier) -> Result<(), &'static str> {
    match k::web_sources_carrier(row as u8).unwrap() {
        0 => Ok(()),
        1 => {
            static MESSAGE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
            Err(MESSAGE.get_or_init(|| write_k(256, k::web_sources_carrier_error).unwrap()))
        }
        _ => unreachable!(),
    }
}

fn literal(tag: u8) -> &'static str {
    static TEXT: [std::sync::OnceLock<String>; 7] = [const { std::sync::OnceLock::new() }; 7];
    TEXT[tag as usize].get_or_init(|| write_k(128, |out| k::web_sources_literal(tag, out)).unwrap())
}
fn any(rows: impl Iterator<Item = bool>) -> bool {
    k::web_sources_any(&rows.map(u8::from).collect::<Vec<_>>()).unwrap()
}
fn pointers(plan: &Plan) -> bool {
    any(plan.fetches.iter().map(|f| !plan.str(f.pointer).is_empty()))
}
pub(crate) fn helpers(plan: &Plan) -> String {
    let pointer = pointers(plan);
    write_k(2048, |out| {
        k::web_sources_helpers(pointer as u8, request_helpers(plan) as u8, out)
    })
    .unwrap()
}

pub(crate) fn request_mount(template: &str, plan: &Plan) -> Checked<String> {
    let rows = plan
        .resources
        .iter()
        .map(|r| {
            platform(plan, r) as u8
                | ((crate::world::resource(plan, r) as u8) << 1)
                | ((crate::app_data::esm::resource(plan, r) as u8) << 2)
        })
        .collect::<Vec<_>>();
    write_k(template.len() + 64, |out| {
        k::web_sources_request_mount(
            template.as_bytes(),
            portable_count(plan.mutations.len()),
            &rows,
            out,
        )
    })
}

fn scalar_gate_rows(plan: &Plan, runtime: &str) -> Checked<String> {
    write_k(runtime.len() + 256, |out| {
        k::web_sources_scalar_gate_rows(
            runtime.as_bytes(),
            platforms(plan) as u8,
            plan.facts.worlds.enabled() as u8,
            crate::app_data::esm::enabled(plan) as u8,
            crate::routes::repeat_page_gates(plan) as u8,
            out,
        )
    })
}

fn spent(
    plan: &Plan,
    runtime: String,
    reuse: bool,
    instances: &crate::routes::InstanceSlots<'_>,
    late: bool,
) -> Checked<String> {
    let mutations = plan
        .mutations
        .iter()
        .map(|m| {
            (!m.refreshes.is_empty()) as u8
                | (((m.mode == exact_plan::MutationMode::Queue) as u8) << 1)
                | ((m.then.is_some() as u8) << 2)
        })
        .collect::<Vec<_>>();
    write_k(runtime.len() + 1024, |out| {
        k::web_sources_spent(
            runtime.as_bytes(),
            retry_turn(plan) as u8,
            reuse as u8,
            crate::admission::clock::enabled(plan) as u8,
            read_only(plan) as u8,
            keyed(plan) as u8,
            (!plan.fetches.is_empty()) as u8,
            crate::viewport_list::enabled(plan) as u8,
            instances.ordinary as u8,
            instances.keeps() as u8,
            late as u8,
            plan.facts.binding_graph.get() as u8,
            &mutations,
            out,
        )
    })
}

fn wire_unhandled_failure_log(plan: &Plan, runtime: String) -> Checked<String> {
    let mut flags = plan
        .resources
        .iter()
        .enumerate()
        .map(|(i, r)| {
            k::web_sources_log_flags(
                platform(plan, r),
                crate::world::resource(plan, r),
                crate::app_data::esm::resource(plan, r),
                plan.pagination(exact_plan::ResourcesId(u32::try_from(i).unwrap()))
                    .is_some(),
            )
            .unwrap()
        })
        .collect::<Vec<_>>();
    plan.each_code(&mut |body| {
        for ins in instructions(&plan.code[body.offset as usize..(body.offset + body.len) as usize])
            .flatten()
        {
            let bit = k::web_sources_reference(ins.op as u8).unwrap() & !1;
            if bit != 0 {
                flags[ins.args[0] as usize] |= bit;
            }
        }
    });
    write_k(runtime.len() + 512, |out| {
        k::web_sources_log(
            runtime.as_bytes(),
            &flags,
            keyed(plan) as u8,
            out,
            &mut vec![0; out.len()],
        )
    })
}

pub(crate) fn wire(
    plan: &Plan,
    runtime: String,
    instances: &crate::routes::InstanceSlots<'_>,
    late: bool,
    development: bool,
) -> Checked<String> {
    use crate::app_data::esm;
    let reads = read_only(plan) as u8;
    let family = keyed(plan);
    let pages = !plan.resource_pages.is_empty();
    let platform = platforms(plan) as u8;
    let world = plan.facts.worlds.enabled() as u8;
    let app = esm::enabled(plan) as u8;
    let routed = k::web_sources_routed(
        crate::routes::activated(plan, development) as u8,
        pages as u8,
        retry_turn(plan) as u8,
        reads,
        family as u8,
        app,
        platform,
        world,
    )
    .unwrap();
    let rows = plan
        .resources
        .iter()
        .map(|r| {
            let depends = any(r
                .args
                .iter()
                .map(|a| crate::active::depends(plan, plan.arg(a).expr)));
            (!r.each.is_empty()) as u8
                | ((esm::resource(plan, r) as u8) << 1)
                | ((depends as u8) << 2)
        })
        .collect::<Vec<_>>();
    let mode = k::web_sources_modes(family, pages, &rows).unwrap();
    let mut done = 0;
    let mut rich = false;
    let mut runtime = runtime;
    loop {
        let step = k::web_sources_wire_step(done, routed, pages, development, rich).unwrap();
        runtime = match step {
            1 => write_k(runtime.len() + 4096, |out| {
                k::web_sources_emit(
                    runtime.as_bytes(),
                    reads,
                    routed as u8,
                    family as u8,
                    pages as u8,
                    mode & 1,
                    mode >> 1,
                    platform,
                    world,
                    app,
                    crate::routes::repeat_page_gates(plan) as u8,
                    out,
                    &mut vec![0; out.len()],
                )
            })?,
            2 => platform_wire(plan, runtime)?,
            3 => crate::mutation::guard_gates(plan, runtime, family)?,
            4 => pages::wire(runtime, family, esm::page_calls(plan))?,
            5 => {
                let (names, offsets) = strings(graphql(plan));
                write_k(runtime.len() + 512, |out| {
                    k::web_sources_graphql(runtime.as_bytes(), &names, &offsets, out)
                })?
            }
            6 => wire_unhandled_failure_log(plan, runtime)?,
            7 => {
                rich = extended(plan);
                spent(
                    plan,
                    runtime,
                    k::web_sources_reuse(rich, request_helpers(plan), family, pages).unwrap(),
                    instances,
                    late,
                )?
            }
            8 => {
                let (data, offsets) = strings(plan.fetches.iter().map(|f| plan.str(f.pointer)));
                write_k(runtime.len() + 512, |out| {
                    k::web_sources_finish(runtime.as_bytes(), &data, &offsets, out)
                })?
            }
            9 => return Ok(runtime),
            _ => unreachable!(),
        };
        done = step as u8;
    }
}

pub(crate) fn decode(plan: &Plan, ty: TypesId, value: &str, path: Option<&str>) -> Checked<String> {
    decode_reply(plan, ty, value, path, false)
}

fn decode_reply(
    plan: &Plan,
    ty: TypesId,
    value: &str,
    path: Option<&str>,
    page: bool,
) -> Checked<String> {
    let t = Types::new(plan);
    let structured = k::web_sources_structured(
        transactional(plan),
        plan.facts.development,
        crate::routes::enabled(plan),
    )
    .unwrap();
    let mut mark = [0];
    let result = write_k(1024, |out| {
        k::web_sources_decode(
            ty.0,
            &t.rows,
            &t.fields,
            &t.offsets,
            &t.names,
            value.as_bytes(),
            path.unwrap_or_default().as_bytes(),
            path.is_some() as u8,
            extended(plan) as u8,
            structured as u8,
            page as u8,
            out,
            &mut vec![0; out.len()],
            &mut mark,
        )
    });
    if mark[0] != 0 {
        plan.facts.list_maximum.set(true);
    }
    result
}

pub(crate) fn carried(plan: &Plan, f: &exact_plan::FetchesRow) -> bool {
    let (names, offsets) = strings(plan.fetch_parts(f.params).map(|(name, _)| name));
    let kinds = plan.sources[f.source.0 as usize]
        .params
        .iter()
        .map(|id| plan.type_(plan.source_params[id.0 as usize].ty).kind as u32)
        .collect::<Vec<_>>();
    let status = k::web_sources_carried(
        plan.str(f.origin).as_bytes(),
        plan.str(f.pointer).as_bytes(),
        plan.str(f.body).as_bytes(),
        &names,
        &offsets,
        &kinds,
        f.headers.len,
    )
    .unwrap();
    assert!(status >= 0);
    status == 1
}

pub(crate) fn request(plan: &Plan, f: &exact_plan::FetchesRow) -> Checked<String> {
    let mut t = Types::new(plan);
    let (headers, cuts) = strings(plan.fetch_parts(f.headers).flat_map(|(n, v)| [n, v]));
    let start = plan.sources[f.source.0 as usize].params.start as usize;
    for (i, (name, _)) in plan.fetch_parts(f.params).enumerate() {
        t.fields.push(plan.source_params[start + i].ty.0);
        t.names.extend_from_slice(name.as_bytes());
        t.offsets.push(t.names.len().try_into().unwrap());
    }
    write_k(1024, |out| {
        k::web_sources_request(
            plan.str(f.method).as_bytes(),
            plan.str(f.url).as_bytes(),
            plan.str(f.origin).as_bytes(),
            plan.str(f.body).as_bytes(),
            plan.str(f.document).as_bytes(),
            &headers,
            &cuts,
            f.params.len,
            &t.rows,
            &t.fields,
            &t.offsets,
            &t.names,
            out,
            &mut vec![0; out.len()],
            &mut vec![0; out.len()],
        )
    })
}

pub(crate) fn can_reask(plan: &Plan) -> bool {
    k::web_sources_can_reask(
        portable_count(plan.handlers.len()),
        portable_count(plan.regions.len()),
        &plan
            .resources
            .iter()
            .map(|r| r.gate.len)
            .collect::<Vec<_>>(),
    )
    .unwrap()
}

pub(crate) fn read_only(plan: &Plan) -> bool {
    k::web_sources_read_only(
        portable_count(plan.mutations.len()),
        portable_count(plan.resources.len()),
    )
    .unwrap()
}

fn retry_turn(plan: &Plan) -> bool {
    k::web_sources_retry(
        portable_count(plan.resource_pages.len()),
        portable_count(plan.fetches.len()),
        plan.facts.covered_regions.get(),
    )
    .unwrap()
}

pub(crate) fn extended(plan: &Plan) -> bool {
    let t = Types::new(plan);
    let size = plan.types.len();
    let status = k::web_sources_extended(
        &t.rows,
        &t.fields,
        &plan.resources.iter().map(|r| r.ty.0).collect::<Vec<_>>(),
        &plan.mutations.iter().map(|r| r.ty.0).collect::<Vec<_>>(),
        !plan.resource_pages.is_empty(),
        request_helpers(plan),
        pointers(plan),
        transactional(plan),
        crate::routes::enabled(plan),
        &mut vec![0; size],
        &mut vec![0; size],
    )
    .unwrap();
    assert!(status >= 0);
    status == 1
}

pub(crate) fn has_record(plan: &Plan) -> bool {
    let t = Types::new(plan);
    let status = k::web_sources_records(
        &plan.resources.iter().map(|r| r.ty.0).collect::<Vec<_>>(),
        &t.rows,
    )
    .unwrap();
    assert!(status >= 0, "source type index out of bounds");
    status == 1
}

pub(crate) fn keyed(plan: &Plan) -> bool {
    *plan.facts.keyed_resources.get_or_init(|| {
        any(plan.resources.iter().map(|r| {
            let fetch = plan.fetch_named(plan.str(r.source));
            let args = r
                .args
                .iter()
                .map(|a| {
                    let e = plan.arg(a).expr;
                    crate::active::depends(plan, e) as u8
                        | ((crate::active::reads_state(plan, e) as u8) << 1)
                })
                .collect::<Vec<_>>();
            k::web_sources_keyed(
                !r.each.is_empty(),
                plan.router.is_some(),
                !plan.resource_pages.is_empty(),
                fetch.is_some(),
                fetch.is_some_and(|f| carried(plan, f)),
                fetch.is_some_and(|f| !plan.str(f.body).is_empty()),
                &args,
            )
            .unwrap()
        }))
    })
}

pub(crate) fn platform(plan: &exact_plan::Plan, r: &exact_plan::ResourcesRow) -> bool {
    k::web_sources_platform(plan.str(r.source).as_bytes()).unwrap() == 1
}

pub(crate) fn viewport_field(name: &str) -> bool {
    k::web_sources_viewport_field(name.as_bytes()).unwrap() > 0
}

fn viewport_size(name: &str) -> Option<&'static str> {
    match k::web_sources_viewport_field(name.as_bytes()).unwrap() {
        1 => Some(literal(4)),
        2 => Some(literal(5)),
        _ => None,
    }
}

pub(crate) fn viewport_placeholder(r: &exact_plan::ResourcesRow) -> bool {
    k::web_sources_viewport_placeholder(r.placeholder.is_some(), r.placeholder_value.len).unwrap()
}

pub(crate) fn constant(plan: &Plan, slot: &exact_plan::SlotsRow) -> bool {
    let code = instructions(plan.code(slot.init))
        .map(|i| i.map_or(255, |i| i.op as u8))
        .collect::<Vec<_>>();
    k::web_sources_constant(&code).unwrap()
}

pub(crate) fn delayed(plan: &Plan, slot: &exact_plan::SlotsRow) -> bool {
    let code = instructions(plan.code(slot.init))
        .map(|i| i.map_or(255, |i| i.op as u8))
        .collect::<Vec<_>>();
    k::web_sources_delayed(slot.owner.is_some(), slot.late, &code).unwrap()
}

pub(crate) fn state(plan: &Plan, slot: &exact_plan::SlotsRow) -> Checked<()> {
    use crate::expr::Disposition;
    use exact_plan::Opcode;
    let index = k::web_sources_slot(
        &plan.slots.iter().map(|s| s.name.0).collect::<Vec<_>>(),
        slot.name.0,
    )
    .unwrap();
    let mut code = vec![];
    let mut args = vec![];
    let mut flags = vec![];
    let mut error = None;
    for i in instructions(plan.code(slot.init)) {
        let i = match i {
            Ok(i) => i,
            Err(e) => {
                error = Some(write_k(128, |out| {
                    k::web_sources_decode_error(e.try_into().unwrap(), out)
                })?);
                break;
            }
        };
        let arg = u32::try_from(i.args[0]).unwrap();
        code.push(i.op as u8);
        args.push(arg);
        let mode = if i.op == Opcode::Call {
            exact_plan::Stdlib::from_wire(u8::try_from(arg).unwrap()).map(crate::expr::function)
        } else {
            Some(crate::expr::opcode(i.op))
        };
        let disposition = match mode {
            Some(Disposition::Lowered(_)) => 1,
            Some(Disposition::Elsewhere(_)) => 2,
            _ => 0,
        };
        let root = i.op == Opcode::LoadSlot
            && plan
                .slots
                .get(arg as usize)
                .is_some_and(|s| k::web_sources_root_slot(s.owner.is_some(), s.late).unwrap());
        let missing = match i.op {
            Opcode::LoadSlot => arg as usize >= plan.slots.len(),
            Opcode::LoadResource => arg as usize >= plan.resources.len(),
            _ => false,
        };
        flags.push(disposition | ((root as u8) << 2) | ((missing as u8) << 3));
    }
    let status = k::web_sources_state(
        index,
        plan.router.map_or(u32::MAX, |id| id.0),
        slot.owner.is_some(),
        slot.late,
        slot.persist,
        &code,
        &flags,
        &args,
    )
    .unwrap();
    assert_ne!(status, -3, "source initializer index out of bounds");
    if status < 0 {
        let why = write_k(256, |out| k::web_sources_error(status, out))?;
        return Err(if status == -81 {
            crate::list_maximum::without_carrier(plan, slot.ty, plan.str(slot.name), &why)
        } else {
            why
        });
    }
    if status == 0 {
        return error.map_or(Ok(()), Err);
    }
    let at = status as usize - 1;
    let ins = instructions(plan.code(slot.init)).nth(at).unwrap().unwrap();
    let operand = match ins.op {
        Opcode::LoadSlot => plan.str(plan.slots[args[at] as usize].name).into(),
        Opcode::LoadResource => plan.str(plan.resources[args[at] as usize].source).into(),
        op => format!("{op:?}"),
    };
    Err(write_k(256, |out| {
        k::web_sources_initial(
            plan.str(slot.name).as_bytes(),
            operand.as_bytes(),
            code[at],
            out,
        )
    })?)
}

pub(crate) fn resource(plan: &Plan, row: &exact_plan::ResourcesRow) -> Checked<String> {
    let status = k::web_sources_resource(
        row.placeholder.is_some(),
        row.reader,
        row.keep,
        plan.fetch_named(plan.str(row.source)).is_some(),
        row.initial.len != 0,
    )
    .unwrap();
    if status < 0 {
        let why = write_k(128, |out| k::web_sources_error(status, out))?;
        return Err(crate::list_maximum::without_carrier(
            plan,
            row.ty,
            plan.str(row.name),
            &why,
        ));
    }
    placeholder(plan, row)
}

// Plan-analysis snapshot for pa_placeholder. Only the referenced columns
// are present. Remap field-name IDs into the borrowed field order.
fn placeholder(plan: &Plan, row: &exact_plan::ResourcesRow) -> Checked<String> {
    fn put(data: &mut Vec<u8>, n: u32) {
        data.extend(n.to_le_bytes())
    }
    fn table(data: &mut Vec<u8>, slot: usize, n: usize) {
        let offset = portable_count(data.len());
        data[slot * 4..slot * 4 + 4].copy_from_slice(&offset.to_le_bytes());
        put(data, n.try_into().unwrap());
    }
    let mut input = vec![0; 96];
    table(&mut input, 1, plan.fields.len());
    for field in &plan.fields {
        let text = plan.str(field.name).as_bytes();
        put(&mut input, text.len().try_into().unwrap());
        input.extend(text);
    }
    table(&mut input, 2, plan.types.len());
    for t in &plan.types {
        for word in [
            t.kind as u32,
            t.elem.map_or(u32::MAX, |id| id.0),
            t.fields.start,
            t.fields.len,
            0,
        ] {
            put(&mut input, word);
        }
    }
    table(&mut input, 3, plan.fields.len());
    for (i, f) in plan.fields.iter().enumerate() {
        put(&mut input, u32::try_from(i).unwrap());
        put(&mut input, f.ty.0);
    }
    let bytes = plan.bytes(row.placeholder_value);
    table(&mut input, 18, bytes.len());
    input.extend(bytes);
    let start = portable_count(input.len());
    input[88..92].copy_from_slice(&start.to_le_bytes());
    for word in [
        0,
        row.ty.0,
        0,
        0,
        row.placeholder.map_or(u32::MAX, |id| id.0),
        0,
        bytes.len().try_into().unwrap(),
    ] {
        put(&mut input, word);
    }
    input.push(0);
    put(&mut input, 0);
    let mut data = vec![0; bytes.len().max(128)];
    let mut stack = vec![0; 2 * plan.types.len() + 2];
    loop {
        let size = k::project::pa_placeholder(&input, &mut data, &mut stack).unwrap();
        if size != u32::MAX {
            data.truncate(size as usize);
            break;
        }
        data.resize(data.len().checked_mul(2).unwrap(), 0);
    }
    let n = data.len();
    write_k(n, |out| {
        k::web_sources_placeholder(
            &data,
            &mut vec![0; n],
            &mut vec![0; n],
            &mut vec![0; n],
            &mut vec![0; n + 1],
            &mut vec![0; n],
            out,
        )
    })
}

pub(crate) fn value(v: &exact_plan::Value) -> Checked<String> {
    use exact_plan::Value::*;
    let mut values = vec![v];
    let mut tags = vec![];
    let mut payload = vec![];
    let mut words = vec![];
    while let Some(val) = values.pop() {
        let (tag, bits) = match val {
            Number(n) => (0, n.to_bits()),
            Bool(b) => (1, *b as u64),
            Unit => (4, 0),
            Option(None) => (5, 0),
            Option(Some(child)) => {
                values.push(child);
                (5, 1)
            }
            List(items) | Record(items) => {
                values.extend(items.iter().rev());
                (
                    if matches!(val, List(_)) { 6 } else { 7 },
                    u64::try_from(items.len()).unwrap(),
                )
            }
            _ => match val.as_str() {
                Some(text) => {
                    words.push(text);
                    (
                        if matches!(val, HeapStr(_)) { 2 } else { 3 },
                        u64::try_from(words.len() - 1).unwrap(),
                    )
                }
                None => (255, 0),
            },
        };
        tags.push(tag);
        payload.push(bits);
    }
    let (text, offsets) = strings(words.into_iter());
    write_k(128, |out| {
        k::web_sources_value(
            &tags,
            &payload,
            &text,
            &offsets,
            out,
            &mut vec![0; tags.len()],
        )
    })
}

pub(crate) fn arguments(plan: &Plan, row: &exact_plan::ResourcesRow) -> Checked<String> {
    let pages = !plan.resource_pages.is_empty();
    let routes = crate::routes::enabled(plan);
    let family = keyed(plan);
    let changing = k::web_sources_access_needed(pages, routes, family).unwrap()
        && any(row
            .args
            .iter()
            .map(|a| crate::active::depends(plan, plan.arg(a).expr)));
    let mut values = vec![];
    let admission =
        k::web_sources_arguments(pages, routes, family, changing, &[], &[0], &mut []).unwrap();
    if admission < 0 {
        return Err(write_k(256, |out| k::web_sources_error(admission, out))?);
    }
    for id in row.args.iter() {
        values.push(request_expr(plan, plan.arg(id).expr)?);
    }
    let (bytes, offsets) = strings(values.iter().map(String::as_str));
    write_k(256, |out| {
        k::web_sources_arguments(pages, routes, family, changing, &bytes, &offsets, out)
    })
}

pub(crate) fn family_member(
    plan: &Plan,
    row: &exact_plan::ResourcesRow,
) -> Checked<exact_plan::ResourcesRow> {
    let id = k::web_sources_family_member(
        !row.each.is_empty(),
        row.ty.0,
        plan.type_(row.ty).elem.map_or(u32::MAX, |e| e.0),
    )
    .unwrap();
    if id < 0 {
        return Err(write_k(128, |out| k::web_sources_error(id, out))?);
    }
    let mut member = row.clone();
    member.ty = TypesId(u32::try_from(id).unwrap());
    if !row.each.is_empty() {
        member.each = Default::default();
    }
    Ok(member)
}

pub(crate) fn keyed_row(plan: &Plan, row: &exact_plan::ResourcesRow) -> Checked<String> {
    use crate::app_data::esm;
    let mut member = row.clone();
    let mut app = false;
    let each = !row.each.is_empty();
    let name = plan.str(row.source);
    let (mut list, mut key, mut initial, mut args, mut input, mut gate, mut decoder) = (
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
    );
    let (mut idx, mut params, mut origin, mut done) = (0, 0, "", 0);
    loop {
        let step = k::web_sources_member_step(done, each, app).unwrap();
        match step {
            1 => member = family_member(plan, row)?,
            2 => {
                if let Some((l, r)) = plan.resource_each(row) {
                    list = request_expr(plan, l)?;
                    key = request_expr(plan, r)?;
                }
            }
            3 => initial = resource(plan, &member)?,
            4 => app = esm::resource(plan, row),
            5 => {
                idx = u32::try_from(source_index(plan, name, false)?).unwrap();
                params = plan.fetches[idx as usize].params.len;
                let status = k::web_sources_arity(params, row.args.len).unwrap();
                if status < 0 {
                    return Err(write_k(128, |out| k::web_sources_error(status, out))?);
                }
            }
            6 => {
                args = esm::arguments(plan, row)?;
                input = write_k(1, k::web_sources_reply_input)?;
            }
            7 => {
                args = arguments(plan, row)?;
                let f = &plan.fetches[idx as usize];
                input = selected(plan, f.pointer, &write_k(1, k::web_sources_reply_input)?);
                origin = plan.str(f.origin);
            }
            8 => gate = crate::mutation::keyed_gate(&gates(plan, row)?),
            9 => decoder = decode(plan, member.ty, &input, Some(plan.str(row.name)))?,
            10 => break,
            _ => unreachable!(),
        }
        done = step as u8;
    }
    write_k(1024, |out| {
        k::web_sources_keyed_row(
            !row.each.is_empty(),
            app,
            !plan.resource_pages.is_empty(),
            idx,
            params,
            row.args.len,
            list.as_bytes(),
            key.as_bytes(),
            initial.as_bytes(),
            args.as_bytes(),
            gate.as_bytes(),
            decoder.as_bytes(),
            name.as_bytes(),
            origin.as_bytes(),
            out,
        )
    })
}

pub(crate) fn root_initializers(plan: &Plan, census: &mut crate::census::Census) -> Option<String> {
    let mut indices = vec![];
    let mut values = vec![];
    for (i, id) in slots(plan).iter().enumerate() {
        let slot = &plan.slots[*id as usize];
        if k::web_sources_root(slot.owner.is_some(), delayed(plan, slot)).unwrap() {
            let value = census.expression(
                plan,
                slot.init,
                &crate::expr::Scope::default(),
                &write_k(32, |out| k::web_sources_site(*id, out)).unwrap(),
            );
            values.push(crate::list_maximum::admit(
                plan,
                slot.ty,
                value,
                plan.str(slot.name),
            ));
            indices.push(u32::try_from(i).unwrap());
        }
    }
    let (data, offsets) = strings(values.iter().map(String::as_str));
    let text = write_k(256, |out| {
        k::web_sources_root_initializers(&indices, &data, &offsets, out)
    })
    .unwrap();
    (!text.is_empty()).then_some(text)
}

pub(crate) fn omit_unread_viewport(plan: &mut exact_plan::Plan) {
    let mut bodies = vec![];
    if crate::viewport_pointer::declared(plan) {
        plan.each_code(&mut |body| bodies.push((body.offset, body.len)));
    } else {
        bodies.push((0, portable_count(plan.code.len())));
    }
    let mut refs = vec![];
    let mut positions = vec![];
    for (start, len) in bodies {
        for instruction in instructions(&plan.code[start as usize..(start + len) as usize]) {
            let Ok(i) = instruction else {
                return;
            };
            if k::web_sources_reference(i.op as u8).unwrap() != 0 {
                refs.push(u32::try_from(i.args[0]).unwrap());
                positions.push(start + u32::try_from(i.pc).unwrap() + 1);
            }
        }
    }
    refs.extend(
        plan.resources
            .iter()
            .filter_map(|r| r.placeholder.map(|id| id.0)),
    );
    refs.extend(plan.mutation_refreshes.iter().map(|r| r.resource.0));
    let platforms = plan
        .resources
        .iter()
        .map(|r| platform(plan, r) as u8)
        .collect::<Vec<_>>();
    let pages = plan
        .resource_pages
        .iter()
        .map(|r| r.resource.0)
        .collect::<Vec<_>>();
    let mut map = vec![0; platforms.len()];
    let count = k::web_sources_omit_unread_viewport(&platforms, &refs, &pages, &mut map).unwrap();
    assert!(count >= 0);
    if !positions.is_empty() {
        let size = k::web_sources_positions(&mut positions, &mut vec![0; plan.code.len()]).unwrap();
        positions.truncate(size.try_into().unwrap());
        assert_eq!(
            k::web_sources_rewrite(&positions, &map, plan.code.to_mut()).unwrap(),
            0
        );
    }
    for r in &mut plan.resources {
        if let Some(id) = &mut r.placeholder {
            id.0 = map[id.0 as usize];
        }
    }
    for r in &mut plan.mutation_refreshes {
        r.resource.0 = map[r.resource.0 as usize];
    }
    for r in &mut plan.resource_pages {
        r.resource.0 = map[r.resource.0 as usize];
    }
    let mut ids = map.into_iter();
    plan.resources.retain(|_| ids.next().unwrap() != u32::MAX);
    assert_eq!(plan.resources.len(), count as usize);
}

pub(crate) fn form(kind: TypeKind) -> Form {
    match k::web_sources_form(kind as u8).unwrap() {
        0 => Form::Scalar(literal(kind as u8)),
        1 => Form::Option,
        2 => Form::List,
        3 => Form::Record,
        4 => Form::Refused(literal(3)),
        _ => unreachable!(),
    }
}

pub(crate) fn graphql<'a>(plan: &'a Plan<'_>) -> impl Iterator<Item = &'a str> + 'a {
    plan.fetches
        .iter()
        .filter(|f| k::web_sources_graphql_body(plan.str(f.body).as_bytes()).unwrap())
        .map(|f| plan.str(plan.sources[f.source.0 as usize].name))
}

fn request_helpers(plan: &Plan) -> bool {
    any(plan.fetches.iter().map(|f| {
        k::web_sources_request_helpers(
            carried(plan, f),
            transactional(plan),
            !plan.str(f.body).is_empty(),
        )
        .unwrap()
    }))
}

pub(crate) fn platforms(plan: &Plan) -> bool {
    k::web_sources_platforms(
        &plan
            .resources
            .iter()
            .map(|r| platform(plan, r) as u8)
            .collect::<Vec<_>>(),
    )
    .unwrap()
}

fn source_index(plan: &Plan, name: &str, pages: bool) -> Checked<usize> {
    let (data, offsets) = strings(
        plan.fetches
            .iter()
            .map(|f| plan.str(plan.sources[f.source.0 as usize].name)),
    );
    let id = k::web_sources_fetch(name.as_bytes(), &data, &offsets, pages).unwrap();
    if id < 0 {
        return Err(write_k(128, |out| k::web_sources_error(id, out))?);
    }
    Ok(id as usize)
}

pub(crate) fn gates(plan: &Plan, row: &exact_plan::ResourcesRow) -> Checked<Vec<String>> {
    let mut values = vec![];
    loop {
        let id = k::web_sources_gates(row.gate.start, row.gate.len, portable_count(values.len()))
            .unwrap();
        if id == -1 {
            return Ok(values);
        }
        values.push(request_expr(
            plan,
            plan.arg(exact_plan::ArgsId(id.try_into().unwrap())).expr,
        )?);
    }
}

pub(crate) fn initial(plan: &Plan, id: u32, census: &mut crate::census::Census) -> String {
    let slot = &plan.slots[id as usize];
    let site = write_k(32, |out| k::web_sources_site(id, out)).unwrap();
    let admission = state(plan, slot);
    match k::web_sources_init_action(admission.is_err(), delayed(plan, slot)).unwrap() {
        0 => crate::list_maximum::admit(
            plan,
            slot.ty,
            census.expression(plan, slot.init, &crate::expr::Scope::default(), &site),
            plan.str(slot.name),
        ),
        1 => literal(6).into(),
        2 => {
            census.refuse(site, admission.unwrap_err());
            literal(6).into()
        }
        _ => unreachable!(),
    }
}
