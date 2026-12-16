// Extra test module in a disposable copy. All production definitions stay intact.
use super::*;
use exact_core::keyed::schedule::Interval;
use exact_core::{CoreFault, SlotId, scene_delta::Operand};
use exact_plan::{ArmsId, NodesId, Value as V, builder::PlanBuilder};

fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}

fn fixtures() {
    let tests = include_str!("columns_tests.rs");
    let inputs: Vec<_> = tests
        .split("let src = r#\"")
        .skip(1)
        .map(|s| s.split_once("\"#;").unwrap().0)
        .collect();
    assert_eq!(inputs.len(), 2);
    for (case, src) in inputs.iter().enumerate() {
        let plan = Plan::decode(&contract::compile(src).unwrap().encode()).unwrap();
        let session = crate::boot(&plan, 1, Default::default()).unwrap();
        let reader = session.reader();
        let mut seen = 0;
        for i in 0..reader.len() {
            let Some(node) = reader.node_at(i) else {
                continue;
            };
            let p = node.properties;
            let mut bytes = vec![];
            if let Some(set) = p.carried() {
                set.encode(&mut bytes)
            } else {
                bytes.extend([0, 0]);
            }
            let f = flags(&p, 0, [1, 2]);
            let (b, v) = state(&p);
            println!("fixture{case}\t{}\t0\t1\t2\t{f}\t{b}\t{v}", hex(&bytes));
            seen += 1;
        }
        assert!(seen >= 4);
        println!(
            "needs\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            plan.nodes.len(),
            plan.regions.len(),
            crate::needs_layout(&plan) as u8,
            crate::lists::uses_window(&plan) as u8,
            authored_columns(&plan) as u8,
            plan.nodes
                .iter()
                .any(|n| crate::sites::form_control(&plan, &n)
                    == Some(exact_core::layout_seam::LayoutKind::Range)) as u8,
            needs_columns(&plan) as u8
        );
        for tab in [false, true] {
            let mut a = Admission::default();
            let keys = [
                "prop.disabled",
                "prop.text",
                "prop.",
                "prop",
                "prop.disabledx",
                "prop.disableD",
                "prop.focusable",
                "prop.transferNames",
                "prop.navigationKey",
                "navigation.tab-panel",
                "navigation.tab-panel-role",
                "style.width",
                "prop.☂",
            ];
            for k in keys {
                a.count(k.into(), 1, false);
            }
            let link = if tab { TAB_COLUMNS } else { COLUMNS };
            (link.admit)(&plan, &mut a);
            for k in keys {
                println!(
                    "remove\t{}\t{}\t{}",
                    hex(k.as_bytes()),
                    tab as u8,
                    (!a.missing.contains_key(k)) as u8
                );
            }
        }
    }
}

// Capture calls that a real turn would consume. The probe uses the original
// publish body with only its Turn receiver type substituted.
#[derive(Default)]
struct Recorder {
    ok: bool,
    operand: u32,
    writes: [u32; 4],
}
impl Recorder {
    fn set_column(
        &mut self,
        _: &Link,
        _: SlotId,
        _: u16,
        _: Kind,
        v: Option<Operand<'_>>,
    ) -> Result<bool, CoreFault> {
        self.operand = match v {
            None => 0,
            Some(Operand::Bool(_)) => 1,
            Some(Operand::Number(_)) => 2,
            Some(Operand::Text(_)) => 3,
            Some(Operand::Other) => 4,
            _ => unreachable!(),
        };
        Ok(self.ok)
    }
    fn set_svg_view_box(&mut self, _: SlotId, size: Option<(f32, f32)>) -> Result<(), CoreFault> {
        let (a, b) = size.unwrap_or_default();
        self.writes = [1, size.is_some() as u32, a.to_bits(), b.to_bits()];
        Ok(())
    }
    fn set_textarea_rows(&mut self, _: SlotId, v: Option<u32>) -> Result<(), CoreFault> {
        self.writes = [2, v.is_some() as u32, v.unwrap_or_default(), 0];
        Ok(())
    }
    fn set_table_span(&mut self, _: SlotId, row: bool, v: Option<u32>) -> Result<(), CoreFault> {
        self.writes = [3 + row as u32, v.is_some() as u32, v.unwrap_or_default(), 0];
        Ok(())
    }
}
include!("observe.rs");

