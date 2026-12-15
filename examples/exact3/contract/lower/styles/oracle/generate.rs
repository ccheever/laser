// Seeded text comparisons using the same private functions as capture.rs.
#![allow(dead_code)]
mod tags {
    pub use contract_lower::tags::*;
    // The instrumented bindings observe calls in this standalone executable.
    pub fn record(_: &str) {}
}
use contract_syntax::Span;
use exact_kernel_style::{StyleId, style::theme::typeface};
use exact_plan::StacksId;
use std::collections::BTreeMap;

mod error;
use error::{LowerError, err};
mod k {
    include!("abi/catalog.rs");
}
include!("face_types.rs");
include!("face_body.rs");
include!("face_data.rs");
include!("type_rows.rs");
include!("lengths.rs");
include!("words.rs");
mod shorthand {
    include!("short_words.rs");
    pub(super) fn split(text: &str) -> Vec<&str> {
        words(text)
    }
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }
    fn pick<T: Copy>(&mut self, values: &[T]) -> T {
        values[self.next() % values.len()]
    }
}

mod absolute {
    use super::{Rng, k};
    include!("absolute_ref.rs");

    pub fn compare(rng: &mut Rng, stream: &str) {
        let span = Span::default();
        let tag = rng.pick(&["text", "scroll", "canvas", "image", stream]);
        let name = rng.pick(&[
            "position",
            "position",
            "-exact-exit-animation",
            "-exact-layout-transition",
            "height",
            stream,
        ]);
        let text = rng.pick(&["sticky", "static", "relative", "absolute", stream]);
        let value = if rng.next() % 4 == 0 {
            Expr::Ident(text.into(), span)
        } else {
            Expr::Str(text.into(), span)
        };
        let row = Attr {
            name: name.into(),
            value,
            written: true,
            span,
        };
        let (attrs, class) = if rng.next() % 2 == 0 {
            (vec![row], vec![])
        } else {
            (vec![], vec![row])
        };
        let nodes = [Node::Element {
            tag: tag.into(),
            attrs,
            children: vec![],
            span,
            positional: vec![],
            instance: 0,
        }];
        let cx = Lowerer {
            class: Ok(&class),
            components: Components { defs: vec![] },
        };
        let events = input::view(&nodes, |_| class.clone());
        assert_eq!(
            k::cl_styles_absolute(&events, &[], &mut []).unwrap(),
            cx.may_hold_absolute(&nodes) as u32,
            "{tag:?} {name:?} {text:?}"
        );
    }
}
// Exercise index movement separately from expression projection. Use the
// ordinary Rust maps as the reference for publication and first access.
fn compare_indices(rng: &mut Rng, value: &str) {
    use std::collections::HashMap;
    let first = rng.pick(&["", "x", "é", "a\0b", "天", value]);
    let second = rng.pick(&[first, "X", "é", "x", "🦊", value]);
    let keys = [first, second, value, first];
    let mut classes = BTreeMap::new();
    let mut omissions = BTreeMap::new();
    let mut index = [0; 12];
    let mut arena = vec![0; first.len() + second.len() + value.len() + 12];
    // A parameterized homonym before every declaration must not publish
    // a row. Interleave selection with stores so later duplicates see it.
    let mut decls = Vec::new();
    for name in keys {
        for params in [1u32, 0] {
            decls.extend(params.to_le_bytes());
            decls.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
            decls.extend(name.as_bytes());
        }
    }
    let mut cursor = [0; 4];
    let mut offset = 0;
    for (i, &name) in keys.iter().enumerate() {
        let duplicate = u32::from(classes.contains_key(name));
        let next = k::cl_styles_class_index(&index, &arena, &decls, &mut cursor).unwrap();
        assert_eq!(next, 1, "{i} {keys:?}");
        let len = name.len() as u32;
        offset += 2 * (8 + len);
        assert_eq!(
            cursor,
            [offset, 2 * i as u32 + 1, duplicate, offset - len - 4]
        );
        let id = (classes.len() + 1) as u32;
        let handle = *classes.entry(name).or_insert(id);
        let hidden = rng.next() & 1 == 1;
        let mut bytes = vec![0; name.len() + 64];
        let result =
            k::cl_styles_class_publish(name.as_bytes(), duplicate, u32::from(hidden), &mut bytes)
                .unwrap();
        assert_eq!(result >> 32, 1 + u64::from(hidden));
        let message = if duplicate == 0 {
            String::new()
        } else {
            format!("lower-style-duplicate\0`style {name}` is declared twice")
        };
        assert_eq!(&bytes[..result as u32 as usize], message.as_bytes());
        if hidden {
            omissions.insert(name, handle);
        } else {
            omissions.remove(name);
        }
        let stored = k::cl_styles_class_store(
            name.as_bytes(),
            1 + u32::from(hidden),
            &mut index,
            &mut arena,
        )
        .unwrap();
        assert_eq!(stored, handle, "{i} {keys:?}");
        assert_eq!(index[0] as usize, classes.len());
        assert_eq!(index[2] as usize, omissions.len());
        let query = rng.pick(&[first, second, value, name, "absent"]);
        for (omitted, table) in [(false, &classes), (true, &omissions)] {
            let actual =
                k::cl_styles_class_read(query.as_bytes(), omitted, &index, &arena).unwrap();
            assert_eq!(
                actual,
                table.get(query).copied().unwrap_or_default(),
                "{keys:?} {query:?}"
            );
        }
    }

    assert_eq!(
        k::cl_styles_class_index(&index, &arena, &decls, &mut cursor).unwrap(),
        0
    );

    let mut roots = HashMap::new();
    let mut names = Vec::new();
    let mut graph = Vec::new();
    let mut computed = Vec::new();
    let mut other = vec![0u64; 9];
    let mut slots = vec![0u64; 9];
    for (i, &name) in keys.iter().enumerate() {
        let start = names.len() as u32;
        names.extend(name.as_bytes());
        graph.push(6);
        computed.push(7);
        let call = graph.len() as u32;
        graph.extend(u32::MAX.to_le_bytes());
        computed.extend(u32::MAX.to_le_bytes());
        if i == 2 {
            let mut next = vec![u64::MAX; 17];
            assert!(k::cl_styles_fold_grow(&names, &slots, &mut next).unwrap());
            slots = next;
            let mut next = vec![u64::MAX; 17];
            assert!(k::cl_styles_fold_grow(&names, &other, &mut next).unwrap());
            other = next;
        }
        let expected = roots
            .get(name)
            .copied()
            .map_or(0, |id: u32| 1u64 << 32 | u64::from(id));
        let code = k::cl_styles_fold_link(&graph, &names, start, call, &mut slots).unwrap();
        assert_eq!(code, expected, "{keys:?} {name:?}");
        let code = k::cl_styles_computed_link(&computed, &names, start, call, &mut other).unwrap();
        assert_eq!(code, expected, "{keys:?} {name:?}");
        assert_eq!(slots, other);
        let target = *roots
            .entry(name)
            .or_insert_with(|| rng.pick(&[0, u32::MAX, rng.0 as u32]));
        graph[call as usize..].copy_from_slice(&target.to_le_bytes());
        computed[call as usize..].copy_from_slice(&target.to_le_bytes());
        assert_eq!(slots[0] as usize, roots.len());
    }
}

