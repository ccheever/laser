// Generate typed plans. Keep all ranges addressable even for expressions
// whose contents cannot denote a literal. The public reader sees the same
// bytes as K. No result from either reader is used to construct a case.
use exact_apple_tool::selection::{self, accessibility, literal_string, native};
#[path = "../src/selection/fields.rs"]
mod fields;
#[path = "at_views.in"]
mod views;
mod k {
    include!(concat!(env!("AT_WORK"), "/selection/abi/selection.rs"));
}

use exact_plan::{Plan, BindingKind, Code, DerivesRow, EventKind, Opcode, StrId, TypesId};
use exact_schema::{NodeType, PropId};
use exact_apple_tool::Result;
include!("at_link_types.in");
use exact_engine_origin::ClockEntries;
include!("at_catalogue.in");
include!("at_registry_types.in");
include!("at_kind_type.in");
include!("at_property.in");
include!("at_link_words.in");
include!("at_generated_links.in");
include!("at_generated_svg.in");
include!("at_generated_roster.in");
include!("at_generated_access.in");

struct Random(u64);

impl Random {
    fn index(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 32) as usize % n
    }

    fn range(&mut self, n: usize) -> (u32, u32) {
        let start = self.index(n + 1);
        (start as u32, self.index(n + 1 - start) as u32)
    }
}

