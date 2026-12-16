// Only compiled beside the original Rust functions in the scratch checkout.
#[test]
fn harvest_web_bindings_generated() {
    use crate::web_k as k;
    use exact_plan::Value;
    let Some(path) = std::env::var_os("WEB_GENERATED") else {
        return;
    };
    let n = 1_000_000usize;
    let (edge_cases, refused, nan) = compare_stack_programs(n);
    let mut seed = 0x599c_1749_4281_27dfu64;
    let mut compiled=contract::compile("routes nav\n  home \"/\" render=build\n  away \"/away\" render=build\n  notfound render=build\ncomponent App\n  state x = 1\n  derive blank = \"\"\n  view\n    text \"${x}\"\n").unwrap();
    let empty = u8::try_from(compiled.strings.iter().position(|s| s.is_empty()).unwrap()).unwrap();
    let scope = crate::expr::Scope::default()
        .with(None, None, false)
        .in_region(0)
        .with(None, None, false)
        .in_region(1);
    let routes = compiled.routes.iter().map(|r| r.name.0).collect::<Vec<_>>();
    let members = SCOPE_INSTANCE_HOOKS
        .iter()
        .map(|x| x.0)
        .collect::<Vec<_>>()
        .join(";");
    let dom_src = crate::control_emission::row_runtime();
    let mut observer=contract::compile(&format!(include_str!("bindings_window.txt"),virtualized=false)).unwrap();
    let observer_offset=observer.code.len();
    let mut list = list_fixture();
    let region = list
        .regions
        .iter()
        .find(|r| r.kind == exact_plan::RegionKind::Each)
        .unwrap();
    let key = region.key.offset as usize;
    let lit = region.subject.offset as usize;
    let (flags, list_kinds, owners, nodes, regions, bindings) = list_rows(&Plan::new(&list));
    let scope0 = crate::expr::Scope::default();
    let mut memo = [0; 4096];
    let mut steps = [0; 4096];
    let mut mem = [0; 4096];
    let mut heap = [0; 4096];
    let mut tmp = [0; 4096];
    let mut aux = [0; 4096];
    let mut text = [0; 4096];
    let mut schema = [0; 4096];
    let mut dst = [0; 512];
    let offset = compiled.code.len();
    compiled.code.to_mut().extend([6, 0, 0, 0, 0, 40]);
    let load = Code {
        offset: offset as u32,
        len: 6,
    };
    let zero = crate::expr::Scope::default();
    let slot = crate::expr::lower(&Plan::new(&compiled), load, &zero).unwrap();
    let mut writer_plan = stops::writer_fixture();
    let writer_offset = writer_plan.code.len();
    let specials = [
        -0.0f64,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
    ];
    let prefix = compiled.code.len();
    // Exercise both binary operands independently through the linked adapter.
    let operands = [specials.as_slice(), &[0.0, 1.0, f64::from_bits(0xfffc224d919a8a2d),
                    f64::from_bits(0x7ff0000000000001)]].concat();
    let mut binary_pairs = 0;
    for op in 15..=19 {
        for a in &operands {
            for b in &operands {
                let code = compiled.code.to_mut();
                code.truncate(prefix);
                code.push(0);
                code.extend(a.to_le_bytes());
                code.push(0);
                code.extend(b.to_le_bytes());
                code.extend([op, 40]);
                let root = Code { offset: prefix as u32, len: 20 };
                let plan = Plan::new(&compiled);
                let mut expected = vec![];
                let mut actual = vec![];
                encode_value(&constants::evaluate(&plan, root).unwrap(), &mut expected);
                encode_value(&adapter_constants::evaluate(&plan, root).unwrap(), &mut actual);
                assert_eq!(actual, expected, "op {op}, {:x}, {:x}", a.to_bits(), b.to_bits());
                binary_pairs += 1;
            }
        }
    }
    compiled.code.to_mut().truncate(prefix);
    let (p, mut rows) = constant_inputs(&Plan::new(&compiled), load);
    for start in (0..n).step_by(1000) {
        let mut programs = vec![];
        let data = compiled.code.to_mut();
        data.truncate(prefix);
        for i in start..start + 1000 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let x = if i < 80 {
                specials[i / 16].to_bits()
            } else {
                seed
            };
            members::observe_case(&mut observer,observer_offset,seed,None);
            stops::generated_symbol(seed, None);
            stops::writer_case(&mut writer_plan, writer_offset, seed, None);
            stops::lookup_case(
                &mut writer_plan,
                writer_offset,
                if i < 80 { 3 } else { seed },
                x,
                None,
            );
            let strings = [
                "", "nav", "na", "navbar", "ß", "🐾", "s2", "s10", "d0()", "a", "b", "s", "β", "a",
                "b", "z",
            ];
            let mut terms = [""; 16];
            for (j, slot) in terms.iter_mut().enumerate() {
                *slot = strings[((x >> (j * 4)) & 15) as usize];
            }
            arm_case(&terms[..i % 9], x, None);
            exclusion_case(x, terms[0], None);
            compare_versions(&terms[..i % 17], (x >> 32) & 1 != 0);
            let mut append = |bytes: &[u8]| {
                let c = Code {
                    offset: data.len() as u32,
                    len: bytes.len() as u32,
                };
                data.extend(bytes);
                c
            };
            let mut guard = vec![10, (x % 3) as u8, 0, 12, 1, 0, 2];
            guard.extend(routes[i % routes.len()].to_le_bytes());
            guard.extend([21 + (x & 1) as u8, 40]);
            match x % 8 {
                1 => guard.rotate_left(6),
                2 => guard = vec![6, 0, 0, 0, 0, 40],
                3 => guard.splice(12..12, [27]).for_each(drop),
                4 => guard[4] = 0,
                5 => guard.truncate(6),
                6 => guard = vec![1, 1, 40],
                _ => {}
            }
            if i % 4 == 0 {
                let mut pre = vec![0];
                pre.extend(x.to_le_bytes());
                pre.extend(guard);
                guard = pre;
            }
            let g = append(&guard);
            let mut expr = vec![0];
            expr.extend(x.to_le_bytes());
            match i % 16 {
                0 => expr.push(20),
                1 => expr.push(5),
                2 => expr.extend(
                    [0].into_iter()
                        .chain((x.rotate_left(19)).to_le_bytes())
                        .chain([15]),
                ),
                3 => expr.extend([0].into_iter().chain(x.to_le_bytes()).chain([21])),
                4 => expr.extend([4, 14, 2, 0, 0, 0]),
                5 => expr.extend([33, 3]),
                6 => expr.extend([36, 6, 0, 0, 0, 0]),
                7 => expr.push((i / 16) as u8),
                8 => expr.extend(vec![5; (x % 32) as usize]),
                9 => expr.truncate(x as usize % 9),
                10 => expr.extend([5, 32]),
                11 => expr.extend([36, 3, 32]),
                12 => expr.extend([36, 2, empty, 0, 0, 0]),
                13 => expr.extend([5, 5, 32, 32, 20]),
                14 => expr.extend([36, 7, 0, 0, 0, 0]),
                _ => {}
            }
            expr.push(40);
            let c = append(&expr);
            let mut raw = vec![i as u8];
            raw.extend(x.to_le_bytes());
            raw.truncate(x as usize % 10);
            raw.push(40);
            let r = append(&raw);
            programs.push((g, c, r, x));
        }
        let plan = Plan::new(&compiled);
        let kinds = plan
            .slots
            .iter()
            .map(|s| plan.type_(s.ty).kind as u8)
            .collect::<Vec<_>>();
        let owned = plan
            .slots
            .iter()
            .map(|s| s.owner.is_some() as u8)
            .collect::<Vec<_>>();
        for (j, (g, c, r, x)) in programs.into_iter().enumerate() {
            let i = start + j;
            for code in [g, c, r] {
                let data = plan.code(code);
                let direct = stops::direct_read(&plan, code)
                    .map_or(0, |(op, id)| ((op as u64 + 1) << 32) | id as u64);
                assert_eq!(
                    k::web_bindings_direct_read(data).unwrap(),
                    direct,
                    "{i}: {data:?}"
                );
                assert_eq!(
                    k::web_bindings_scalar_leaf(data, &kinds).unwrap(),
                    crate::binding_elide::is_proven_o1_scalar_leaf(&plan, code),
                    "{i}: {data:?}"
                );
            }
            let guard = plan.code(g);
            assert_eq!(
                k::web_binding_members_read(guard, &owned).unwrap(),
                members::probe_guard(&plan, g),
                "{i}: {guard:?}"
            );
            members::generated_visit(&plan, g, &scope, &routes, (x & 1) as u32, i);
            rows[0] = c.offset;
            rows[1] = c.len;
            let mut expected = vec![];
            if let Some(v) = constants::evaluate(&plan, c) {
                encode_value(&v, &mut expected)
            }
            let size = k::web_bindings_constant(
                u32::from(cfg!(target_arch = "aarch64")),
                &plan.code,
                &p,
                &rows,
                &mut memo,
                &mut steps,
                &mut mem,
                &mut heap,
                &mut tmp,
                &mut aux,
                &mut text,
                &mut schema,
                &mut dst,
            )
            .unwrap();
            assert_eq!(size, expected.len() as i64, "{i}: {:?}", plan.code(c));
            let actual = &dst[..size as usize];
            // Compare the entire wire value, including NaN signs and payloads.
            assert_eq!(actual, expected.as_slice(), "{i}: {:?}", plan.code(c));
            let part = ["", "\n", "\u{0}", "β", "🐾", "\r\n", "{}", "'"][x as usize % 8];
            let noise = format!("{part}{x:x}{}", part.repeat((x >> 32) as usize % 8));
            let answer = members::generated_answer(&plan, g, i % 3, &noise);
            let actual = k::web_bindings_visit_answer(
                guard,
                &p,
                &rows,
                (i % 3) as u32,
                noise.as_bytes(),
                &mut steps,
                &mut mem,
                &mut heap,
                &mut tmp,
                &mut aux,
                &mut text,
                &mut schema,
            )
            .unwrap();
            assert_eq!(actual, answer, "{i}: {guard:?} {noise:?}");
            list.code.to_mut()[lit..lit + 6].copy_from_slice(&[
                if x % 5 == 0 { 6 } else { 8 },
                x as u8,
                (x >> 8) as u8,
                (x >> 16) as u8,
                (x >> 24) as u8,
                40,
            ]);
            list.code.to_mut()[key] = if i % 4 == 0 { 6 } else { 10 };
            let mut lp = Plan::new(&list);
            lp.facts.release_single_session = true;
            assert_eq!(
                k::web_bindings_passive(
                    flags,
                    &lp.code,
                    &list_kinds,
                    &owners,
                    &nodes,
                    &regions,
                    &bindings
                )
                .unwrap(),
                crate::binding_elide::passive_lists(&lp),
                "{i} {x:x}"
            );
            member_case(i, x as u32, &noise, None);
            let mut sc = scope0.clone();
            sc.enclosing_kept = Some(if i % 2 == 0 {
                format!("[{noise}]")
            } else {
                noise.clone()
            });
            let deps = vec![noise.clone()];
            let mut varied = sc.clone();
            varied.flat = x & 1 != 0;
            compare_plan_row(
                &lp,
                &varied,
                x as u32,
                deps.clone(),
                x & 2 != 0,
                x & 4 != 0,
                None,
            );
            let rp = crate::binding_elide::RowPlan::new(&lp, &sc, deps.clone(), vec![], false);
            let normalized = rp.key.as_ref().unwrap();
            assert_eq!(
                k::web_bindings_row_action(
                    1,
                    18,
                    sc.enclosing_kept.as_ref().unwrap().as_bytes(),
                    normalized.as_bytes()
                )
                .unwrap(),
                rp.dominated as u32,
                "{i} {noise:?}"
            );
            let slots = [x as u32 as u64];
            let size = k::web_bindings_row(
                i as u64,
                false,
                &slots,
                normalized.as_bytes(),
                noise.as_bytes(),
                &[],
                &mut dst,
            )
            .unwrap();
            let rp = crate::binding_elide::RowPlan::new(
                &plan,
                &scope0,
                deps,
                vec![slots[0] as usize],
                false,
            );
            plan.facts.binding_graph.set(true);
            let answer = crate::binding_elide::row_with(
                &plan,
                i,
                &scope0,
                rp,
                noise.clone(),
                &mut crate::census::Census::default(),
            )
            .unwrap();
            assert_eq!(size, answer.len() as i64, "{i} {noise:?}");
            assert_eq!(&dst[..answer.len()], answer.as_bytes(), "{i} {noise:?}");
            let css = match i % 6 {
                0 => serde_json::to_string(&noise).unwrap(),
                1 => format!("  \"{x:x}\\u{:04x}\"\n", x as u16),
                2 => format!("\"{noise}\""),
                3 => format!("{part} {x} %"),
                4 => format!("\"\\uD800\\u{:04x}\"", x as u16),
                _ => format!("{noise} {x} {part}"),
            };
            assert_eq!(
                k::web_bindings_css(css.as_bytes()).unwrap(),
                css_flags(&css),
                "{i} {css:?}"
            );
            compare_parts(
                i,
                (x as u32) & 63,
                &css,
                part,
                if x & 512 != 0 { &css } else { &noise },
                None,
            );
            let cold = x & 1 != 0;
            let anchor = if cold {
                "restore(saved);turn.error=error;"
            } else {
                "function putBack(saved){"
            };
            let source = format!(
                "{}{}{}",
                noise,
                anchor.repeat(i % 3),
                &anchor[..x as usize % anchor.len()]
            );
            assert_eq!(
                k::emit(0, cold as u32, &source),
                rollback(&source, cold),
                "{i}: {source:?}"
            );
            let source = if i % 128 == 0 {
                format!("{noise}{dom_src}")
            } else {
                noise.clone()
            };
            let f = (x & 3) as u32;
            assert_eq!(
                k::extended(12, f, &source, part, &noise, 0, 0),
                dom(&source, cold, part, f & 2 != 0, &noise),
                "{i}: {source:?}"
            );
            let source = if i % 128 == 0 {
                format!("{members}{noise}")
            } else {
                noise.clone()
            };
            let count = x as u32;
            assert_eq!(
                k::extended(13, 0, &source, "", "", plan.nodes.len() as u32, count),
                scope_runtime(&plan, &source, count as usize, false),
                "{i}: {source:?}"
            );
            let value = if i < 5 {
                specials[i]
            } else {
                (x as i32) as f64 / 16.
            };
            let last = if i < 5 { specials[(i + 1) % 5] } else { -0. };
            let stops = [value, last];
            let expected = stops::print(&plan, load, &zero, &stops, &mut |v| {
                Ok(
                    if matches!(v,Value::Number(n) if n.to_bits()==value.to_bits()) {
                        noise.clone()
                    } else {
                        part.into()
                    },
                )
            })
            .unwrap();
            let css = format!("{part}{noise}");
            let size = k::web_bindings_print(
                slot.as_bytes(),
                &[value.to_bits(), last.to_bits()],
                css.as_bytes(),
                &[part.len() as u32, css.len() as u32],
                &mut dst,
            )
            .unwrap();
            assert_eq!(size, expected.len() as i64, "{i} {css:?} {value}");
            assert_eq!(
                &dst[..size as usize],
                expected.as_bytes(),
                "{i} {css:?} {value}"
            );
        }
        if start % 100000 == 0 {
            eprintln!("generated through {}", start + 1000);
        }
    }
    std::fs::write(path,serde_json::to_vec(&serde_json::json!({"stack":{"programs":n,"seed":"381ae3bdcb50a10d","edges":edge_cases,"refused":refused,"nan":nan},"target":std::env::consts::ARCH,"seed":"599c1749428127df","inputs_per_entry":n,"extra_binary_pairs":binary_pairs,"entries":["constant","direct_read","scalar_leaf","members_read","name_guard","visit_name","visit_answer","passive","row_action","row","css","emit","dom","scope_runtime","print","versions","exclusions","plan_row","writers","stop_lookup","member_region","arms","style_text","style_parts","symbol","member_policy","reached"]})).unwrap()).unwrap();
}