fn publication() {
    fn trial(p: u16, tag: u32, inner: u32, ok: bool, bits: u64, text: &str) {
        let value = |t| match t {
            0 => None,
            1 => Some(V::Bool(true)),
            2 => Some(V::Number(f64::from_bits(bits))),
            3 => Some(V::from(text)),
            4 => Some(V::Unit),
            5 => Some(V::Option(None)),
            6 => Some(V::some(V::Unit)),
            _ => unreachable!(),
        };
        let v = if tag == 6 {
            Some(V::some(value(inner).unwrap()))
        } else {
            value(tag)
        };
        let mut rec = Recorder {
            ok,
            ..Default::default()
        };
        assert_eq!(
            observe(
                COLUMNS.store,
                &mut rec,
                SlotId::initial(0),
                p,
                Kind::Float,
                v.as_ref()
            )
            .unwrap(),
            ok
        );
        let [cmd, present, a, b] = rec.writes;
        println!(
            "publish\t{p}\t{tag}\t{inner}\t{}\t{bits}\t{}\t{}\t{cmd}\t{present}\t{a}\t{b}",
            ok as u8,
            hex(text.as_bytes()),
            rec.operand
        );
    }
    for s in [
        "",
        "0 0 1",
        "1,2,3,4,5",
        "0 0 0 2",
        "-1,+2,-3,4",
        "0 0 2 -1",
        "0 0 2 -0",
        "0 0 4 1e-45",
        "nan 0 1 2",
        "-inf 0 1 2",
        "bad 1 2 3",
        "0 0 1e50 3",
        "1,2,3,4",
        " \t+1,,-2.0\n3.25\r.4e2\x0c",
        "0 0 1\x0b2",
        "0 0 2 3x",
    ] {
        trial(122, 3, 0, true, 0, s);
    }
    for special in ["0", "-0", "inf", "-inf", "NaN", "1e-45"] {
        for i in 0..4 {
            let mut components = ["0", "0", "1", "1"];
            components[i] = special;
            trial(122, 3, 0, true, 0, &components.join(" "));
        }
    }
    for p in [227, 295, 296] {
        for x in [
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::NAN,
            f64::from_bits(1),
            -1.0,
            -0.8,
            -0.0,
            0.0,
            0.9,
            1.0,
            1.5,
            2.0,
            999.0,
            1000.0,
            1001.0,
            1023.0,
            1024.0,
            1025.0,
            65533.0,
            65534.0,
            65535.0,
            f64::MAX,
        ] {
            trial(p, 2, 0, true, x.to_bits(), "");
        }
        trial(p, 2, 0, false, 2.0f64.to_bits(), "");
    }
    for p in [122, 227, 65535] {
        for tag in 0..=6 {
            trial(p, tag, 3, true, 0, "0 0 2 3");
        }
        for inner in 1..=6 {
            trial(p, 6, inner, true, 3.0f64.to_bits(), "0 0 1 2");
        }
    }
    trial(122, 3, 0, false, 0, "0 0 1 2");
}

fn forests() {
    let mut b = PlanBuilder::new(0, 0);
    for (parent, arm, order) in [
        (None, false, 0),
        (Some(0), false, 1),
        (Some(0), false, 2),
        (Some(0), true, 3),
        (Some(0), false, 4),
        (Some(1), false, 2),
        (Some(2), false, 0),
        (Some(3), false, 1),
    ] {
        b.node(
            0,
            parent.map(NodesId),
            arm.then_some(ArmsId(0)),
            order,
            &[],
            &[],
            None,
        );
    }
    let p = b.plan();
    for (parent, first, last) in [
        (u32::MAX, 0, 0),
        (0, 2, 3),
        (0, 2, 2),
        (0, 0, 1),
        (1, 2, 4),
        (1, 0, 1),
        (2, 0, 0),
    ] {
        let span = if parent == u32::MAX {
            None
        } else {
            Interval::new(
                [
                    (Some(NodesId(parent)), first),
                    (Some(NodesId(parent)), last),
                ]
                .into_iter(),
            )
        };
        let nodes: Vec<_> = p.nodes.iter().collect();
        let bytes: Vec<_> = nodes
            .iter()
            .flat_map(|n| {
                [
                    n.parent.map_or(255, |x| x.0 as u8),
                    n.order as u8,
                    n.arm.is_some() as u8,
                ]
            })
            .collect();
        let values: Vec<_> = nodes
            .iter()
            .map(|n| crate::regions::in_forest(p, span, *n) as u8)
            .collect();
        println!(
            "forest\t{parent}\t{first}\t{last}\t{}\t{}",
            hex(&bytes),
            hex(&values)
        );
    }
}