fn main() {
    let (rosters,roster_errors)=generated_rosters();
    let (composed, composed_errors) = composed_rosters();
    let (mut p, ..) = include!("at_inputs.in");
    let (wire_cases, wire_successes) = wire_inputs();
    let (scales, unit) = scales(p.clone());
    let mut plans = 0usize;
    let mut pages = 0usize;
    let svg_limits=generated_svg(p.clone());
    let (role_cases, role_hits) = generated_access(p.clone());
    let (registries, registry_errors) = generated_registry();
    let (consultations, row_sets, link_plans) = generated_links(p.clone());
    let mut random = Random(0x6170_706c_655f_3031);
    let node = p.nodes.iter().find(|n| n.node_type == NodeType::TextInput as u8).unwrap();
    let binding = p.bindings.get(0).unwrap();
    let handler = p.handlers[0].clone();
    let first_string = p.strings.len();
    let words = ["", "password", "Password", "srgb", "SRGB", "display-p3", "password\0", "passworD", "TEXTAREA",
                 "textarea", "content", "Content", "x\n", "æ", "😃", "teXtArea",
                 "button", "progress", "file", "select", "range", "date", "time", "datetime-local",
                 "radio", "switch", "checkbox", "progress\0"];
    for word in words {
        p.strings.push(word);
    }
    let names = exact_scene_images::Kind::SPELLINGS.split_whitespace().collect::<Vec<_>>();
    let binding_ids = [0, 250, 250, 249, 251, 15, 21, 274, 5, 6, 7, 8, 9, 10, 15, 16, 17, 33, 42, 43, 44, 45, 46, 47, 80, 256, 65535, 11, 14, 21, 40, 112, 220, 259, 318, 320, 322, 324, 329, 330];
    let types = [NodeType::TextInput, NodeType::Text, NodeType::TextInput,
                 NodeType::List, NodeType::ScrollView, NodeType::Canvas, NodeType::View, NodeType::Image,
                 NodeType::Control, NodeType::Pressable];
    let events = [EventKind::Change, EventKind::Input, EventKind::Scroll,
                  EventKind::Scrollend, EventKind::Submit, EventKind::Key];
    let path = exact_apple_tool::root().join("apps/apple-navigation/app.contract");
    let mut router = contract::compile_path(&path).unwrap().router;
    let ids = [PropId::TestId, PropId::TransferFiles, PropId::Autofocus, PropId::Href];
    let numbers = ids.map(|id| id as u32);
    let roots = ["SceneImageView", "ImageLoader", "ImageDecodeScheduler", "ImageDiskCache",
                 "ImagePixels", "exact_images_clock_shown_create", "exact_images_snapshot_source"];
    let mut tokens = String::new();
    let mut symbols = Random(0x726f_6f74_735f_3031);
    let hello = exact_apple_tool::root().join("apps/hello");
    let missing = hello.join("data");
    let mut canvas_errors = 0;
    let mut drawer_matches = 0;
    let mut literals = 0;
    for turn in 0..1_000_000 {
        plans += 1;
        let seed = random.0;
        if seed & 8 != 0 { std::mem::swap(&mut p.router, &mut router); }
        let n = random.index(7);
        let m = random.index(8);
        let h = random.index(7);
        p.nodes.to_mut().resize(n, node);
        for (i, row) in p.nodes.to_mut().iter_mut().enumerate() {
            row.node_type = types[random.index(types.len())] as u8;
            if seed & 32 != 0 { row.node_type = ((seed >> (8 * i)) & 255) as u8; }
            row.arm = None;
            row.parent = if i == 0 || seed & (1 << i) == 0 { None }
                else { Some(exact_plan::NodesId((seed as usize % i) as u32)) };
            (row.bindings.start, row.bindings.len) = random.range(m);
            (row.handlers.start, row.handlers.len) = random.range(h);
        }
        p.handlers.resize(h, handler.clone());
        for row in &mut p.handlers {
            row.event = if random.index(2) == 0 {
                events[random.index(events.len())]
            } else {
                EventKind::ALL[random.index(EventKind::ALL.len())]
            };
        }
        p.derives.clear();
        let code = p.code.to_mut();
        code.clear();
        // Combine complete and truncated strings, every possible head and
        // tail byte, no value, arbitrary interior bytes and alias chains.
        let id = (first_string + random.index(words.len())) as u32;
        let mut raw = [Opcode::Str as u8, 0, 0, 0, 0, Opcode::Return as u8, 0, 0];
        raw[1..5].copy_from_slice(&id.to_le_bytes());
        let mut length = 6;
        match random.index(7) {
            0 => raw[0] = random.index(256) as u8,
            1 => raw[5] = random.index(256) as u8,
            2 => length = random.index(9),
            3 => {
                raw[0] = 0;
                for b in &mut raw[1..5] {
                    *b = random.index(256) as u8;
                }
            }
            _ => {}
        }
        code.extend(&raw[..length]);
        let direct = Code { offset: 0, len: length as u32 };
        let mut expr = direct;
        let depth = if turn % 251 == 0 { 63 + random.index(4) } else { random.index(4) };
        for i in 0..depth {
            p.derives.push(DerivesRow { name: StrId(0), ty: TypesId(0), body: expr,
                                         owner: None, unsettled: random.index(16) != 0 });
            expr = Code { offset: code.len() as u32, len: 6 };
            code.push(Opcode::LoadDerive as u8);
            code.extend((i as u32).to_le_bytes());
            code.push(Opcode::Return as u8);
        }
        p.bindings.to_mut().resize(m, binding);
        for row in p.bindings.to_mut() {
            row.kind = if random.index(2) == 0 { BindingKind::Prop } else { BindingKind::Style };
            row.id = binding_ids[random.index(binding_ids.len())];
            row.expr = if random.index(2) == 0 { expr } else { direct };
        }
        // Include one loan for the private control classifier on every
        // iteration, even for empty node tables in the other queries.
        let mut control = node;
        control.node_type = NodeType::Control as u8;
        control.bindings.start = 0;
        control.bindings.len = m as u32;
        let mut control_row = [0; 33];
        control_row[17..21].copy_from_slice(&(m as u32).to_le_bytes());
        let v = views::project(&p);
        let (nodes, bindings, events) = (&v.nodes, &v.bindings, &v.events);
        let (d, code, s, t) = (&v.derives, &p.code, &v.spans, &v.text);
        let event = EventKind::ALL[random.index(EventKind::ALL.len())];
        let kind = types[random.index(types.len())];
        macro_rules! compare {
            ($rust:expr, $k:expr) => {
                assert_eq!($rust, $k.unwrap(),
                    "{} turn={turn} seed={seed:#x} nodes={nodes:?} bindings={bindings:?} events={events:?} code={:?} derives={d:?} event={event:?} kind={kind:?}",
                    stringify!($rust), code.as_ref());
            };
        }
        tokens.clear();
        for _ in 0..symbols.index(10) {
            let root = roots[symbols.index(roots.len())];
            match symbols.index(6) {
                0 => tokens.push_str(&root[1..]),
                1 => tokens.push_str(&root[..root.len()-1]),
                2 => tokens.push_str(&root.to_lowercase()),
                _ => tokens.push_str(root),
            }
            tokens.push_str(["", "\n", "\0", "é", "_x", "\u{7f}"][symbols.index(6)]);
        }
        let mut ids_out = [0; 7];
        let used = k::at_selection_image_roots(tokens.as_bytes(), &mut ids_out).unwrap();
        let actual = ids_out[..used as usize].iter().map(|&i| roots[i as usize]).collect::<Vec<_>>();
        assert_eq!(selection::image_roots(&tokens), actual, "turn={turn} symbols={tokens:?}");
        // Exercise the same continuation as the production adapter with
        // much smaller pages. Include splits in UTF-8 and inside symbols.
        let mut state = [0; 8];
        let mut rest = tokens.as_bytes();
        let width = 31 + turn % 64;
        let count = loop {
            let n = rest.len().min(width);
            let found = k::at_selection_image_page(&rest[..n], &mut state).unwrap();
            pages += 1;
            if n == rest.len() { break found; }
            rest = &rest[n - 30..];
        };
        assert_eq!(count, used, "turn={turn} symbols={tokens:?}");
        assert_eq!(&state[..count as usize], &ids_out[..used as usize], "turn={turn} symbols={tokens:?}");
        let expected = literal_string(&p, expr);
        literals += usize::from(expected.is_some());
        compare!(expected, k::at_selection_literal_string(d, code, p.code(expr)).map(|i|
            (i != u32::MAX).then(|| p.str(StrId(i)))));
        compare!(selection::required_inputs(&p), k::at_selection_required_inputs(nodes, p.timers.len() as u32));
        compare!(selection::reports(&p), k::at_selection_reports(nodes, events));
        let count = seed as usize % (ids.len() + 1);
        compare!(native_property(&p, &ids[..count]), k::at_selection_native_property(bindings, &numbers[..count]));
        compare!(selection::heading(&p), k::at_selection_heading(bindings));
        compare!(selection::test_identifiers(&p), k::at_selection_test_identifiers(bindings));
        compare!(selection::autofocus(&p), k::at_selection_autofocus(bindings));
        compare!(selection::drag_links(&p), k::at_selection_drag_links(bindings));
        compare!(selection::drag_assets(&p), k::at_selection_drag_assets(bindings));
        compare!(selection::spring_links(&p), k::at_selection_spring_links(bindings));
        compare!(selection::hrefs(&p), k::at_selection_hrefs(bindings));
        compare!(selection::viewport(&p), k::at_selection_viewport(bindings));
        compare!(selection::navigation_chrome(&p), k::at_selection_navigation_chrome(bindings, events, p.router.is_some()));
        compare!(selection::local_drops(&p), k::at_selection_local_drops(bindings, events));
        compare!(selection::keyboard_geometry(&p), k::at_selection_keyboard_geometry(events));
        let requested = names[(seed as usize >> 5) % names.len()];
        let spelling = if seed & 256 == 0 { requested.to_owned() } else { requested.to_lowercase() };
        compare!(selection::native(&p, &spelling), k::at_selection_native(nodes, bindings, d, code, s, t, spelling.as_bytes()));
        compare!(control_kind(&p, &control).unwrap() as u32,
            k::at_selection_control_kind(&control_row, 0, bindings, d, code, s, t));
        let canvas = seed & 32 != 0;
        let all = seed & 1024 != 0;
        let (rows, pool) = views::display(&p);
        compare!(select_control(&p, canvas, all), k::at_selection_select_control(&rows, &pool, canvas, all));
        compare!(slider(&p, canvas, all), k::at_selection_slider(nodes, bindings, d, code, s, t, canvas, all));
        compare!(switch_control(&p, canvas, all), k::at_selection_switch_control(nodes, bindings, d, code, s, t, canvas, all));
        compare!(date_picker(&p, canvas, all), k::at_selection_date_picker(nodes, bindings, d, code, s, t, canvas, all));
        let compile_only = seed & 16 != 0;
        let app = if seed & 4096 == 0 { &hello } else { &missing };
        let wanted = app_drawers_requested(&p, app, compile_only);
        let mut request = [0; 16];
        let start = k::at_selection_app_drawers_requested(nodes, compile_only, 0, &mut request).unwrap();
        let answer = if compile_only {
            assert_eq!(start, 0, "turn {turn}: compile-only requested an effect");
            start
        } else {
            assert_eq!(start, 15, "turn {turn}: missing stat request");
            assert_eq!(&request[..15], b"data/Cargo.toml");
            let path = std::str::from_utf8(&request[..15]).unwrap();
            let completion = if app.join(path).is_file() { 1 } else { 2 };
            k::at_selection_app_drawers_requested(nodes, false, completion, &mut request).unwrap()
        };
        assert_eq!(i64::from(wanted), answer, "turn={turn} seed={seed:#x} nodes={nodes:?}");
        drawer_matches += usize::from(wanted);
        let site = seed as usize;
        let surface = words[(seed as usize >> 4) % words.len()];
        let error = check_canvas_colour(&p, control, site, surface).err().map(|e| e.to_string()).unwrap_or_default();
        let mut dst = [0; 256];
        let end = k::at_selection_check_canvas_colour(&control_row, bindings, d, code, s, t,
                                                       seed, surface.as_bytes(), &mut dst).unwrap();
        assert_eq!(error.len() as i64, end, "turn={turn} site={site} surface={surface:?} bindings={bindings:?}");
        assert_eq!(error.as_bytes(), &dst[..end as usize], "turn={turn} site={site} surface={surface:?} bindings={bindings:?}");
        canvas_errors += usize::from(!error.is_empty());
        let sites = views::sites(&p);
        let mut scratch = vec![0; sites.len()];
        compare!(u32::from(image_control_hit(&p)), k::at_selection_image_control_hit(&sites, &mut scratch));
        compare!(fields::field_handles(&p, event), k::at_selection_field_handles(nodes, events, event as u8));
        compare!(fields::field_completion(&p), k::at_selection_field_completion(nodes, events));
        compare!(fields::field_submit(&p), k::at_selection_field_submit(nodes, events));
        compare!(fields::field_insets(&p), k::at_selection_field_insets(nodes, bindings));
        compare!(fields::content_insets(&p, kind), k::at_selection_content_insets(nodes, bindings, kind as u8));
        compare!(fields::textarea(&p), k::at_selection_textarea(nodes, bindings, d, code, s, t));
        compare!(fields::secure_field_text(&p), k::at_selection_secure_field_text(nodes, bindings, d, code, s, t));
        compare!(fields::growing_textarea(&p), k::at_selection_growing_textarea(bindings, d, code, s, t));
        compare!(fields::field_policy(&p), k::at_selection_field_policy(nodes, bindings, events, d, code, s, t));
    }
    println!("{}", serde_json::json!({"composed_rosters":composed,"composed_errors":composed_errors,"svg_limits":svg_limits,"rosters":rosters,"roster_errors":roster_errors,"plans":plans,"wire_cases":wire_cases,"wire_successes":wire_successes,"scale_inputs":scales,"unit_scales":unit,"symbol_pages":pages, "link_plans":link_plans, "role_cases":role_cases,"role_hits":role_hits,"row_sets":row_sets, "registries":registries, "registry_errors":registry_errors, "account_queries":consultations, "canvas_errors":canvas_errors, "drawers":drawer_matches, "literals": literals, "absent": plans-literals}));
}

