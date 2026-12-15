// instrument.py appends the original clock, visibility and instruction
// readers from the pin, plus the observer's vocabulary mapping.
use crate::vocab::{NodeType, PropId};
use crate::{sites_abi::k, support::VISIBILITY_KEY};
use exact_core::layout_seam::LayoutKind;
use exact_plan::{
    builder::PlanBuilder, BindingKind, BindingsRow, Opcode, Operand, Plan, StrId, Value,
};
use std::str::from_utf8;

#[derive(Default)]
struct Count {
    total: usize,
    negative: usize,
}
impl Count {
    fn record(&mut self, negative: bool) {
        self.total += 1;
        self.negative += usize::from(negative);
    }
}

fn selected_bytes(mut bytes: &[u8], sizes: &[u32]) -> Option<bool> {
    let mut keys = crate::Counts::default();
    for &size in sizes {
        let (key, tail) = bytes.split_at_checked(size as usize)?;
        keys.insert(from_utf8(key).ok()?.into(), 1);
        bytes = tail;
    }
    bytes.is_empty().then(|| selected(&keys))
}

fn diagnostic(kind: u32, name: &[u8]) -> Option<String> {
    let word = from_utf8(name).ok()?;
    match kind {
        1 => Some(format!("value.prop.{word}")),
        8 => Some(format!("value.prop.semanticTag.{word}")),
        16 if word.is_empty() => Some("value.prop.semanticTag".into()),
        _ => None,
    }
}

fn instruction(code: &mut Vec<u8>, tag: u8, bits: u64) {
    code.push(tag);
    if let Some(op) = Opcode::from_wire(tag) {
        for arg in op.operands() {
            let width = match arg {
                Operand::U8 | Operand::Enum(_) => 1,
                Operand::U16 => 2,
                Operand::U32 | Operand::Str | Operand::Idx(_) => 4,
                Operand::F64 => 8,
            };
            code.extend(&bits.to_le_bytes()[..width]);
        }
    }
}