// Compute expected destinations from the recursive syntax shape. The
// second branch must keep the first result live during its whole visit.
fn compare_components(rng: &mut Rng) {
    struct Tree {
        kinds: Vec<u8>,
        plan: Vec<u32>,
        slots: Vec<u32>,
        peak: u32,
        part: u32,
    }
    impl Tree {
        fn visit(&mut self, rng: &mut Rng, depth: u8, target: u32) {
            let at = self.kinds.len() as u32;
            let kind = if depth == 0 {
                rng.pick(&[1, 3])
            } else {
                rng.pick(&[1, 3, 4, 5, 6])
            };
            self.kinds.push(kind);
            self.peak = self.peak.max(target + 1);
            let mut other = u32::MAX;
            let op = match kind {
                4 | 5 => {
                    self.visit(rng, depth - 1, target);
                    other = target + 1;
                    self.visit(rng, depth - 1, other);
                    10 + u32::from(kind)
                }
                6 => {
                    self.visit(rng, depth - 1, target);
                    16
                }
                3 if self.part == 0 => 3,
                _ => 0,
            };
            self.plan.extend([at, op, self.part]);
            self.slots.extend([other, target]);
        }
    }
    let mut tree = Tree {
        kinds: Vec::new(),
        plan: Vec::new(),
        slots: Vec::new(),
        peak: 0,
        part: (rng.next() & 1) as u32,
    };
    tree.visit(rng, 5, 0);
    tree.slots[0] = tree.peak;
    let n = tree.kinds.len();
    let mut slots = [99; 126];
    let mut plan = [99; 189];
    let used = k::cl_styles_component(
        b"vertical-align",
        &tree.kinds,
        &[0; 63][..n],
        tree.part,
        &mut slots[..2 * n],
        &mut plan[..3 * n],
    )
    .unwrap();
    assert_eq!(used as usize, 3 * n);
    assert_eq!(&plan[..3 * n], tree.plan, "{:?}", tree.kinds);
    assert_eq!(&slots[..2 * n], tree.slots, "{:?}", tree.kinds);
}

// Assign slots recursively, keeping the right siblings live until
// their parent can consume them. A prefix missing its last leaf must fail.
fn compare_state_slots(rng: &mut Rng) {
    fn visit(rng: &mut Rng, depth: u8, slot: u32, nodes: &mut Vec<u32>, slots: &mut Vec<u32>) {
        let op = if depth == 0 {
            rng.pick(&[1, 2, 3, 6, 11])
        } else {
            rng.pick(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])
        };
        nodes.push(((rng.next() as u32 & 31) << 4) | op);
        slots.push(slot);
        match op {
            4 | 5 | 7..=9 => {
                if op == 8 {
                    visit(rng, depth - 1, slot + 2, nodes, slots);
                }
                visit(rng, depth - 1, slot + 1, nodes, slots);
                visit(rng, depth - 1, slot, nodes, slots);
            }
            10 => visit(rng, depth - 1, slot, nodes, slots),
            _ => {}
        }
    }
    let mut nodes = Vec::new();
    let mut expected = Vec::new();
    visit(rng, 4, 0, &mut nodes, &mut expected);
    let mut slots = [u32::MAX; 121];
    let actual = &mut slots[..nodes.len()];
    let peak = k::cl_styles_state_slots(&nodes, 32, actual).unwrap();
    assert_eq!(peak, expected.iter().max().unwrap() + 1);
    assert_eq!(actual, expected.as_slice(), "{nodes:?}");
    nodes.pop();
    assert_eq!(k::cl_styles_state_slots(&nodes, 32, actual).unwrap(), 0);
}