#[test]
fn cp_harvest() {
    println!("BEGIN_LINKS");
    fixtures();
    publication();
    forests();
    descriptors();
    for (left,right) in [("same","same"), ("same","sAme"), ("🌞","🌝"), ("", ""), ("ab","a")] {
        let equal = crate::links::held(&V::from(left), &V::from(right));
        println!("textpair\t{}\t{}\t{}", hex(left.as_bytes()), hex(right.as_bytes()), equal as u8);
    }
    for property in [0, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 127, 128, 255, 256, 65535] {
        for written in [false, true] {
            let p = exact_core::style_ir::StylePropId(property);
            let field = Field::border(65535, p, written).unwrap_or(Field::Style(p, written));
            let (tag, index, extra) = match field {
                Field::Border {ordinal, property} => (1, ordinal, property),
                Field::Style(p, w) => (5, p.0, w as u8),
                _ => unreachable!(),
            };
            println!("border\t{property}\t{}\t{tag}\t{index}\t{extra}", written as u8);
        }
    }
    selection::<0>();
    selection::<{ crate::IMAGES | crate::LISTS }>();
    shapes::<false, 0>();
    shapes::<false, { crate::UNREAD_ROWS | crate::IMAGES }>();
    shapes::<true, 0>();
    shapes::<true, { crate::CONTROLS }>();
    println!("END_LINKS");
    source_table_reference();
}

use crate::support::Field;
include!("binding.rs");

fn shapes<const LISTS: bool, const ROWS: u32>() {
    let mut build = PlanBuilder::new(0, 0);
    for literal in [false, true] {
        let mut a = exact_plan::asm::Asm::new();
        if literal {
            a.number(3.0);
        } else {
            a.load_param(0);
        }
        let expr = build.code(a);
        let p = build.plan();
        for (is_style, ids) in [
            (
                true,
                &[0, 1, 2, 20, 174, 186, 187, 203, 211, 252, 253, 65535][..],
            ),
            (false, &[0, 1, 5, 15, 37, 49, 215, 289, 65535][..]),
        ] {
            for &id in ids {
                let kind = if is_style {
                    BindingKind::Style
                } else {
                    BindingKind::Prop
                };
                let b = BindingsRow {
                    kind,
                    id,
                    expr,
                    written: false,
                };
                let columns = if LISTS { None } else { Some(&COLUMNS) };
                let r = rule_of(&b, columns);
                let tag = match r {
                    None => 9,
                    Some(Lower::Metadata) => 0,
                    Some(Lower::Literal) => 1,
                    Some(Lower::Property(_)) => 2,
                    Some(Lower::ControlType) => 3,
                    Some(Lower::PlaceholderColour) => 4,
                    Some(Lower::Paint(_)) => 5,
                    Some(Lower::Node(_)) => 6,
                    Some(Lower::Style(_)) => 7,
                    Some(Lower::Column(..)) => 8,
                };
                let mut answers = 0u32;
                if literal {
                    answers |= 256 | 1024;
                }
                if support::unread_style::<ROWS>(id) {
                    answers |= 32768;
                }
                if let Some(Lower::Style(property)) = r {
                    if crate::code::guarded_values::<ROWS>(p, &b, |v| {
                        crate::baked::region_value(p, &b, property, &v, None)
                    })
                    .is_some()
                    {
                        answers |= 4096;
                    }
                    if crate::code::guarded_values::<ROWS>(p, &b, |_| Some(())).is_some() {
                        answers |= 8192;
                    }
                }
                let decision = match binding::<LISTS, ROWS>(p, None, columns, &b) {
                    Err("regions.arm-bindings") => 1,
                    Err("regions.style-binding.computed") => 2,
                    Err(e) => panic!("{e}"),
                    Ok(_) if tag == 3 && columns.is_some() => 4,
                    Ok(None) => 0,
                    Ok(Some(_)) if tag == 9 => 7,
                    Ok(Some(_)) if tag == 7 && !literal => 6,
                    Ok(Some(_)) => 3,
                };
                println!(
                    "shape\t{ROWS}\t{}\t{}\t{}\t{}\t{id}\t{tag}\t{answers}\t{decision}",
                    LISTS as u8,
                    crate::IMAGE_NODES as u8,
                    columns.is_some() as u8,
                    is_style as u8
                );
            }
        }
    }
}