#[test]
fn readers() {
    // Check the rejection ceilings in cp_sites_valid against the wire API.
    assert_eq!(BindingKind::ALL.len(), 2);
    assert_eq!(exact_plan::RegionKind::ALL.len(), 3);
    assert_eq!(exact_plan::EventKind::ALL.len(), 92);
    let words: Vec<_> = WORDS.split_ascii_whitespace().collect();
    let mut seed = 0x5be11u64;
    let mut rand = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        seed.rotate_left(23)
    };
    let mut clocks = Count::default();
    let mut vocabulary = Count::default();
    let mut keys = Count::default();
    let mut diagnostics = Count::default();
    let mut instructions = Count::default();
    let mut queries = Count::default();
    let mut code = Vec::new();
    let mut dst = Vec::new();
    let none = u32::MAX;
    // One Control with type="progress" and a value/start expression.
    let mut builder = PlanBuilder::new(0, 0);
    let ty = BindingsRow {
        kind: BindingKind::Prop,
        id: PropId::Type as u16,
        expr: builder.constant(&Value::str("progress")),
        written: true,
    };
    let value = BindingsRow {
        kind: BindingKind::Prop,
        id: PropId::Value as u16,
        expr: builder.constant(&Value::str("v")),
        written: true,
    };
    let id = builder.node(
        NodeType::Control as u8,
        None,
        None,
        0,
        &[ty, value],
        &[],
        None,
    );
    builder.route("test", "/test", None, true, false);
    let mut original = builder.finish().unwrap();
    let node = original.node(id);
    let offset = original.code.len();
    let mut plan = [0; 66];
    for i in 0..11 {
        plan[2 * i + 1] = 26;
    }
    plan[..4].copy_from_slice(&[1, 26, 2, 36]);
    plan[23] = 1;
    plan[24] = none;
    plan[26..31].copy_from_slice(&[none, none, 8, 0, 2]);
    plan[36..40].copy_from_slice(&[15, 1, 0, 23]);
    plan[53] = none;
    // Give the Rust predicates actual string pool entries. The K side
    // receives only the ID returned by its own classifier.
    let mut usage = original.clone();
    let mut view = node;
    view.node_type = NodeType::View as u8;
    let lookup = |expr| crate::direct(usage.code(expr), Opcode::Str).unwrap();
    let token = lookup(ty.expr);
    let role = lookup(value.expr);
    usage.bindings.to_mut()[1].id = PropId::AccessibilityRole as u16;
    usage.strings.set(role as usize, "switch");
    let mut projection = plan;
    projection[51] = 21;
    projection[54] = k::cp_sites_word(b"switch").unwrap();
    let mut controls = Count::default();
    let mut tables = Count::default();
    for i in 0..1_148_576u32 {
        let r = rand();
        let byte = i as u8;
        let mut clock = format!("{:02}:{:02}", i / 100 % 100, i % 100).into_bytes();
        let mut text = words[(r as usize) % words.len()].as_bytes().to_vec();
        // Exercise the finite valid grammar, every single-byte replacement,
        // truncations and overlong, multi-byte and control-character cases.
        if i >= 10_000 {
            let j = (r >> 32) as usize % text.len();
            match r % 7 {
                0 => {
                    clock.truncate(j % 6);
                    text.truncate(j);
                }
                1 => {
                    clock[j % 5] = byte;
                    text[j] = byte;
                }
                2 => {
                    clock.insert(j % 6, byte);
                    text.insert(j, byte);
                }
                3 => {
                    clock.remove(j % 5);
                    text.remove(j);
                }
                4 => {
                    clock.extend(b"\r\n");
                    text.extend("é\n\0🌍".as_bytes());
                }
                5 => {
                    clock.extend(r.to_le_bytes());
                    text.extend(r.to_be_bytes());
                }
                _ => {}
            }
        }
        if i >= 100_000 {
            // Reserve a distinct suffix for each generated long form.
            let suffix = format!("{i:06x}");
            text.extend(suffix.as_bytes());
            // The product of sixteen symbols at each of five positions
            // includes every legal time and near misses in every field.
            clock.resize(5, 0);
            let mut x = (i - 100_000).wrapping_mul(65537);
            for b in &mut clock {
                *b = b"0123456789:/;\0\n\xff"[(x & 15) as usize];
                x >>= 4;
            }
            if i % 100_000 == 0 {
                text.resize(65536, b'a');
                clock.resize(65536, b'0');
            }
        }
        let expected = from_utf8(&clock)
            .ok()
            .and_then(clock_minutes)
            .map_or(none, u32::from);
        assert_eq!(
            k::cp_clock_minutes(&clock),
            Ok(expected),
            "clock {i} {clock:?}"
        );
        clocks.record(expected == none);

        let expected = from_utf8(&text).map_or(none, word);
        assert_eq!(k::cp_sites_word(&text), Ok(expected), "word {i} {text:?}");
        vocabulary.record(expected == none);
        let string = String::from_utf8_lossy(&text);
        usage.strings.set(token as usize, string.as_ref());
        projection[39] = k::cp_sites_word(string.as_bytes()).unwrap();
        let mut result = [0];
        for (op, kind, row, prop, count) in [
            (16, NodeType::View, &view, PropId::SemanticTag, &mut tables),
            (17, NodeType::Control, &node, PropId::Type, &mut controls),
        ] {
            usage.bindings.to_mut()[0].id = prop as u16;
            let expected = if op == 16 {
                table_part(&usage, row)
            } else {
                form_control(&usage, row)
            };
            projection[28] = kind as u32;
            projection[36] = prop as u32;
            assert_eq!(
                k::cp_sites_query(&projection, &[], op, 0, 0, 0, &mut result),
                Ok(0),
                "classification {i} {op} {string:?}"
            );
            assert_eq!(
                result[0],
                expected.map_or(none, |kind| kind as u32),
                "classification {i} {op} {string:?}"
            );
            count.record(expected.is_none());
        }

        let mut joined = text.clone();
        let mut sizes = vec![joined.len() as u32];
        if i % 2 == 0 {
            joined.extend(b"style.visibility");
            sizes.push(16);
        }
        match i % 13 {
            0 => sizes[0] += 1,
            1 => sizes.push(0),
            2 => {
                joined.extend("é".as_bytes());
                sizes.extend([1, 1]);
            }
            3 => sizes[0] = u32::MAX,
            4 => joined.push(0),
            _ => {}
        }
        let expected = selected_bytes(&joined, &sizes).unwrap_or(false);
        assert_eq!(
            k::cp_visibility_selected(&joined, &sizes),
            Ok(expected),
            "keys {i} {joined:?} {sizes:?}"
        );
        keys.record(!expected);

        let kind = match i % 5 {
            0 | 1 => 1,
            2 | 3 => 8,
            _ => u32::from(byte),
        };
        let expected = diagnostic(kind, &text);
        let capacity = text.len() + [10, 11, 22, 23, 24][(r >> 32) as usize % 5];
        dst.clear();
        dst.resize(capacity, 0xa5);
        let expected = expected.filter(|s| s.len() <= capacity);
        let len = expected.as_ref().map_or(none, |s| s.len() as u32);
        assert_eq!(
            k::cp_sites_diagnostic(kind, &text, &mut dst),
            Ok(len),
            "diagnostic {i} {kind} {text:?} {capacity}"
        );
        if let Some(s) = expected {
            assert_eq!(
                &dst[..s.len()],
                s.as_bytes(),
                "diagnostic {i} {kind} {text:?}"
            );
        } else {
            assert!(
                dst.iter().all(|&b| b == 0xa5),
                "partial write {i} {kind} {text:?}"
            );
        }
        diagnostics.record(len == none);

        code.clear();
        if i >= 100_000 {
            instruction(&mut code, 2, i.into());
        }
        if i < 256 {
            code.push(byte);
        } else if i % 100_000 == 0 {
            code.resize(65536, 4);
        } else {
            for _ in 0..(r % 10) {
                instruction(&mut code, (rand() % 61) as u8, rand());
            }
            match i % 5 {
                0 => instruction(&mut code, byte, rand()),
                1 => {
                    code.push(byte);
                }
                2 => {
                    instruction(&mut code, 0, rand());
                    code.truncate(code.len() - 1 - (r % 8) as usize);
                }
                _ => {}
            }
        }
        let absent = may_emit_none(&code);
        assert_eq!(
            k::cp_sites_may_emit_none(&code),
            Ok(absent),
            "opcode {i} {code:?}"
        );
        instructions.record(absent);
        plan[51] = if i % 2 == 0 { 17 } else { 274 };
        plan[60] = code.len() as u32;
        let mut result = [0];
        // Change just the named body. The Rust reader intentionally accepts
        // arbitrary bytes, including truncations that plan admission rejects.
        let pool = original.code.to_mut();
        pool.truncate(offset);
        pool.extend_from_slice(&code);
        let b = &mut original.bindings.to_mut()[1];
        b.id = plan[51] as u16;
        b.expr = exact_plan::Code {
            offset: offset as u32,
            len: code.len() as u32,
        };
        let expected = progress(&original, &node).map_or(none, |kind| kind as u32);
        assert_eq!(
            k::cp_sites_query(&plan, &code, 19, 0, 0, 0, &mut result),
            Ok(0),
            "progress {i} {code:?}"
        );
        assert_eq!(result[0], expected, "progress {i} {code:?}");
        queries.record(expected == none);
    }
    let mut log = String::new();
    for (name, c) in [
        ("cp_clock_minutes", clocks),
        ("cp_sites_word", vocabulary),
        ("cp_visibility_selected", keys),
        ("cp_sites_diagnostic", diagnostics),
        ("cp_sites_may_emit_none", instructions),
        ("cp_sites_query", queries),
        ("table_part", tables),
        ("form_control", controls),
    ] {
        log.push_str(&format!("{name}\t{}\t{}\n", c.total, c.negative));
    }
    std::fs::write(std::env::var_os("CP_GENERATED").unwrap(), log).unwrap();
}