mod disabled_look {
    use contract_syntax::{Attr, Expr};
    include!("state_reads.rs");
}

mod state_projection {
    use super::{LowerError, Span, err, k as cl_ffi};
    use contract_syntax::{BinOp, Expr};
    include!("state_choose_adapter.rs");
}

mod state_reference {
    use super::{LowerError, Rng, Span, err, state_projection};
    use contract_syntax::{BinOp, Expr};
    include!("state_choose_body.rs");
    include!("state_tree.rs");

    fn grow(shape: &mut String, rng: &mut Rng, depth: u8) {
        let kind = if depth == 0 {
            rng.pick(&['v', 'n', 'l'])
        } else {
            rng.pick(&['n', 'l', 'v', 't', 't', 'x', '雪', '$'])
        };
        shape.push(kind);
        if !matches!(kind, 'n' | 'l' | 'v') {
            grow(shape, rng, depth - 1);
            grow(shape, rng, depth - 1);
        }
    }

    pub fn compare(rng: &mut Rng) {
        let mut shape = String::new();
        grow(&mut shape, rng, 4);
        let value = tree(&mut shape.chars(), &mut 0);
        let outer = Span::point(502, 1);
        let condition = Expr::Ident("on".into(), Span::point(501, 1));
        let span = Span::point(503, 2);
        let under = match rng.pick(&["", "", "x", "雪", "$state-base", "y"]) {
            "" => Expr::None(span),
            key => Expr::Ident(key.into(), span),
        };
        let expected = choose(condition.clone(), value.clone(), under.clone(), outer);
        let actual = state_projection::choose(condition, value, under.clone(), outer);
        assert_eq!(actual, expected, "shape {shape:?} base {under:?}");
    }
}

mod placement {
    use contract_syntax::{Attr, Expr};
    include!("state_place_cases.rs");

    // Consume the same output stream that capture.rs commits. The
    // reference reports the original positions of each press call,
    // including the calls whose rows are later overwritten.
    fn emit(group: &str, _: &str, input: &[u8], count: u64, expected: &[u8]) {
        assert_eq!(group, "state_place");
        let folds = input[1] as usize;
        let mut plan = [0; 5 + 3 * 16];
        let n = k::cl_styles_state_place(
            &input[3..],
            input[0].into(),
            input[1].into(),
            input[2] == 1,
            &mut plan,
        )
        .unwrap() as usize;
        assert!(n <= 16, "{input:?}");
        let plan = &plan[..5 + 3 * n];
        assert_eq!(count, plan[0] as u64, "{input:?}");
        for (i, &v) in expected[..5].iter().enumerate() {
            assert_eq!(plan[i], u32::from(v), "{input:?}");
        }
        let size = plan[0] as usize;
        let base = plan[2] as usize;
        let flags = &mut [2; 20][..size - base];
        let mut early = [u32::MAX; 16];
        let source = [1, 0, 0, 0];
        let used = k::cl_styles_state_finish(plan, &source[..folds], &mut early, flags).unwrap();
        assert_eq!(used, u32::from(expected[5]), "{input:?}");
        let start = 7 + size;
        let stop = start + flags.len();
        assert_eq!(flags, &expected[start..stop], "{input:?}");
        for (i, &v) in early[..used as usize].iter().enumerate() {
            assert_eq!(v, u32::from(expected[stop + i]), "{input:?}");
        }
        let mut trace = stop + used as usize;
        for (i, row) in plan[5..].chunks_exact(3).enumerate() {
            if !matches!(row[1], 0 | 3) {
                assert_eq!(expected[trace] as usize, i, "{input:?}");
                trace += 1;
            }
            if row[1] >= 2 {
                assert_eq!(expected[7 + row[2] as usize] as usize, i, "{input:?}");
            }
        }
        assert_eq!(trace, expected.len(), "{input:?}");
    }

    pub fn compare(rng: &mut Rng) {
        let mut names = [""; 16];
        let n = rng.next() % 17;
        for name in &mut names[..n] {
            *name = rng.pick(&[
                ":active scale",
                ":active color",
                ":active scale",
                ":active opacity",
                ":disabled color",
                ":hover color",
                ":checked color",
                ":active",
                "disabled",
                "opacity",
                "x",
                "x",
                "雪",
                "",
                ":active 雪",
                "::placeholder color",
            ]);
        }
        sample(&names[..n], rng.next() % (n + 2), rng.next() % 5);
    }
}

mod json_output {
    use super::{Rng, k};
    use serde_json::{Value, json};
    include!("atom_json_input.rs");