fn selection<const SELECT: u32>() {
    for mask in [0, crate::IMAGES, crate::LISTS, crate::LISTS | crate::IMAGES] {
        for nodes in [&[][..], &[1, 3, 5][..], &[4][..], &[1, 4][..]] {
            let mut b = PlanBuilder::new(0, 0);
            for &t in nodes {
                b.node(t, None, None, 0, &[], &[], None);
            }
            let links = crate::Links {
                property_mask: mask,
                ..crate::DYNAMIC
            };
            let from = links.regions.unwrap();
            let to = links.selected_regions::<SELECT>(b.plan()).unwrap();
            assert!(std::ptr::fn_addr_eq(from.lower, to.lower));
            let lists = links.selects_list_shape::<SELECT>(b.plan());
            let shape = if std::ptr::fn_addr_eq(from.shape, to.shape) {
                0
            } else if lists {
                2
            } else {
                1
            };
            println!(
                "selection\t{SELECT}\t{mask}\t{}\t{}\t{shape}",
                hex(nodes),
                lists as u8
            );
        }
    }
}

fn source_fields(start: &crate::SourceLinks, ops: &str) -> [u32; 11] {
    use exact_core_data as d;
    let mut s = *start;
    for op in ops.bytes() {
        s = match op {
            b'0' => s.with_viewport(),
            b'1' => s.with_terminal_surface(),
            b'2' => s.with_host_facts(),
            b'3' => s.with_page(),
            b'4' => s.with_accounts(),
            b'5' => s.with_members(),
            b'6' => s.with_pages(),
            _ => unreachable!(),
        };
    }
    let opt = |x: bool| if x { 0 } else { u32::MAX };
    let host = s.host_facts.map_or(u32::MAX, |f| {
        let table: [d::host_facts::Project; 3] = [
            d::host_facts::project,
            d::host_facts::project_page,
            d::host_facts::project_with_page,
        ];
        table
            .iter()
            .position(|&v| std::ptr::fn_addr_eq(f, v))
            .unwrap() as u32
    });
    let lower = [
        (0, d::READS),
        (1, d::HTTP_SENDS),
        (3, d::SOURCES),
        (4, d::MEMBER_READS),
        (5, d::MEMBER_HTTP_SENDS),
        (7, d::MEMBER_SOURCES),
        (8, d::paginated(false, false, false)),
        (9, d::paginated(true, false, false)),
        (11, d::paginated(true, true, false)),
        (12, d::paginated(false, false, true)),
        (13, d::paginated(true, false, true)),
        (15, d::paginated(true, true, true)),
    ]
    .into_iter()
    .find(|(_, f)| std::ptr::fn_addr_eq(s.lower, *f))
    .unwrap()
    .0;
    [
        opt(s.viewport.is_some()), opt(s.terminal_surface.is_some()), host,
        s.reads_page() as u32, s.accounts as u32, s.members as u32,
        s.paginated as u32, lower, s.sends as u32, s.calls as u32, s.schedule as u32,
    ]
}

