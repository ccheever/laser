// Included in the private Rust reference test module only. Generate the
// projection alongside real ASTs and Plans, then call the original methods.
struct Draw(u64);
impl Draw {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0).unwrap()
    }
}

fn generated_text(draw: &mut Draw, cases: usize) {
    let file=contract_syntax::parse("component App\n  resource r = foo() as shape string else fallback()\n  view\n    text \"A\"\n").unwrap();
    let mut expanded = contract_syntax::expand_mapped(&file).unwrap();
    let span = Span::point(2, 3);
    let mut bad = 0;
    let mut written = 0;
    for i in 0..cases {
        let mut name = String::new();
        let size = match i % 1024 {
            0 => 0,
            1 => 256,
            _ => draw.next() % 18,
        };
        for _ in 0..size {
            let r = draw.next();
            name.push(match r % 12 {
                0 => '@',
                1 => '\n',
                2 => '\0',
                3 => '\r',
                4 => 'é',
                5 => '🦀',
                6 => '\u{10ffff}',
                _ => char::from(u8::try_from(r % 128).unwrap()),
            });
        }
        let source = match i % 4 {
            0 => "empty",
            1 => "",
            2 => "empty\0",
            _ => "fallback",
        };
        let row = &mut expanded.root.resources[0];
        row.name = name.clone();
        row.placeholder.as_mut().unwrap().source = source.to_owned();
        let line = row.span.line;
        let reference = Sites::declared(&file, &expanded, CaptureSites::Admission);
        let len = u32::try_from(name.len()).unwrap();
        let mut text = name.as_bytes().to_vec();
        text.extend_from_slice(source.as_bytes());
        let rows = [
            3,
            0,
            len,
            line,
            len,
            u32::try_from(source.len()).unwrap(),
            ABSENT,
        ];
        let mut out = [0; 14];
        let mut bytes = vec![0; 2 * name.len() + 7];
        let n =
            cl_ffi::cl_sites_declared(&rows, &[], &[], &text, true, &mut out, &mut bytes).unwrap();
        assert_eq!(
            n as usize,
            7 * reference.resources.len(),
            "declaration {i} {name:?} {source:?}"
        );
        for (r, declared) in out.chunks_exact(7).zip(&reference.resources) {
            assert_eq!(
                &bytes[r[1] as usize..r[2] as usize],
                declared.name.as_bytes(),
                "name {i} {name:?}"
            );
            let suffix = (r[5] != ABSENT).then(|| &bytes[r[5] as usize..r[6] as usize]);
            assert_eq!(
                suffix,
                declared.component.as_ref().map(|s| s.as_bytes()),
                "suffix {i} {name:?}"
            );
            assert_eq!(
                [r[0], r[3], r[4]],
                [3, declared.span.line, declared.instance],
                "row {i} {name:?}"
            );
        }
        let attr = Written {
            span,
            name: "x".into(),
        };
        let mut path = vec![];
        let depth = if i % 997 == 0 { 128 } else { draw.next() % 7 };
        for _ in 0..depth {
            path.push(if draw.next() % 5 == 0 { 3 } else { 4 });
        }
        let mut origin = match i % 5 {
            0 => {
                path.push(0);
                Origin::Own(Some(attr))
            }
            1 => {
                path.push(2);
                Origin::Tag
            }
            2 => {
                path.push(4);
                Origin::Folded {
                    base: None,
                    parts: vec![],
                }
            }
            _ => {
                path.push(1);
                Origin::Class(name.clone(), Some(attr))
            }
        };
        for tag in path[..depth].iter().rev() {
            origin = if *tag == 3 {
                Origin::State {
                    of: Box::new(origin),
                    state: "hover",
                    span,
                }
            } else {
                Origin::Folded {
                    base: Some(Box::new(origin)),
                    parts: vec![],
                }
            };
        }
        let label = origin.label();
        let used = cl_ffi::cl_origin_label(&path, name.as_bytes(), &mut bytes).unwrap();
        assert_eq!(
            used as usize,
            label.len(),
            "label length {i} {path:?} {name:?}"
        );
        assert_eq!(
            &bytes[..label.len()],
            label.as_bytes(),
            "label {i} {path:?} {name:?}"
        );
        let at = cl_ffi::cl_origin_written(&path).unwrap();
        assert_eq!(
            at,
            origin
                .written()
                .map_or(ABSENT, |_| u32::try_from(depth).unwrap()),
            "written {i} {path:?}"
        );
        written += usize::from(at != ABSENT);
        if i % 16 == 0 {
            let byte = u8::try_from((i / 16) % 256).unwrap();
            let raw = [byte];
            let got = cl_ffi::cl_origin_label(&[1], &raw, &mut bytes).unwrap();
            let valid = std::str::from_utf8(&raw).is_ok();
            assert_eq!(got != ABSENT, valid, "UTF-8 class {i} {raw:?}");
            let got = cl_ffi::cl_sites_declared(
                &[3, 0, 1, line, ABSENT, 0, ABSENT],
                &[],
                &[],
                &raw,
                true,
                &mut out,
                &mut bytes,
            )
            .unwrap();
            assert_eq!(got != ABSENT, valid, "UTF-8 declaration {i} {raw:?}");
            bad += usize::from(!valid);
        }
    }
    assert!(written > 0 && written < cases && bad > 0);
    println!("GENERATED text {cases} written {written} invalid {bad}");
}