    pub fn compare(rng: &mut Rng, text: &str) {
        let special = rng.pick(&["", "\"\\", "\0\t\n", "Ä💠", "\x08\x0c\r", "\x1f"]);
        let name = format!("{special}{text}");
        let number = f64::from_bits(rng.next() as u64);
        let mut row = json!({"name": name});
        row[rng.pick(&["link", "prefix"])] = json!("💠\"\n");
        if number.is_finite() {
            row["border"] = json!(number);
        }
        let mut input = Vec::new();
        atom_projection(&mut input, row.as_object().unwrap(), &name);
        let mut expected = Value::Array(vec![row]).to_string();
        let mut dst = vec![0; expected.len()];
        assert_eq!(k::cl_styles_atom_json_size(&input).unwrap(), expected.len() as u64);
        let n = k::cl_styles_atom_json(&input, &mut dst).unwrap();
        assert_eq!(n, expected.len() as u64, "{name:?} {number}");
        assert_eq!(dst, expected.as_bytes());

        let id = rng.next() as u8;
        input.clear();
        input.extend((name.len() as u32).to_le_bytes());
        input.extend(name.as_bytes());
        input.extend((16 + text.len() as u32).to_le_bytes());
        input.extend([id, 1]);
        input.extend((text.len() as u32).to_le_bytes());
        input.extend(text.as_bytes());
        input.extend([id, 2]);
        input.extend(number.to_le_bytes());
        expected = json!({(name.clone()): [[id, text], [id, number]]}).to_string();
        dst.resize(expected.len(), 0);
        assert_eq!(k::cl_styles_decor_json_size(&input).unwrap(), expected.len() as u64);
        let n = k::cl_styles_decor_json(&input, &mut dst).unwrap();
        assert_eq!(n, expected.len() as u64, "{name:?} {number}");
        assert_eq!(dst, expected.as_bytes());

        let split = 4 + name.len();
        let mut data = vec![0; input.len()];
        let mut index = [0; 3];
        let phase = k::cl_styles_decor_insert(
            name.as_bytes(), &input[split + 4..], &mut index, &mut data,
        ).unwrap();
        assert_eq!(phase, 6);
        assert_eq!(data, input);
        let mut keys = vec![0; split];
        let used = k::cl_styles_decor_keys(&index, &data, &mut keys).unwrap();
        assert_eq!(used as usize, split);
        assert_eq!(keys, &input[..split]);

        // Repeated aliases replace an entry and the remaining names sort
        // by their UTF-8 bytes. A missing source exposes no global names.
        let mut aliases = Vec::new();
        for key in ["雪", "a", "雪"] {
            aliases.extend(7u32.to_le_bytes());
            aliases.extend((key.len() as u32).to_le_bytes());
            aliases.extend(key.as_bytes());
            aliases.extend(&keys);
        }
        let mut visible = Vec::new();
        for key in ["a", "雪"] {
            visible.extend((key.len() as u32).to_le_bytes());
            visible.extend(key.as_bytes());
            visible.extend(&input[split..]);
        }
        let mut plan = [0; 6];
        for (scopes, source, table, bytes) in [
            (0, 7, &[][..], input.as_slice()),
            (1, 7, aliases.as_slice(), visible.as_slice()),
            (1, 8, aliases.as_slice(), &[][..]),
        ] {
            let size = k::cl_styles_decor_size(
                &keys, table, scopes, source, &index, &data, &mut plan,
            ).unwrap();
            assert_eq!(size, bytes.len() as u64);
            let mut selected = vec![0; bytes.len()];
            let written = k::cl_styles_decor_select(
                &keys, table, scopes, source, &index, &data, &mut plan, &mut selected,
            ).unwrap();
            assert_eq!(written, size);
            assert_eq!(selected, bytes);
        }
        aliases.pop();
        let bad = k::cl_styles_decor_size(
            &keys, &aliases, 1, 7, &index, &data, &mut plan,
        ).unwrap();
        assert_eq!(bad, u64::MAX);
    }

    pub fn invalid(key: &[u8], dst: &mut [u8]) {
        let mut atom = vec![1];
        atom.resize(18, 0);
        atom.extend([1, 0, 0, 0, b'x']);
        atom.extend(key);
        atom.extend([0; 8]);
        assert_eq!(k::cl_styles_atom_json_size(&atom).unwrap(), u64::MAX);
        assert_eq!(k::cl_styles_atom_json(&atom, dst).unwrap(), u64::MAX);
        let mut decor = key.to_vec();
        decor.extend([0; 4]);
        assert_eq!(k::cl_styles_decor_json_size(&decor).unwrap(), u64::MAX);
        assert_eq!(k::cl_styles_decor_json(&decor, dst).unwrap(), u64::MAX);
    }
}

mod packed_atoms {
    use super::{Rng, k};

    fn piece(dst: &mut Vec<u8>, bytes: &[u8]) {
        dst.extend((bytes.len() as u32).to_le_bytes());
        dst.extend(bytes);
    }

