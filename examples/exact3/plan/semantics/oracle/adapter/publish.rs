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
    let (fields, rows, text) = columns(p);
    let present = presence(p);
    let mut scratch = vec![0; rows.len()];
    let mut counts = [0; table_id::COUNT];
    let mut offsets = vec![0; p.strings.len()];
    let mut w = [0; 12];
    let mut cells = vec![0; rows.len()];
    // columns includes three prefixed labels. The output labels omit
    // their offsets and the K string pool retains its prefixes.
    let mut raw = vec![0; text.len() - 12 + p.data.len() + p.code.len()];
    let tag = ffi::plan_semantics_redecode(
        &fields,
        &rows,
        &text,
        &p.data,
        &p.code,
        &present,
        &mut scratch,
        &mut counts,
        &mut offsets,
        &mut w,
        &mut cells,
        &mut raw,
    )
    .unwrap();
    // This image was freshly encoded. Invalid user references, bytecode,
    // surfaces and semantic errors are still observable here.
    if tag != 0 {
        use PlanError::*;
        if tag == 38 {
            panic!(
                "table `{}` exceeds Format-7 24-bit row limit",
                table_id::name(w[0] as u8)
            );
        }
        let table = label(w[0]);
        let field = || field_name(table, w[2]).unwrap();
        let row = w[1] as u32;
        return Err(match tag {
            5 => WrongSurface {
                plan: if w[3] >> 32 == 0 {
                    "gui".into()
                } else {
                    p.surface.clone()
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
    plan.strings = crate::pool::Strings::from_semantics(rest.to_vec(), offsets);
    publish(&mut plan, &counts, &cells[..w[11] as usize]);
    Ok(plan)
}

pub(super) fn design<'a>(p: &Plan, next: &'a Plan) -> Option<Cow<'a, Plan>> {
    let (fields, rows, text) = columns(p);
    let (other, rows2, text2) = columns(next);
    let mut left = vec![0; p.strings.len()];
    let mut right = vec![0; next.strings.len()];
    let mut ids = vec![0; p.theme.len() + p.theme_slices.len()];
    let mut sources = vec![0; next.theme.len() + next.theme_slices.len()];
    let mut picks = vec![0; left.len() + ids.len()];
    let mut mapped = vec![0; ids.len()];
    let mut offsets = vec![0; picks.len()];
    let mut pool = vec![0; text.len() + text2.len()];
    let mut size = [0; 2];
    let present = presence(p);
    let present2 = presence(next);
    loop {
        let status = ffi::plan_semantics_design(
            &fields,
            &rows,
            &text,
            &p.data,
            &p.code,
            &present,
            &other,
            &rows2,
            &text2,
            &next.data,
            &next.code,
            &present2,
            &mut left,
            &mut right,
            &mut ids,
            &mut sources,
            &mut picks,
            &mut mapped,
            &mut offsets,
            &mut size,
            &mut pool,
        )
        .unwrap();
        match status {
            0 => return None,
            1 => return Some(Cow::Borrowed(next)),
            2 => break,
            3 if (size[0] as usize) > pool.len() => pool.resize(size[0] as usize, 0),
            _ => panic!("design refusal {status}"),
        }
    }
    pool.truncate(size[0] as usize);
    offsets.truncate(size[1] as usize);
    let mut live = p.clone();
    live.strings = crate::pool::Strings::from_semantics(pool, offsets);
    for (field, id) in live
        .theme
        .iter_mut()
        .map(|r| &mut r.value)
        .chain(live.theme_slices.iter_mut().map(|r| &mut r.value))
        .zip(mapped)
    {
        *field = StrId(id);
    }
    Some(Cow::Owned(live))
}