fn generated_arms(draw: &mut Draw, cases: usize) {
    let mut accepted = 0;
    let ops = [
        Opcode::LoadSlot,
        Opcode::LoadDerive,
        Opcode::LoadItem,
        Opcode::LoadBound,
        Opcode::LoadParam,
        Opcode::Bool,
    ];
    for (group, expression) in ["on ? 1 : 2", "!on ? -1 : -2"].into_iter().enumerate() {
        let file = contract_syntax::parse(&format!(
            "component App\n  state on = true\n  view\n    column opacity=({expression})\n"
        ))
        .unwrap();
        let ex = contract_syntax::expand_mapped(&file).unwrap();
        let mut sites = Sites::declared(&file, &ex, CaptureSites::Selection);
        let mut plan = exact_plan::builder::PlanBuilder::new(0, 0).plan().clone();
        let index = Authored::new(&file);
        let site = file.authored_attributes().next().unwrap();
        let attr = site.attribute();
        let shape = Shape::from(&site);
        let origins = [Origin::Own(Some(Written {
            span: attr.span,
            name: attr.name.clone(),
        }))];
        let mut rows = [BindingsRow {
            kind: BindingKind::Style,
            id: u16::try_from(shape.rows[0]).unwrap(),
            expr: Code::default(),
            written: true,
        }];
        let mut input = bindings(&rows, &origins);
        let (competing, styles) = (BTreeSet::new(), BTreeMap::new());
        let programs: Vec<_> = ops
            .iter()
            .flat_map(|&op| [code(op, false, group == 1), code(op, true, group == 1)])
            .collect();
        for i in (group..cases).step_by(2) {
            let mut raw = programs[draw.next() % programs.len()].clone();
            let width = match raw[0] {
                1 => 2,
                6 | 7 => 5,
                _ => 3,
            };
            for b in &mut raw[1..width] {
                *b = draw.next().to_le_bytes()[0];
            }
            let pos = draw.next() % raw.len();
            match (i / 2) % 10 {
                0 => raw[0] = ((i / 20) % 256).try_into().unwrap(),
                1 => raw.truncate(pos),
                2 => raw.push(draw.next().to_le_bytes()[0]),
                3 => raw[pos] ^= 1 << (draw.next() % 8),
                4 => raw[pos] = draw.next().to_le_bytes()[0],
                5 => raw.drain(pos..pos + 1).for_each(drop),
                6 => raw
                    .splice(pos..pos, draw.next().to_le_bytes())
                    .for_each(drop),
                _ => {}
            }
            rows[0].expr.len = raw.len().try_into().unwrap();
            input[3] = rows[0].expr.len;
            plan.code = raw.clone().into();
            sites.attribute_arms.clear();
            sites.arm_program.clear();
            index.record(
                &mut sites,
                NodesId(19),
                &plan,
                &rows,
                &origins,
                &competing,
                &[],
                None,
                &styles,
            );
            let mut info = [0; 10];
            let mut dst = [0; 34];
            let n = cl_ffi::cl_selection_record(
                19,
                0,
                0,
                &input,
                &shape.words,
                &shape.rows,
                &[],
                &[],
                ABSENT,
                ABSENT,
                attr.name.as_bytes(),
                attr.name.as_bytes(),
                shape.canonical.as_bytes(),
                &raw,
                shape.bits[0],
                shape.bits[1],
                &mut info,
                &mut dst,
            )
            .unwrap();
            assert_eq!(
                n as usize,
                sites.arm_program.len(),
                "arm length {i} {expression} {raw:?}"
            );
            assert_eq!(
                &dst[..n as usize],
                &sites.arm_program[..],
                "arm body {i} {raw:?}"
            );
            assert_eq!(
                sites.attribute_arms.len(),
                usize::from(n != 0),
                "arm count {i} {raw:?}"
            );
            if let Some(a) = sites.attribute_arms.first() {
                accepted += 1;
                assert_eq!(
                    (u64::from(info[0]) << 32) | u64::from(info[1]),
                    a.key,
                    "key {i} {raw:?}"
                );
                assert_eq!(
                    [info[2], info[3]],
                    [a.winner.offset, a.winner.len],
                    "code {i} {raw:?}"
                );
                for (id, s) in info[4..]
                    .iter()
                    .zip(a.leaves.iter().flatten().chain(&a.condition))
                {
                    assert_eq!(&shape.spans[*id as usize], s, "span {i} {raw:?}");
                }
            }
        }
    }
    assert!(accepted > 0 && accepted < cases);
    println!("GENERATED arms {cases} accepted {accepted}");
}

#[test]
fn generated_sites() {
    let mut draw = Draw(1243);
    generated_text(&mut draw, 1_000_000);
    generated_arms(&mut draw, 1_000_000);
}