    pub fn paint(rng: &mut Rng, text: &str) {
        let mut input = Vec::new();
        let mut table = std::collections::BTreeMap::new();
        let count = rng.next() % 9;
        for i in 0..count {
            let name = rng.pick(&["", "x", "x:checked", "x:hover", "Ω", text]);
            let tag = rng.next() % 3;
            let name_bytes = name.as_bytes();
            piece(&mut input, name_bytes);
            input.push(tag as u8);
            let mut rows = vec![i as u8, 1];
            piece(&mut rows, name_bytes);
            piece(&mut input, &rows);
            let key = format!("{name}{}", ["", ":hover", ":checked"][tag]);
            table.insert(key, rows);
        }
        let mut expected = Vec::new();
        for (key, rows) in table {
            piece(&mut expected, key.as_bytes());
            piece(&mut expected, &rows);
        }
        let mut dst = vec![0; expected.len()];
        let length = k::cl_styles_atom_paint(&input, &mut dst).unwrap();
        assert_eq!(length as usize, expected.len());
        assert_eq!(dst, expected);
        if !input.is_empty() {
            input.pop();
            assert_eq!(k::cl_styles_atom_paint(&input, &mut dst).unwrap(), u32::MAX);
        }
    }

    pub fn compare(rng: &mut Rng, text: &str) {
        let name = rng.pick(&["tag", "Ω", "x", "🎵", "a\0b"]).as_bytes();
        let kind = rng.pick(&[1u8, 2]);
        let key = rng.next() as u64 % 3;
        let width = rng.pick(&[0.0f64, 2.75, -0.0, 3.0]);
        let role = rng.pick(&["", "action", "button"]).as_bytes();
        let value = text.as_bytes();
        let word = (value.len() as u64) << 32;
        let bits = rng.next() as u64;
        let id = rng.next() as u8;
        let mut state = [
            value.len() as u64, 3, word, 0, word, width.to_bits(), 1, 2, 0, 1, key, 0, 0,
            key, u64::from(id), 1, word,
            key, 23, 2, bits,
            key, 17, 1, word,
        ];

        let mut body = Vec::new();
        piece(&mut body, name);
        body.push(kind);
        piece(&mut body, value);
        let mut expected = Vec::new();
        piece(&mut expected, &body);
        body.clear();
        body.extend([kind, 1]);
        body.extend(width.to_le_bytes());
        piece(&mut body, value);
        piece(&mut body, b"");
        piece(&mut body, value);
        piece(&mut expected, &body);
        let mut row = body.clone();
        let alias = "項🎵".as_bytes();
        piece(&mut row, alias);
        body.clear();
        piece(&mut body, value);
        piece(&mut body, role);
        piece(&mut expected, &body);
        row.extend_from_slice(&body);
        let mut paints = Vec::new();
        if key != 0 {
            piece(&mut paints, alias);
            paints.extend([0; 5]);
            expected.extend([0; 5]);
        }
        expected.push(key as u8);
        body.clear();
        body.extend([id, 1]);
        piece(&mut body, value);
        body.extend([23, 2]);
        body.extend(bits.to_le_bytes());
        body.extend([17, 1]);
        piece(&mut body, value);
        piece(&mut expected, &body);

        piece(&mut paints, alias);
        paints.push(key as u8);
        piece(&mut paints, &body);

        let n = k::cl_styles_atom_capacity(
            name.len() as u32, value.len() as u32, role.len() as u32, value.len() as u32, &state,
        ).unwrap();
        assert_eq!(n as usize, expected.len());
        let mut dst = vec![0; n as usize];
        let result = k::cl_styles_atom_pack(
            name, value, role, kind.into(), &state, value, &mut dst,
        ).unwrap();
        assert_eq!(result, (1 << 32) | u64::from(n));
        assert_eq!(dst, expected);

        let mut index = [0; 3];
        let mut data = vec![0; dst.len()];
        assert_eq!(k::cl_styles_atom_insert(&dst, &mut index, &mut data).unwrap(), 3);
        let length = alias.len() as u32;
        let mut plan = [0, length, 0, 0, 0, length, 0, 0];
        let sizes = k::cl_styles_atom_sizes(alias, &plan, &index, &data).unwrap();
        let rows = row.repeat(2);
        let paints = paints.repeat(2);
        assert_eq!(sizes, ((rows.len() as u64) << 32) | paints.len() as u64);
        let mut left = vec![0; rows.len()];
        let mut right = vec![0; paints.len()];
        let used = k::cl_styles_atom_gather(
            alias, &plan, &index, &data, &mut left, &mut right,
        ).unwrap();
        assert_eq!(used, sizes);
        assert_eq!(left, rows);
        assert_eq!(right, paints);
        plan[6] = 1;
        assert_eq!(k::cl_styles_atom_sizes(alias, &plan, &index, &data).unwrap(), u64::MAX);

        state[1] += 1;
        assert_eq!(
            k::cl_styles_atom_capacity(
                name.len() as u32, value.len() as u32, role.len() as u32, value.len() as u32, &state,
            ).unwrap(),
            u32::MAX
        );
    }
}

mod declarations {
    use contract_syntax::{Attr, Expr};
    include!("atom_form_cases.rs");

    fn emit(_: &str, _: &str, _: &[u8], _: u64, _: &[u8]) {
        unreachable!("only the standalone capture executable emits vectors")
    }