// The public result is a predicate. Keep all 64 operand bits, including
// NaN payloads, when passing the identical scale program to both readers.
include!("at_wire_generator.in");

fn scales(mut p: Plan) -> (usize, usize) {
    let mut node = p.nodes.get(0).unwrap();
    node.parent = None;
    node.arm = None;
    node.node_type = exact_schema::NodeType::View as u8;
    node.bindings.start = 0;
    node.bindings.len = 1;
    node.handlers.len = 0;
    *p.nodes.to_mut() = vec![node];
    let mut binding = p.bindings.get(0).unwrap();
    binding.kind = BindingKind::Style;
    binding.id = exact_schema::StyleId::Scale as u16;
    binding.expr = Code {offset: 0, len: 10};
    *p.bindings.to_mut() = vec![binding];
    p.handlers.clear();
    *p.code.to_mut() = vec![0;10];
    p.code.to_mut()[9] = 40;
    let v = views::project(&p);
    let fields: Vec<_> = p.types.iter().map(|t| t.fields.len).collect();
    let special = [0, (-0.0f64).to_bits(), f64::INFINITY.to_bits(), f64::NEG_INFINITY.to_bits(),
                   f64::NAN.to_bits(), 1, 0x8000000000000001, 0x7ff0000000000001, 1f64.to_bits()];
    let mut random = Random(0x776f72645f736361);
    let (mut count, mut unit) = (0, 0);
    for i in 0..1_000_000 {
        random.index(2);
        let bits = if i < special.len() { special[i] }
            else if i % 2 == 0 { 1f64.to_bits() - (1<<29) + (random.0 & ((1<<30)-1)) }
            else { random.0 };
        p.code.to_mut()[1..9].copy_from_slice(&bits.to_le_bytes());
        let want = uses_box_transforms(&p);
        let got = k::at_selection_uses_box_transforms(&v.nodes, &v.bindings, &v.events,
            &p.code, &v.spans, &v.text, &fields, &[], &mut [0;40], &mut [0;10]).unwrap();
        assert_eq!(got,u32::from(want),"scale input={bits:#018x} turn={i}");
        count += 1;
        unit += usize::from(!want);
    }
    (count, unit)
}