// Observe the original chains and each possible next operation. Keep
// this exhaustive comparison separate from the fixed replay samples.
fn source_table_reference() {
    use crate::*;
    println!("BEGIN_TABLE");
    for start in [READS, CALL_SENDS, HTTP_SENDS, SOURCES, SCHEDULED_HTTP_SENDS] {
        for mask in 0..128 {
            let mut ops = String::new();
            for op in (0..7).rev() {
                if mask & (1 << op) != 0 {
                    ops.push((b'0' + op) as char);
                }
            }
            println!("{:?}", source_fields(start, &ops));
            for op in b'0'..=b'6' {
                ops.push(op as char);
                println!("{:?}", source_fields(start, &ops));
                ops.pop();
            }
        }
    }
    println!("END_TABLE");
}

fn descriptors() {
    use crate::*;
    for (i, start) in [READS, CALL_SENDS, HTTP_SENDS, SOURCES, SCHEDULED_HTTP_SENDS]
        .into_iter()
        .enumerate()
    {
        for ops in [
            "",
            "0",
            "1",
            "2",
            "3",
            "4",
            "5",
            "6",
            "23",
            "32",
            "33",
            "56",
            "65",
            "0123456",
            "623456454640",
        ] {
            let row = source_fields(start, ops);
            print!("dispatch\t{i}\t{ops}");
            for word in row {
                print!("\t{word}");
            }
            println!();
        }
    }
    let nums = [
        0,
        1,
        (-0.0f64).to_bits(),
        1.0f64.to_bits(),
        f64::NAN.to_bits(),
        f64::NAN.to_bits() + 1,
        f64::INFINITY.to_bits(),
        f64::NEG_INFINITY.to_bits(),
    ];
    for x in nums {
        for y in nums {
            println!(
                "held\t{x}\t{y}\t{}",
                held(&V::Number(f64::from_bits(x)), &V::Number(f64::from_bits(y))) as u32
            );
        }
    }
    let p = contract::compile(
        r#"routes nav
  tab home "/"
    post "/p/:id"

component App
  view
    text "home"
"#,
    )
    .unwrap();
    thread_local! {static CALLS:std::cell::Cell<u32> = const {std::cell::Cell::new(0)};}
    fn location(answer: bool) -> bool {
        CALLS.set(CALLS.get() + 1);
        answer
    }
    let routes = exact_core_eval::routes::Routes::new(&p).unwrap();
    for ok in [false, true] {
        for loc in [u32::MAX, 0, 1] {
            let r = RouteLinks {
                router: if ok { |_, _, _| true } else { |_, _, _| false },
                location: match loc {
                    0 => Some(|_, _, _| location(false)),
                    1 => Some(|_, _, _| location(true)),
                    _ => None,
                },
                ..ROUTES
            };
            let accepted = r.admits(&p, &routes, &V::Unit);
            println!(
                "route\t{}\t{loc}\t{}\t{}",
                ok as u8,
                accepted as u8,
                CALLS.replace(0)
            );
        }
    }
    macro_rules! masks {($($name:ident),*)=>{$(println!("mask\t{}\t{}",stringify!($name),crate::links::$name);)*}}
    masks!(
        CARRIED,
        SCHEDULED,
        STATEFUL,
        STYLED,
        BOUND_STYLE,
        MOUNTED_STYLE,
        BORDERS,
        PROPERTY_WORDS,
        LISTS,
        WINDOWS,
        IMAGES,
        TIMERS,
        PAGINATED,
        DECODE_COMPONENTS,
        CLIPBOARD_WRITER,
        COMPONENTS,
        CONTROLS,
        HOST_COMMANDS,
        ROOT_FONT,
        SCROLL_ACTIONS,
        LITERAL_COLOURS,
        CENTERED_CAPTION,
        HIDDEN_TEXT,
        UNREAD_ROWS,
        GUARD_CALLS,
        DISPLAY_TOGGLE,
        OPTIONAL_DISPLAY,
        NATIVE_BAR,
        TABS,
        PAINT_ORDER,
        VIEWPORT_MINIMA,
        REGION_ROWS,
        PROPERTY_SELECTION
    );
}