    pub fn compare(rng: &mut Rng, text: &str) {
        let options = [
            ("link", Some("Https:")),
            ("link", Some("relative")),
            ("link", Some(text)),
            ("prefix", Some("🔥")),
            ("prefix", Some(text)),
            ("role", Some("link")),
            ("role", Some("button")),
            ("role", None),
            ("color", Some(text)),
            ("hover", None),
        ];
        let name = rng.pick(&["", "x", "étoile", text]);
        let attrs: Vec<_> = (0..rng.next() % 9).map(|_| rng.pick(&options)).collect();
        let (fields, status, expected) = declaration(name, &attrs);
        let mut state = [0; 6];
        let mut dst = vec![0; fields.len() + name.len() + 256];
        let calls = expected[0] as usize;
        for i in 0..=calls {
            let result = k::cl_styles_atom_declare(name.as_bytes(), &fields, &mut state, &mut dst).unwrap();
            let at = expected[1 + i] as usize;
            if i < calls {
                assert_eq!(result, (4 << 32) | at as u64);
                assert_eq!(state[1] as usize, at + 1);
                continue;
            }
            assert_eq!(result >> 32, status, "{name:?} {attrs:?}");
            assert_eq!(state[1] as usize, at);
            let want = &expected[i + 2..];
            let written = state[3] as usize;
            if status == 8 {
                assert_eq!(&dst[written..written + result as u32 as usize], want);
            } else {
                assert_eq!(state[0] as usize, fields.len());
                assert_eq!(state[2], u32::from(want[0]));
                assert_eq!(state[3], u32::from_le_bytes(want[1..5].try_into().unwrap()));
                assert_eq!(&dst[..written], &want[5..5 + written]);
                let role = state[4] as usize;
                assert_eq!(&fields[role..role + state[5] as usize], &want[5 + written..]);
            }
        }
    }
}

fn compare_paint(rng: &mut Rng, text: &str) {
    let (key, id) = rng.pick(&[
        ("color", StyleId::TextColor),
        ("background-color", StyleId::BackgroundColor),
        ("text-decoration", StyleId::TextDecorationLine),
        ("text-decoration-line", StyleId::TextDecorationLine),
        ("text-shadow", StyleId::TextShadow),
    ]);
    let mut dst = vec![0; text.len() + 16];
    let mut message = [0; 320];
    let mut state = [3u32, 0];
    let mut expected = vec![3, 5, 7];
    dst[..3].copy_from_slice(&expected);
    let kind = rng.pick(&[1u32, 2]);
    let bits = rng.next() as u64;
    let mut step = k::cl_styles_paint_append(
        b"s", key.as_bytes(), text.as_bytes(), kind, bits,
        &mut state, &mut dst, &mut message,
    ).unwrap();
    if key == "text-decoration" {
        assert_eq!(step, 3 << 32);
        assert_eq!(state, [3, 3]);
        step = k::cl_styles_paint_append(
            b"s", key.as_bytes(), text.as_bytes(), kind, bits,
            &mut state, &mut dst, &mut message,
        ).unwrap();
    }
    assert_eq!(step, (u64::from(kind) << 32) | id as u64);
    expected.extend([id as u8, kind as u8]);
    if kind == 1 {
        expected.extend((text.len() as u32).to_le_bytes());
        expected.extend(text.as_bytes());
    } else {
        expected.extend(bits.to_le_bytes());
    }
    assert_eq!(state, [expected.len() as u32, 0]);
    assert_eq!(&dst[..expected.len()], expected);
}

fn compare_paint_batch(rng: &mut Rng) {
    let count = rng.next() % 6;
    let counts: Vec<u32> = (0..count).map(|_| (rng.next() % 6) as u32).collect();
    let mut state = [0; 6];
    let mut reply = 0;
    for (decl, &size) in counts.iter().enumerate() {
        let mut bytes = 0;
        for ordinal in 0..=size {
            let code = k::cl_styles_paint_batch(&counts, reply, &mut state).unwrap();
            assert_eq!(state[2], decl as u32);
            assert_eq!(state[3], ordinal);
            assert_eq!(state[0], bytes);
            assert_eq!(state[4], bytes);
            if ordinal < size {
                assert_eq!(code, (1 << 32) | u64::from(ordinal));
                state[0] += 6 + (rng.next() as u32 % 17);
                reply = 1;
            } else {
                assert_eq!(code, (2 << 32) | u64::from(bytes));
                reply = 2;
            }
            if rng.next() % 10 == 0 {
                let refused = k::cl_styles_paint_batch(&counts, 3, &mut state).unwrap();
                assert_eq!(refused, (4 << 32) | decl as u64);
                assert_eq!(state[0], bytes);
                assert_eq!(k::cl_styles_paint_batch(&counts, reply, &mut state).unwrap(), u64::MAX);
                return;
            }
            bytes = state[0];
        }
    }
    let code = k::cl_styles_paint_batch(&counts, reply, &mut state).unwrap();
    assert_eq!(code, (3 << 32) | count as u64);
    assert_eq!(state[0], 0);
}

