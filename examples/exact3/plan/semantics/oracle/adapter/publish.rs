fn label(id: u64) -> &'static str {
    match id {
        4294967295 => "header",
        4294967294 => "directory",
        _ => table_id::name(id as u8),
    }
}

fn code_error([kind, at, name, word]: [u64; 4]) -> CodeError {
    use CodeError::*;
    let pc = at as usize;
    match kind {
        1 => Empty,
        2 => Truncated { pc },
        3 => UnknownOpcode {
            pc,
            byte: word as u8,
        },
        4 => NonFinite { pc },
        5 => BadIndex {
            pc,
            table: if name == table_id::COUNT as u64 {
                "strings"
            } else {
                label(name)
            },
            index: word as u32,
        },
        6 => BadEnum {
            pc,
            name: "Stdlib",
            value: word as u8,
        },
        7 => NoReturn,
        8 => BadJump {
            pc,
            target: word as u32,
        },
        _ => panic!("unexpected code error {kind}"),
    }
}

pub(super) fn redecode(p: &Plan) -> Result<Plan, PlanError> {
    let data = image(p, false).0;
    let mut scratch = vec![0; data.len()];
    let mut counts = [0; table_id::COUNT];
    let mut lengths = vec![0; p.strings.len()];
    let mut w = [0; 12];
    let mut cells = vec![0; data.len()];
    let mut raw = vec![0; data.len()];
    let tag = ffi::plan_semantics_redecode(
        &data,
        p.surface.as_bytes(),
        &mut scratch,
        &mut counts,
        &mut lengths,
        &mut w,
        &mut cells,
        &mut raw,
    )
    .unwrap();
    // This image was freshly encoded. Invalid user references, bytecode,
    // surfaces and semantic errors are still observable here.
    if tag != 0 {
        use PlanError::*;
        let table = label(w[0]);
        let field = || field_name(table, w[2]).unwrap();
        let row = w[1] as u32;
        return Err(match tag {
            5 => WrongSurface {
                plan: if w[3] >> 32 == 0 {
                    "gui".into()
                } else {
                    let start = w[3] as u32 as usize;
                    String::from_utf8(data[start..start + (w[3] >> 32) as usize].to_vec()).unwrap()
                },
                host: if w[4] == 1 { "terminal" } else { "gui" },
            },
            10 => BadCount(w[3] as u32),
            13 => UnknownEnum {
                table,
                field: field(),
                value: w[3] as u8,
            },
            14 => BadReference {
                table,
                row,
                field: field(),
            },
            15 => BadCode {
                table,
                row,
                field: field(),
                error: code_error(w[5..9].try_into().unwrap()),
            },
            16 => UnknownValueTag(w[3] as u8),
            17 => NonFiniteValue,
            18 => ValueTooDeep,
            _ => validation::outcome(tag, w[..5].try_into().unwrap()).unwrap_err(),
        });
    }
    let mut rest = raw.as_slice();
    let mut take = |n: u64| {
        let (part, tail) = rest.split_at(n as usize);
        rest = tail;
        part
    };
    let slot = |v: u64| (v != u32::MAX as u64).then_some(SlotsId(v as u32));
    let mut plan = Plan {
        kernel_schema_digest: w[0],
        compiler_identity: w[1],
        router: slot(w[2]),
        locale: slot(w[3]),
        format: slot(w[4]),
        snapshot_refresh: (w[5] != u32::MAX as u64).then_some(SourcesId(w[5] as u32)),
        app_id: String::from_utf8(take(w[6]).to_vec()).unwrap(),
        snapshot_entry: String::from_utf8(take(w[7]).to_vec()).unwrap(),
        surface: String::from_utf8(take(w[8]).to_vec()).unwrap(),
        data: Cow::Owned(take(w[9]).to_vec()),
        code: Cow::Owned(take(w[10]).to_vec()),
        ..Plan::default()
    };
    let mut pool = Vec::new();
    let mut at = Vec::with_capacity(lengths.len());
    for n in lengths {
        pool.extend(n.to_le_bytes());
        at.push(u32::try_from(pool.len()).unwrap());
        pool.extend(take(n.into()));
    }
    plan.strings = crate::pool::Strings::from_semantics(pool, at);
    publish(&mut plan, &counts, &cells[..w[11] as usize]);
    Ok(plan)
}