fn compare_atom_workspace(value: &str) {
    let mut keys = Vec::new();
    let mut visible = Vec::new();
    for key in ["雪", "a", "a_", "a\x60", "z", "", "t", value] {
        keys.extend((key.len() as u32).to_le_bytes());
        keys.extend(key.as_bytes());
        keys.extend([1, 0, 0, 0, 0]);
        visible.push(format!("\x60{key}\x60"));
    }
    let size = keys.len() as u32;
    let capacity = k::cl_styles_atom_workspace(value.as_bytes(), size, 0).unwrap();
    assert_eq!(capacity >> 32, 4 * value.split_whitespace().count() as u64);
    assert_eq!(capacity as usize & 0xffff_ffff, value.len() + keys.len() + 256);
    let unknown = "missing";
    let bound = k::cl_styles_atom_workspace(unknown.as_bytes(), size, 0).unwrap();
    let mut plan = vec![0; (bound >> 32) as usize];
    let mut message = vec![0; bound as u32 as usize];
    let result = k::cl_styles_atom_scoped(
        unknown.as_bytes(), &keys, &[], 0, true, true, &mut plan, &mut message,
    ).unwrap();
    visible.sort();
    let expected = format!("lower-atom-unknown\0no \x60atom missing\x60 is visible here; visible: {}", visible.join(", "));
    assert_eq!(result, (2 << 32) | expected.len() as u64);
    assert_eq!(&message[..expected.len()], expected.as_bytes());
}

fn main() {
    let mut batch_rng = Rng(0x1121_2036);
    let mut row_rng = Rng(0x1121_2035);
    let mut decl_rng = Rng(0x1121_2034);
    let mut paint_rng = Rng(0x1121_2033);
    let mut pack_rng = Rng(0x1121_2032);
    let mut json_rng = Rng(0x1121_2031);
    let mut place_rng = Rng(0x1121_2030);
    let mut choice_rng = Rng(0x1121_2029);
    let mut state_rng = Rng(0x1121_2028);
    let mut component_rng = Rng(0x1121_2027);
    let mut index_rng = Rng(0x1121_2026);
    let mut position_rng = Rng(0x1074_0001);
    let mut rng = Rng(0x1121_1045_1081);
    let mut count = 0;
    let mut invalid = 0;
    let mut bytes = vec![0; 1024];
    let mut ranges = vec![0; 1024];
    let mut stream = String::new();
    let mut font = [FontUse {
        font: DeclaredFont {
            stack: StacksId(0),
            faces: vec![(400, false)],
        },
        italic: None,
    }];
    let mut declared: BTreeMap<String, DeclaredFont> = BTreeMap::new();
    for family in ["serif", "Alpha", "ALPHA", "天", "A,B", ""] {
        declared.insert(
            family.into(),
            DeclaredFont {
                stack: StacksId(1),
                faces: vec![(599, true), (600, false)],
            },
        );
    }
    for i in 0..1_000_000 {
        let digit = (rng.next() % 100000).to_string();
        let start = rng.pick(&["+", "-", "", " ", "−", "\u{85}", ""]);
        let mantissa = rng.pick(&[
            &*digit,
            ".5",
            "00",
            "1.",
            "-0",
            "0",
            "NaN",
            "inf",
            "1.7976931348623157",
        ]);
        let power = rng.pick(&["e+308", "e-324", "e", "", "", "E23", ".0"]);
        let unit = rng.pick(&["px", "em", "rem", "PX", "", "px ", "em\n"]);
        let length = format!("{start}{mantissa}{power}{unit}");
        let measure = if i % 19 == 0 {
            rng.pick(&["0", "thin", "medium", "thick", "", "0\0"])
        } else {
            &length
        };
        let raw = measure.as_bytes();
        let want = |v: Option<f64>| v.map(f64::to_bits).unwrap_or(u64::MAX);
        assert_eq!(
            k::cl_styles_px(raw).unwrap(),
            want(px(measure)),
            "{i} {measure:?}"
        );
        assert_eq!(
            k::cl_styles_line_width(raw).unwrap(),
            want(line_width(measure)),
            "{i} {measure:?}"
        );
        let n = k::cl_styles_px_or_em(raw, &mut bytes).unwrap() as usize;
        assert_eq!(
            bytes.get(..n),
            Some(px_or_em(measure).unwrap_or_default().as_bytes()),
            "{i} {measure:?}"
        );

        stream.clear();
        let parts = [
            " ", "(", ")", "a", "\t", "\n", "\u{85}", "\u{b}", "\u{c}", "\u{2003}", "\0", "rgb(",
            "🦊", ",", measure,
        ];
        for _ in 0..rng.next() % 20 {
            stream.push_str(rng.pick(&parts));
        }
        if i % 65536 == 0 {
            stream.push_str(&"(".repeat(65535));
        }
        absolute::compare(&mut position_rng, &stream);
        ranges.resize(stream.len() + 2, 0);
        for atom in [false, true] {
            let expected = if atom {
                words(&stream)
            } else {
                shorthand::split(&stream)
            };
            let n = k::cl_styles_words(stream.as_bytes(), atom, &mut ranges).unwrap() as usize;
            assert_eq!(n, expected.len(), "{i} {atom} {stream:?}");
            for (p, s) in ranges.chunks_exact(2).zip(expected) {
                let start = s.as_ptr() as usize - stream.as_ptr() as usize;
                assert_eq!(
                    p,
                    [start as u32, (start + s.len()) as u32],
                    "{i} {atom} {stream:?}"
                );
            }
        }

        let style = rng.pick(&["", "italic ", "italic\titalic ", "normal ", ""]);
        let weight = rng.pick(&["", "400 ", "599 ", "+600 ", "65535 ", "65536 ", ""]);
        let size = rng.pick(&["12px", "-ExACT-title", "4em/", "1REM/14", "bad", measure]);
        let family = rng.pick(&[
            "",
            "ALpha",
            "serif",
            "'serif'",
            "'A,B'",
            "天",
            " 'A,B',alpha",
            "A,,B",
            &stream,
        ]);
        let value = format!("{style}{weight}{size} {family}");
        let rows = longhands(&value)
            .unwrap_or_default()
            .into_iter()
            .map(|r| r as u8)
            .collect::<Vec<_>>();
        let n = k::cl_styles_type_longhands(value.as_bytes(), &mut bytes).unwrap() as usize;
        assert_eq!(bytes.get(..n), Some(&rows[..]), "{i} {value:?}");
        font[0].italic = rng.pick(&[None, Some(true), Some(false)]);
        font[0].font.faces[0] = (rng.pick(&[400, 599, 600, 700]), rng.next() & 1 == 1);
        let uses = &font[..rng.next() % 2];
        let data = face_data(uses, &declared);
        let expected = bundled_faces("body", &value, uses, &declared, Span::default())
            .err()
            .map(|e| format!("{}\0{}", e.id, e.message))
            .unwrap_or_default();
        bytes.resize(512 + value.len() + data.len(), 0);
        let n = k::cl_styles_bundled_faces(b"body", value.as_bytes(), &data, &mut bytes).unwrap()
            as usize;
        assert_eq!(
            bytes.get(..n),
            Some(expected.as_bytes()),
            "{i} {value:?} {data:?}"
        );
        compare_indices(&mut index_rng, &value);
        compare_components(&mut component_rng);
        compare_state_slots(&mut state_rng);
        state_reference::compare(&mut choice_rng);
        placement::compare(&mut place_rng);
        json_output::compare(&mut json_rng, &value);
        packed_atoms::compare(&mut pack_rng, &value);
        packed_atoms::paint(&mut paint_rng, &value);
        declarations::compare(&mut decl_rng, &value);
        compare_atom_workspace(&value);
        compare_paint_batch(&mut batch_rng);
        compare_paint(&mut row_rng, &value);
        let mut bad = value.into_bytes();
        bad.push(i as u8);
        if std::str::from_utf8(&bad).is_err() {
            assert_eq!(
                k::cl_styles_words(&bad, true, &mut ranges).unwrap(),
                u32::MAX,
                "{i} {bad:?}"
            );
            assert_eq!(
                k::cl_styles_type_longhands(&bad, &mut bytes).unwrap(),
                u32::MAX,
                "{i} {bad:?}"
            );
            assert_eq!(
                k::cl_styles_bundled_faces(b"body", &bad, &data, &mut bytes).unwrap(),
                u32::MAX,
                "{i} {bad:?}"
            );
            let mut events = vec![1];
            events.extend(u32::try_from(bad.len()).unwrap().to_le_bytes());
            events.extend(&bad);
            assert_eq!(
                k::cl_styles_absolute(&events, &[], &mut []).unwrap(),
                u32::MAX,
                "{i} {bad:?}"
            );
            let mut decls = vec![0; 4];
            decls.extend(u32::try_from(bad.len()).unwrap().to_le_bytes());
            decls.extend(&bad);
            assert_eq!(
                k::cl_styles_class_index(&[0; 3], &[], &decls, &mut [0; 4]).unwrap(),
                u32::MAX
            );
            assert_eq!(
                k::cl_styles_class_publish(&bad, 0, 0, &mut bytes).unwrap(),
                u64::MAX
            );
            assert_eq!(
                k::cl_styles_class_store(&bad, 1, &mut [0; 6], &mut bytes).unwrap(),
                u32::MAX
            );
            assert_eq!(
                k::cl_styles_class_read(&bad, false, &[0; 3], &[]).unwrap(),
                u32::MAX
            );
            assert_eq!(
                k::cl_styles_fold_link(&[6, 0, 0, 0, 0], &bad, 0, 1, &mut [0; 5]).unwrap(),
                3 << 32
            );
            assert_eq!(
                k::cl_styles_computed_link(&[7, 0, 0, 0, 0], &bad, 0, 1, &mut [0; 5]).unwrap(),
                3 << 32
            );
            assert_eq!(
                k::cl_styles_component(&bad, &[1], &[0], 0, &mut [0; 2], &mut [0; 3]).unwrap(),
                u32::MAX
            );
            let mut unpublished = [99; 8];
            assert_eq!(
                k::cl_styles_state_choose(
                    &[3, 0, bad.len() as u32, 0, 0, 0, 1, 0, 0],
                    &bad,
                    &[],
                    false,
                    false,
                    &mut [],
                    &mut unpublished,
                    &mut bytes
                )
                .unwrap(),
                u64::MAX,
                "{i} state match {bad:?}"
            );
            assert_eq!(unpublished, [99; 8]);
            let mut keys = (bad.len() as u32).to_le_bytes().to_vec();
            keys.extend(&bad);
            assert_eq!(
                k::cl_styles_state_place(&keys, 0, 0, false, &mut [0; 8]).unwrap(),
                u32::MAX,
                "{i} placement {bad:?}"
            );
            assert_eq!(k::cl_styles_atom_workspace(&keys, 0, 0).unwrap(), u64::MAX);
            json_output::invalid(&keys, &mut bytes);
            invalid += 1;
        }
        count += 1;
    }
    println!(
        "{count} generated cases per entry, {invalid} invalid byte cases, seed 0x112110451081"
    );
}
