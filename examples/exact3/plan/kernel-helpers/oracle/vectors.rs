#[allow(dead_code)]
mod covered;
use exact_plan_kernel_helpers as kh;
use kh::uses::Uses;

fn mask(u: Uses) -> u64 {
    u.iter().fold(0, |bits, c| bits | (1 << c as u32))
}

fn emit(group: &str, data: &[u8], result: u64, expected: &[u8]) {
    let hex = |s: &[u8]| s.iter().map(|b| format!("{b:02x}")).collect::<String>();
    println!("{group}\t{}\t{result}\t{}", hex(data), hex(expected));
}

fn grants() {
    let test = |s: &str| emit("grant", s.as_bytes(), mask(Uses::NONE.with_grants(s)), b"");
    for policy in [
        "user-presence",
        "biometry-any",
        "biometry-current-set",
        "device-credential",
    ] {
        for optional in ["", " optional"] {
            test(&format!(
                "secret.keep token {policy}{optional}\ndevice.local-auth purpose.lock"
            ));
        }
    }
    for line in [
        "",
        "secret.keep token",
        "device.local-auth purpose.lock",
        "net.fetch https://example.test",
        "fs.read app:/data\nfs.write app:/data",
        "  sqlite.open app:/data/notes.db\n",
        "auth.session https://example.test",
        "auth.callback app:/oauth",
        "secret.keep a user-presence optional optional",
        "secret.keep a nonsense",
        "secret.keep a user-presence apple.orWatch android.strongBox",
        "doc.keep",
        "net.dns-sd x",
        "net.listen\tx",
        "browser.automation",
        "payment.google-pay",
        "payment.apple-pay a",
        "surface.read x",
        "surface.write x",
        "runtime.x",
        "env.launch x",
        "process.spawn x",
        "env.read login:x",
        "secret.hold a",
        "auth.sessionx",
        "\u{3000}sqlite.open\r\n",
        "surface.read",
        "doc.keep x",
        "net.dns-sd\tx",
        "env.read x",
        "\n #comment",
    ] {
        test(line)
    }
    let pool = [
        "auth.session x",
        "secret.keep a user-presence",
        "sqlite.open a",
        "runtime.x",
        "env.launch x",
        "fs.write foo",
    ];
    let mut seed = 0x5ea1u32;
    for _ in 0..16 {
        let mut lines = vec![];
        for _ in 0..4 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            lines.push(pool[seed as usize % pool.len()]);
        }
        test(&lines.join("\n"));
    }
}
fn main() {
    use kh::activation::{REPLAYED, WAITS, WOKEN};
    emit(
        "events",
        &REPLAYED.map(|v| v as u8),
        WOKEN[0] as u64,
        WAITS.join(",").as_bytes(),
    );
    grants();
    panels();
    regions();
    scans();
    extra();
    decoration_cases();
    design_cases();
    bridge_cases();
    heads::all();
    fonts::all();
    props::all();
    wake::all();
    theme::all();
    theme::paints();
    theme::scoped();
    fonts::limits();
    theme::limits();
    overflow_cases();
}

mod fonts;
mod heads;
mod pack;
mod props;
mod theme;
mod views;
mod wake;
use kh::head;
mod edit;
use exact_kernel_style::PropId as P;
use exact_plan::{BindingKind, BindingsRow, Plan, asm::Asm, builder::PlanBuilder};
use kh::design;
fn binding(b: &mut PlanBuilder, id: P, s: &str) -> BindingsRow {
    let mut a = Asm::new();
    a.str(b.str(s));
    BindingsRow {
        kind: BindingKind::Prop,
        id: id as u16,
        expr: b.code(a),
        written: true,
    }
}
fn panel(p: &Plan) {
    let ids: Vec<u8> = kh::panel_sites(p)
        .iter()
        .flat_map(|i| i.0.to_le_bytes())
        .collect();
    emit(
        "panel",
        &pack::plan(p, &[]),
        kh::wakelock_bound(p) as u64 + 2 * kh::bound_prop(p, P::AccessibilityRole) as u64,
        &ids,
    );
}
fn panels() {
    panel(&Plan::default());
    for flags in 0..16 {
        let mut b = PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST, 1);
        let mut key = binding(&mut b, P::NavigationKey, "x");
        let back = binding(&mut b, P::NavigationBack, "go");
        let role = binding(&mut b, P::AccessibilityRole, "tabpanel");
        let other = binding(&mut b, P::AccessibilityRole, "tablist");
        let wake = binding(&mut b, P::Wakelock, "screen");
        let root = b.node(0, None, None, 0, &[key, back], &[], None);
        if flags & 1 != 0 {
            key.kind = BindingKind::Style;
        }
        let child = b.node(0, Some(root), None, 0, &[key], &[], None);
        let mut roles = vec![];
        if flags & 2 != 0 {
            roles.push(other);
        }
        roles.push(role);
        if flags & 4 != 0 {
            roles.push(wake);
        }
        b.node(0, Some(child), None, 0, &roles, &[], None);
        if flags & 8 != 0 {
            b.node(0, Some(root), None, 1, &[role], &[], None);
        }
        panel(b.plan());
    }
}
fn regions() {
    use exact_plan::{RegionKind, TypeKind};
    let mut b = PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST, 1);
    let role = binding(&mut b, P::AccessibilityRole, "tabpanel");
    let key = binding(&mut b, P::NavigationKey, "k");
    let back = binding(&mut b, P::NavigationBack, "go");
    let root = b.node(0, None, None, 0, &[key, back], &[], None);
    let (_, outer) = b.region(RegionKind::When, Some(root), None, 0, key.expr, key.expr, 1);
    let (_, inner) = b.region(
        RegionKind::When,
        None,
        Some(outer[0]),
        0,
        key.expr,
        key.expr,
        1,
    );
    let ty = b.primitive(TypeKind::Number);
    let d = b.derive("role", ty, role.expr);
    let mut a = Asm::new();
    a.load_derive(d);
    let alias = BindingsRow {
        expr: b.code(a),
        ..role
    };
    b.node(0, None, Some(inner[0]), 0, &[alias], &[], None);
    b.node(0, None, Some(outer[0]), 1, &[role], &[], None);
    b.node(0, None, None, 1, &[role], &[], None);
    let mut plan = b.plan().clone();
    panel(&plan);
    plan.derives[0].unsettled = true;
    panel(&plan);
    // The following byte is Return but lies outside the expression.
    let index = plan.nodes.get(1).unwrap().bindings.start as usize;
    plan.bindings.to_mut()[index].expr.len -= 1;
    panel(&plan);
    // LoadDerive with length 6 whose final byte is not Return.
    plan.bindings.to_mut()[index].expr.len += 1;
    let tail = (plan.bindings.get(index).unwrap().expr.offset + 5) as usize;
    plan.code.to_mut()[tail] = 0;
    panel(&plan);
    // A load naming no derive row: one past the last, and far past it.
    // Rust's derives.get refuses both and reads the alias as it is.
    plan.code.to_mut()[tail] = exact_plan::Opcode::Return as u8;
    for missing in [plan.derives.len() as u32, 0xffff_fff0] {
        let at = tail - 4;
        plan.code.to_mut()[at..at + 4].copy_from_slice(&missing.to_le_bytes());
        panel(&plan);
    }
    // One past the last derive, where the packed handler events that
    // follow spell a settled-looking row whose body is the "tabpanel"
    // literal. Rust stops at derives.get(1); so must K.
    let past = (plan.derives.len() as u32).to_le_bytes();
    plan.code.to_mut()[tail - 4..tail].copy_from_slice(&past);
    plan.handlers = [role.expr.offset, role.expr.len, 1]
        .map(|v| exact_plan::HandlersRow {
            event: exact_plan::EventKind::from_wire(v as u8).unwrap(),
            action: exact_plan::ActionsId(0),
            args: exact_plan::ArgsRange { start: 0, len: 0 },
        })
        .to_vec();
    panel(&plan);
}

fn scan(p: &Plan) {
    use kh::{activation::*, uses::*};
    let mut flags = mask(uses(p));
    for (i, v) in [
        runs_sounds(p),
        uses_midi(p),
        keeps_midi(p),
        uses_picture_in_picture(p),
        chooses_locale(p),
        svg_filters(p),
        svg_islands(p),
        runtime_kept(p),
        offers_tools(p),
    ]
    .into_iter()
    .enumerate()
    {
        flags |= (v as u64) << (40 + i);
    }
    emit("scan", &pack::plan(p, &[]), flags, b"");
}
fn scans() {
    use exact_kernel_style::{NodeType as N, StyleId as S};
    use exact_plan::{EventKind as E, SequencesRow, Stdlib as F, TypeKind};
    let new = || PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST, 1);
    scan(&Plan::default());
    for keep in [false, true] {
        let mut b = new();
        let number = b.primitive(TypeKind::Number);
        let hud = b.record("Hud", &[("count", number)]);
        let world = b.str("world");
        let mut argument = Asm::new();
        argument.str(world);
        let a = b.code(argument);
        let r = b.resource("hud", "exactSurface", &[a], hud, None);
        b.surface("world", &[]);
        if keep {
            b.set_resource_keep(r);
        }
        b.node(0, None, None, 0, &[], &[], None);
        scan(&b.finish().unwrap());
    }
    for source in [
        "exactViewport",
        "exactDelivery",
        "exactTime",
        "exactMidi",
        "exactCanvasPerformance",
        "exactSurface",
        "other",
    ] {
        let mut b = new();
        let n = b.primitive(TypeKind::Number);
        b.resource("r", source, &[], n, None);
        scan(b.plan());
    }
    for face in [
        "{}",
        "null",
        "[]",
        "bad",
        r#"{"doors":false}"#,
        r#"{"doors":[]}"#,
        r#"{"doors":["mobile"]}"#,
        r#"{"doors":[0,"w\u0065b"]}"#,
        r#"{"doors":["web"],"doors":[]}"#,
        // Text the grants tape reads but serde_json refuses.
        r#"{"doors":["web"],}"#,
        r#"{"doors":["web"],"v":"\ud800"}"#,
        "{\"doors\":[\"web\"],\"v\":\"\u{1}\"}",
        r#"{"doors":["web"],"v":01}"#,
        r#"{"doors":["web"],"v":1e500}"#,
        r#"{"doors":["web"],"v":1.797693134862315807e308}"#,
        r#"{"doors":["web"],"v":1.797693134862315808e308}"#,
        r#"{"doors":["web"],"v":-1797.693134862315808e305}"#,
        r#"{"doors":["web"],"v":0.0001e312}"#,
        r#"{"doors":["web"],"v":1e-99999999999}"#,
        r#"{"doors":["web"],"v":0e99999999999}"#,
    ] {
        let mut b = new();
        b.tool("x", "", [false; 3], "", exact_plan::ActionsId(0), [None; 3]);
        let id = b.str(face);
        let mut p = b.plan().clone();
        p.tools[0].face = id;
        scan(&p);
    }
    // serde_json stops at 128 nested arrays and objects.
    for depth in [126, 127, 128] {
        let mut b = new();
        b.tool("x", "", [false; 3], "", exact_plan::ActionsId(0), [None; 3]);
        let id = b.str(&format!("{{\"doors\":[\"web\"],\"v\":{}{}}}", "[".repeat(depth), "]".repeat(depth)));
        let mut p = b.plan().clone();
        p.tools[0].face = id;
        scan(&p);
    }
    for (id, s) in [
        (P::Markup, "markdown"),
        (P::Markup, "plain"),
        (P::Markup, "?"),
        (P::HeightDragFor, ""),
        (P::TransformDragFor, ""),
        (P::ReorderFor, ""),
        (P::SharedElement, ""),
        (P::Virtualized, "false"),
        (P::Virtualized, "?"),
        (P::BackgroundMaterial, ""),
        (
            P::DecorationStyles,
            r#"{"a":[[57,3],[141],[155],[null],[4294967296]],"b":false}"#,
        ),
        (P::DecorationStyles, "{"),
        (P::ListStyle, ""),
        (P::Dataset, ""),
        (P::Dataset, "exact-gesture"),
        (P::AccessibilityControls, ""),
        (P::Tip, ""),
        (P::Tip, "x"),
        (P::Type, "date"),
        (P::Type, "time"),
        (P::Type, "datetime-local"),
        (P::Hatch, ""),
        (P::Src, ""),
        (P::Datetime, ""),
    ] {
        let mut b = new();
        let mut row = binding(&mut b, id, s);
        if s == "?" || s == "false" {
            let mut a = Asm::new();
            if s == "false" {
                a.bool(false);
            }
            row.expr = b.code(a);
        }
        b.node(0, None, None, 0, &[row], &[], None);
        scan(b.plan());
    }
    for accept in [
        "",
        ", ,",
        " Image/png ,VIDEO/*,",
        "image/png,text/plain",
        "?",
    ] {
        let mut b = new();
        let ty = binding(&mut b, P::Type, "file");
        let mut row = binding(&mut b, P::Accept, accept);
        if accept == "?" {
            row.expr = b.code(Asm::new());
        }
        b.node(0, None, None, 0, &[ty, row], &[], None);
        scan(b.plan());
    }
    for id in [
        S::GridAutoFlow,
        S::JustifyItems,
        S::BackdropFilter,
        S::TextTransform,
        S::ContentTransition,
        S::ClipPath,
        S::Animation,
        S::ExitAnimation,
        S::BoxShadow,
        S::BackgroundImage,
        S::MaskImage,
        S::TextShadow,
        S::CornerShape,
        S::Rotate,
        S::RotateAxis,
        S::SymbolPalette,
        S::TextStrokeColor,
        S::TextStrokeWidth,
        S::DragTimeline,
        S::TimelineScope,
        S::ScrollTimelineName,
        S::ViewTimelineInset,
        S::Transition,
        S::LayoutTransition,
    ] {
        for text in if matches!(id, S::Transition | S::LayoutTransition) {
            &["none", " none ", "", "spring", "fast", "?"][..]
        } else {
            &["x"][..]
        } {
            let mut b = new();
            let mut row = binding(&mut b, P::Tip, text);
            row.kind = BindingKind::Style;
            row.id = id as u16;
            if *text == "?" {
                row.expr = b.code(Asm::new());
            }
            b.node(0, None, None, 0, &[row], &[], None);
            scan(b.plan());
        }
    }
    // Each side of both timeline style ranges, by wire number.
    for id in [
        S::DragTimeline as u16 - 1,
        S::TimelineScope as u16 + 1,
        S::ScrollTimelineName as u16 - 1,
        S::ViewTimelineInset as u16 + 1,
    ] {
        let mut b = new();
        let mut row = binding(&mut b, P::Tip, "x");
        row.kind = BindingKind::Style;
        row.id = id;
        b.node(0, None, None, 0, &[row], &[], None);
        scan(b.plan());
    }
    for n in [
        N::SvgMask,
        N::SvgFilter,
        N::Canvas,
        N::WebView,
        N::NativeView,
        N::Svg,
        N::SvgPath,
        N::View,
    ] {
        let mut b = new();
        let mut row = binding(&mut b, P::Tip, "x");
        row.kind = BindingKind::Style;
        row.id = S::Filter as u16;
        b.node(
            n as u8,
            None,
            None,
            0,
            if matches!(n, N::Svg | N::SvgPath | N::View) {
                std::slice::from_ref(&row)
            } else {
                &[]
            },
            &[],
            None,
        );
        scan(b.plan());
    }
    for e in [
        E::Midimessage,
        E::Longpress,
        E::Swipeleft,
        E::Swiperight,
        E::Panrelease,
        E::Detentrelease,
        E::Pancancel,
        E::Heightrelease,
        E::Transformgeometry,
        E::Transformrelease,
        E::Reorderdrop,
        E::Reachstart,
        E::Reachend,
        E::Drop,
        E::Dragenter,
        E::Dragleave,
        E::Paste,
        E::Press,
    ] {
        let mut b = new();
        b.node(
            0,
            None,
            None,
            0,
            &[],
            &[(e, exact_plan::ActionsId(0), &[])],
            None,
        );
        scan(b.plan());
    }
    for name in [
        "saveFile",
        "share",
        "showPicker",
        "showOpenFilePicker",
        "showDirectoryPicker",
        "showSaveFilePicker",
        "requestPermission",
        "playSound",
        "playSounds",
        "stopSounds",
        "setSounds",
        "sendMIDI",
        "requestMIDIAccess",
        "requestPictureInPicture",
        "setLocale",
        "other",
    ] {
        let mut b = new();
        let mut a = Asm::new();
        a.bool(false).command(b.str(name), 0);
        let c = b.code(a);
        b.action("x", &[], &[], c);
        scan(b.plan());
    }
    for f in [
        F::Frame,
        F::RangeFrame,
        F::Measure,
        F::ElementFromPoint,
        F::ElementsFromPoint,
        F::QuerySelectorAll,
        F::FormatDay,
        F::FormatDecimal,
        F::FormatDate,
        F::FormatNumber,
        F::ToFixed,
        F::FormatTime,
        F::ToLowerCase,
        F::ToUpperCase,
    ] {
        let mut b = new();
        let mut a = Asm::new();
        a.call(f);
        let c = b.code(a);
        b.action("x", &[], &[], c);
        scan(b.plan());
        if f == F::FormatTime {
            let mut p = b.plan().clone();
            p.format = Some(exact_plan::SlotsId(0));
            scan(&p);
        }
    }
    for clock in ["", "port"] {
        let mut b = new();
        let c = binding(&mut b, P::Tip, clock).expr;
        let name = b.str("x");
        b.sequence(SequencesRow {
            name,
            gated: false,
            gate: c,
            keyed: false,
            key: c,
            tracks: c,
            bpm: c,
            from: c,
            count_in: c,
            clock: c,
            clock_out: c,
            ended: None,
        });
        scan(b.plan());
    }
    let mut b = new();
    b.str("env(viewport-segment-right)");
    b.sound("a", 1, 44100, 1, "");
    b.keyframes("a", "none");
    let mut p = b.plan().clone();
    p.router = Some(exact_plan::SlotsId(1));
    scan(&p);
    use kh::uses::Capability;
    let mut set = Uses::NONE;
    for c in Capability::ALL {
        let u = Uses::NONE.with(c);
        assert!(Uses::NONE.is_empty() && !u.is_empty());
        assert!(!Uses::NONE.has(c) && u.has(c));
        assert_eq!(Capability::from_name(c.name()),Some(c));
        emit(
            "cap",
            c.name().as_bytes(),
            c as u64,
            u.to_string().as_bytes(),
        );
        set = set.with(c);
    }
    emit("display", b"", mask(set), set.to_string().as_bytes());
    let fetch = Uses::NONE.with_grants("net.fetch https://example.test");
    let sql = Uses::NONE.with_grants("  sqlite.open app:/data/notes.db\n");
    emit(
        "beyond",
        &mask(fetch).to_le_bytes(),
        mask(sql),
        sql.beyond(fetch).to_string().as_bytes(),
    );
}
fn extra() {
    use exact_plan::{Code, Stdlib};
    use kh::uses::{Units, uses_units};
    struct More(Plan, Code);
    impl Units for More {
        fn plan(&self) -> &Plan {
            &self.0
        }
        fn each_unit(&self, f: &mut dyn FnMut(Code)) {
            f(self.1);
        }
    }
    let mut b = PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST, 1);
    let mut a = Asm::new();
    a.call(Stdlib::Measure).command(b.str("share"), 0);
    let c = b.code(a);
    let x = More(b.plan().clone(), c);
    emit(
        "units",
        &pack::plan(x.plan(), &[c]),
        mask(uses_units(&x)),
        b"",
    );
    // Each two-byte-operand load before a call: its operand's bytes spell
    // Call FormatDate, so a wrong width reads a call that is not there or
    // skips the one that is. A string literal naming a command is no
    // command.
    use exact_plan::{Opcode, asm::Arg};
    let fake = 33 | (Stdlib::FormatDate as u16) << 8;
    for op in [
        Opcode::LoadParam,
        Opcode::LoadItem,
        Opcode::LoadBound,
        Opcode::Field,
        Opcode::LoadLocal,
        Opcode::LoadIndex,
    ] {
        let mut b = PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST, 1);
        let mut a = Asm::new();
        a.op(op, &[Arg::U16(fake)]).call(Stdlib::Measure);
        let c = b.code(a);
        let x = More(b.plan().clone(), c);
        emit("units", &pack::plan(x.plan(), &[c]), mask(uses_units(&x)), b"");
    }
    let mut b = PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST, 1);
    let mut a = Asm::new();
    a.str(b.str("share")).call(Stdlib::Measure);
    let c = b.code(a);
    let x = More(b.plan().clone(), c);
    emit("units", &pack::plan(x.plan(), &[c]), mask(uses_units(&x)), b"");
    for s in ["", "IO", "unknown", " text_transform"] {
        emit(
            "unknown",
            s.as_bytes(),
            kh::uses::Capability::from_name(s).map_or(u32::MAX, |c| c as u32) as u64,
            b"",
        );
    }
}

fn decoration_cases() {
    use exact_kernel_style::{ColorValue::*, StyleId};
    use exact_plan::Value as V;
    use kh::decorations::*;
    use serde_json::json;
    for s in [
        " light-dark(#d52c36, #ff6762) ",
        "#1a85d4",
        "",
        "  ",
        "not a colour",
        "light-dark(#d52c36 #ff6762)",
        "currentcolor",
        "inherit",
        "light-dark(currentcolor, #000)",
        "var(--x)",
        "var(--x, #fff)",
        "env(safe-area-inset-top)",
        "attr(data-c type(<color>))",
        "if(media(print): red)",
        "light-dark(if(style(--x: 1): red), #000)",
        "inherit(--x)",
        "v\\61r(--exact-separator)",
        "var(--exact-lin\u{212A}text)",
        "var(--exact-separator)",
        "VAR(--exact-separator, inherit)",
        "var(--exact-accent, var(--exact-linktext))",
        // The accent fallback admits only web roles (audit m8).
        "var(--exact-accent, Canvas)",
        "var(--exact-accent, -exact-label)",
        "var(--exact-accent, var(--exact-label))",
        "var(--exact-accent, AccentColor)",
        // System roles by exact name: var() admits only the web ones,
        // the -exact- prefix none.
        "var(--exact-canvas)",
        "var(--exact-Highlight, red)",
        "var(--exact-linktext)",
        "var(--exact-AccentColor)",
        "-exact-canvas",
        "-exact-linktext",
        "-exact-AccentColor",
        "-exact-label",
        "red",
        "rgb(1,2,3)",
        "light-dark(rgb(2, 3, 5),#fff)",
        "#f008",
        "CanvasText",
        "-apple-system-red",
        // Platform colours whose legacy fallback K refuses before any handle
        // request (a valid fallback is the host interner's, compared in
        // the generated cases).
        "-exact-platform-color()",
        "-exact-platform-color(ios x, light-dark(red))",
        "-exact-platform-color(ios x, light-dark(red,))",
    ] {
        let (tag, a, b) = match face_color(s) {
            Some(Fixed(c)) => (1, c.0, 0),
            Some(LightDark(c, d)) => (2, c.0, d.0),
            Some(Role(r)) => (3, u32::from(r), 0),
            Some(Wide(_)) => (4, 0, 0),
            Some(Platform(_)) => (5, 0, 0),
            None => (0, 0, 0),
            _ => unreachable!(),
        };
        emit(
            "color",
            s.as_bytes(),
            tag,
            &[a.to_le_bytes(), b.to_le_bytes()].concat(),
        );
    }
    let table=json!({"mention":[[StyleId::TextColor as u16,"#1083fe"],[StyleId::TextDecorationLine as u16,"underline"]]}).to_string();
    for s in [
        &table[..],
        "not json",
        r#"{"bad":[1]}"#,
        r#"{"bad":[[65535,1]]}"#,
        r#"{"k":true}"#,
        r#"{"x":[[1,false]]}"#,
        r#"{"b":[],"a":[[0,2]]}"#,
        // Each malformed row shape.
        r#"{"a":[[]]}"#,
        r#"{"a":[[1]]}"#,
        r#"{"a":[[1,2,3]]}"#,
        r#"{"a":[[256,1]]}"#,
        r#"{"a":[[-1,1]]}"#,
        r#"{"a":[[1.5,1]]}"#,
        r#"{"a":[{"x":1,"y":2}]}"#,
        r#"{"a":[{"x":1}]}"#,
        r#"{"a":[3]}"#,
        // Literal values at the edge of f64, in serde_json's rounding;
        // 1e308 parses and the setter refuses it, 1e38 fits an f32.
        r#"{"a":[[1,1.797693134862315807e308]]}"#,
        r#"{"a":[[1,1.797693134862315808e308]]}"#,
        r#"{"a":[[1,-1797.693134862315808e305]]}"#,
        r#"{"a":[[1,0.0001e312]]}"#,
        r#"{"a":[[1,1e38]]}"#,
        r#"{"a":[[1,1e-99999999999]]}"#,
    ] {
        let (status, names) = match StyleTable::decode(s) {
            Ok(t) => {
                assert!(t.get("missing").is_none());
                (0, t.names().collect::<Vec<_>>().join(","))
            },
            Err(e) => (
                match e.as_str() {
                    "decoration styles: invalid row" => 3,
                    "decoration styles: expected rows" => 2,
                    "decoration styles: unknown row" => 4,
                    "decoration styles: expected literal" => 6,
                    // The kernel's typed setter refused the row (it
                    // is the host's, so the replay answers it with 2).
                    e if e.starts_with("decoration styles: ") => 8,
                    _ => 1,
                },
                String::new(),
            ),
        };
        emit("styles", s.as_bytes(), status, names.as_bytes());
    }
    // The f64 each numeric row literal hands the kernel setter, as
    // serde_json reads it: K must store the same bits at every request.
    for s in [
        r#"{"a":[[1,-2],[1,-0],[1,0],[1,1.5],[1,0.1],[1,1e38],[1,1e308]],"b":[[2,"x"],[2,4294967296.5]]}"#,
        r#"{"a":[[1,18446744073709551615],[1,9223372036854775808],[1,9223372036854775807],[1,-9223372036854775808]]}"#,
        r#"{"z":[[1,9007199254740993],[1,-9007199254740993],[1,123456789012345678901234567890]],"y":[]}"#,
        r#"{"a":[[1,2.2250738585072011e-308],[1,1e-99999999999],[1,0.0001e312]]}"#,
        r#"{"a":[[1,1.00000000000000011102230246251565404236316680908203125],[1,9007199254740992.9999999999999]]}"#,
    ] {
        let table: std::collections::BTreeMap<String, serde_json::Value> = serde_json::from_str(s).unwrap();
        let mut bits = Vec::new();
        for row in table.values().flat_map(|rows| rows.as_array().unwrap()) {
            if let Some(n) = row[1].as_f64() {
                bits.extend(n.to_bits().to_le_bytes());
            }
        }
        emit("style_bits", s.as_bytes(), 0, &bits);
    }
    let refused = r#"{"a":[[1,"abc"],[1,null]]}"#;
    let message=StyleTable::decode(refused).unwrap_err();
    assert!(message.starts_with("decoration styles: WrongKind"));
    emit("styles",refused.as_bytes(),8,b"");
    for s in ["[]","[1"," [1","\n [","null","true","false","1","-2","-0","1.210","1e3","1e24","1e-8","1e999","\"a\"","\"é😝\"","\"abc\\n\"","\"a\\u0000\"","nulll","bad","0.1a","false]","n", " ","{", "[]xxx","[\"xxx",
        // serde_json's own decimal rounding, and integers past u64 and i64.
        "1.00000000000000011102230246251565404236316680908203125","9007199254740992.9999999999999",
        "2.2250738585072011e-308","18446744073709551615","18446744073709551616","-9223372036854775808",
        "-9223372036854775809","123456789012345678901234567890",
        // Object keys: an escape error at each position, and input ending
        // right after a key.
        r#"{"a""#, r#"{"a" "#, "{\"a\"\n", r#"{"\x":1}"#, r#"{"a\x":1}"#, r#"{"\ud800":1}"#, r#"{"\ud800\u0041":1}"#,
        "{\"a\u{1}\":1}", r#"{"\u12":1}"#, r#"{"\u12"#, r#"{"a\"#, r#"{"a"#] {
        let message=StyleTable::decode(s).unwrap_err();
        emit("map_error",s.as_bytes(),0,message.as_bytes());
    }
    let span = V::record(vec![V::str("mention"), V::Number(1.), V::Number(3.)]);
    let record = V::record(vec![V::str("a😀z"), V::list(vec![span])]);
    let offset = |n| {
        V::record(vec![
            V::str("a"),
            V::list(vec![V::record(vec![
                V::str("h"),
                V::Number(n),
                V::Number(2.),
            ])]),
        ])
    };
    for v in [
        &record,
        &V::Unit,
        &V::record(vec![]),
        &offset(f64::NAN),
        &offset(f64::INFINITY),
        &offset(4294967296.),
        &offset(-4.2),
        &V::record(vec![V::Unit, V::Unit]),
        &V::record(vec![V::Unit, V::list(vec![])]),
    ] {
        let mut w = pack::Wire::default();
        w.value(v);
        let (err, result) = match from_value(v) {
            Ok(v) => (0, v),
            Err(e) => (
                match e.as_str() {
                    "decorations: invalid record shape" => 1,
                    "decorations: expected a list" => 2,
                    "decorations: expected text" => 3,
                    "decorations: offset must be finite" => 4,
                    _ => panic!("{e}"),
                },
                String::new(),
            ),
        };
        emit("value", &w.0, err, result.as_bytes());
    }
    for v in [
        V::list(vec![V::record(
            (0..8).map(|i| V::str(&format!("x{i}"))).collect(),
        )]),
        V::Unit,
        V::list(vec![V::Unit]),
        V::list(vec![V::record(vec![V::Unit; 8])]),
    ] {
        let mut w = pack::Wire::default();
        w.value(&v);
        let (err, result) = match atom_faces(&v) {
            Ok(v) => (0, v),
            Err(e) => (
                match e.as_str() {
                    "atomFaces: invalid record shape" => 1,
                    "atomFaces: expected a list" => 2,
                    "atomFaces: expected text" => 3,
                    _ => panic!("{e}"),
                },
                String::new(),
            ),
        };
        emit("faces", &w.0, err, result.as_bytes());
    }
    let text = from_value(&record).unwrap();
    let mut r = json!({"value":"abc","spans":[{"name":"unknown","start":-4.2,"end":3.9}]});
    let valid = r.to_string();
    r["spans"][0]["start"] = json!("bad");
    for s in [
        &text,
        &valid,
        &r.to_string(),
        "{}",
        "null",
        "[]",
        "{",
        r#"{"value":"a"}"#,
        r#"{"value":"a","spans":[{}]}"#,
        r#"{"value":"","spans":[{"name":"a","start":0}]}"#,
        r#"{"value":"a\"\n","spans":[{"name":"\u03b1","start":5e9,"end":0.5}]}"#,
        // An offset that is no number, though its text reads as one.
        r#"{"value":"a","spans":[{"name":"a","start":"0","end":1}]}"#,
        r#"{"value":"a","spans":[{"name":"a","start":0,"end":"1"}]}"#,
        r#"{"value":"a","spans":[{"name":"a","start":[0],"end":1}]}"#,
        r#"{"value":"a","spans":[{"name":"a","start":0,"end":true}]}"#,
    ] {
        let mut w = pack::Wire::default();
        let err = match decode(s) {
            Ok(v) => {
                w.decoration(&v);
                emit("encode", &w.0, 0, encode(&v).as_bytes());
                0
            }
            Err(e) => match e.as_str() {
                "decorations: value must be a string" => 2,
                "decorations: spans must be a list" => 3,
                "decorations: name must be a string" => 4,
                "decorations: start must be a finite offset" => 5,
                "decorations: end must be a finite offset" => 6,
                _ => 1,
            },
        };
        emit("decode", s.as_bytes(), err, &w.0);
    }
    let mut b = PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST, 1);
    let r = binding(&mut b, P::DecorationStyles, r#"{"foo":[[57,1e500]]}"#);
    b.node(0, None, None, 0, &[r], &[], None);
    b.tool("x", "", [false; 3], "", exact_plan::ActionsId(0), [None; 3]);
    let id = b.str(r#"{"v":1e500}"#);
    let mut p = b.plan().clone();
    p.tools[0].face = id;
    scan(&p);
}

fn design_cases() {
    use design::*;
    use pack::Wire;
    fn parse(s: &str) {
        let mut w = Wire::default();
        if let Some(e) = Edit::parse(s) {
            w.edit(&e);
        }
        emit("parse", s.as_bytes(), 0, &w.0);
    }
    fn save(edit: Edit) {
        let mut w = Wire::default();
        w.edit(&edit);
        let s = edit.json();
        emit("json", &w.0, 0, s.as_bytes());
        parse(&s);
    }
    let one = Token {
        name: "a".into(),
        value: "α".into(),
        slices: vec![],
    };
    let mut two = Token {
        name: "b".into(),
        value: "blue".into(),
        slices: vec!["left".into(), "right".into()],
    };
    let old = vec![one.clone(), two.clone()];
    two.slices[1] = "r\"eg".into();
    let new = vec![one.clone(), two.clone()];
    for p in [Plan::default(), {
        let mut b = PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST, 1);
        b.axis("mode", &["dark", "light"]);
        b.theme_token("c", "Canvas", "red", 0, &["red", "blue"]);
        b.keyframes("bounce", "from {opacity:0}");
        b.node(0, None, None, 0, &[], &[], None);
        b.finish().unwrap()
    }] {
        let mut w = Wire::default();
        w.tokens(&tokens(&p));
        emit("tokens", &pack::plan(&p, &[]), 0, &w.0);
        emit("shape", &pack::plan(&p, &[]), 0, shape(&p).as_bytes());
        emit("structure", &p.encode(), 0, structure(&p).as_bytes());
    }
    for (value, invalid) in [
        ("red", 0),
        ("blue", 0),
        ("color(--foo 1 0 0)", 0),
        ("red", 1),
        ("red", 2),
        ("red", 3),
    ] {
        let mut b = PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST, 1);
        let mut a = Asm::new();
        a.str(b.str("z")).command(b.str("alpha"), 0);
        let code = b.code(a);
        b.action("x", &[], &[], code);
        b.theme_entry("color", "Canvas", value);
        b.node(0, None, None, 0, &[], &[], None);
        let mut p = b.finish().unwrap();
        p.compiler_identity = 31;
        if invalid == 1 {
            p.code.to_mut()[0] = 255;
        }
        if invalid == 2 {
            p.actions[0].body.offset = 1;
        }
        if invalid == 3 {
            p.code.to_mut()[1] = 255;
        }
        emit("structure", &p.encode(), 0, structure(&p).as_bytes());
    }
    // Send's string is its second operand, after a mutation index.
    let mut b = PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST, 1);
    let mut a = Asm::new();
    b.str("unused");
    a.send(exact_plan::MutationsId(0), b.str("source"), 0);
    let body = b.code(a);
    b.action("x", &[], &[], body);
    let p = b.plan();
    emit("structure", &p.encode(), 0, structure(p).as_bytes());
    // Each optional header field (bits 0..=5), an optional table, which adds
    // EXT_FEATURES (bit 6), the data pool, and all of them at once.
    for case in 0..10 {
        let mut b = PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST, 1);
        b.node(0, None, None, 0, &[], &[], None);
        let mut p = b.finish().unwrap();
        let all = case == 9;
        if case == 0 || all { p.router = Some(exact_plan::SlotsId(0)); }
        if case == 1 || all { p.locale = Some(exact_plan::SlotsId(1)); }
        if case == 2 || all { p.format = Some(exact_plan::SlotsId(2)); }
        if case == 3 || all { p.snapshot_entry = "entry".into(); }
        if case == 4 || all { p.surface = "terminal".into(); }
        if case == 5 || all { p.snapshot_refresh = Some(exact_plan::SourcesId(3)); }
        if case == 6 || all { p.list_maxima.push(exact_plan::ListMaximaRow { maximum: 7 }); }
        if case == 7 || all { p.data = vec![1, 2, 3].into(); }
        if case == 8 || all { p.compiler_identity = 0x0102030405060708; }
        emit("structure", &p.encode(), 0, structure(&p).as_bytes());
    }
    for (kind, s) in [
        (5, "italic 400 12px/1.5 A Serif"),
        (5, "12rem"),
        (5, "bad"),
        (5, "12px A\u{8}\u{301}\u{200d}B"),
        // Debug escapes, each toggle point of the escape table and its neighbour.
        (5, "12px A\"B\\C"),
        (5, "12px A\tB\rC\nD\0E"),
        (5, "12px A\u{7e}\u{7f}\u{a0}\u{a1}\u{ac}\u{ad}\u{ae}B"),
        // Theme size keywords and the largest weight.
        (5, "-exact-body A"),
        (5, "-EXACT-x/2 A"),
        (5, "-apple-system-body A"),
        (5, "-apple-system A"),
        (5, "65535 12px A"),
        (5, "65536 12px A"),
        (6, "  serif  "),
    ] {
        let mut b = PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST, 1);
        let id = b.str(s);
        b.theme_entry("token", "", "red");
        let mut p = b.plan().clone();
        p.theme[0].kind = kind;
        p.theme[0].value = id;
        emit("shape", &pack::plan(&p, &[]), 0, shape(&p).as_bytes());
    }
    for rows in [&[][..], &old, &new] {
        let mut w = Wire::default();
        w.tokens(rows);
        emit("digest", &w.0, 0, digest(rows).as_bytes());
        let e = snapshot("s", rows);
        let mut exp = Wire::default();
        exp.edit(&e);
        emit("snapshot", &w.0, 0, &exp.0);
        save(e);
    }
    for rows in [old.clone(), new.clone(), vec![one], vec![two.clone(), two]] {
        let mut a = Wire::default();
        a.tokens(&old);
        let n = a.0.len();
        a.tokens(&rows);
        let mut exp = Wire::default();
        if let Some(e) = batch("s", &old, &rows) {
            exp.edit(&e);
            save(e);
        }
        emit("batch", &a.0, n as u64, &exp.0);
    }
    let mut e = notice("s", "design");
    let mut exp = Wire::default();
    exp.edit(&e);
    emit("notice", b"design", 0, &exp.0);
    save(e.clone());
    for run in [None, Some("R".to_string())] {
        let last = Scrub {
            id: "x".into(),
            rev: 2,
            run: run.clone(),
        };
        for id in ["x", "z"] {
            for rev in [1, 2, 3, u64::MAX] {
                for current in [None, Some("R".to_string()), Some("gone".to_string())] {
                    let s = Scrub {
                        id: id.into(),
                        rev,
                        run: current,
                    };
                    let retired = vec!["gone".to_string()];
                    let mut w = Wire::default();
                    w.age(&s, &last, &retired);
                    emit("older", &w.0, s.older(&last, &retired) as u64, b"");
                }
            }
        }
        e.scrub = Some(Scrub {
            rev: u64::MAX,
            ..last
        });
        save(e.clone());
    }
    for s in [
        "{",
        "{}",
        r#"{"kind":"forma-batch","structure":"","design":"","tokens":[]}"#,
        r#"{"kind":"forma-snapshot","structure":"x","design":"a","tokens":[],"scrub":{"id":"a","rev":-1}}"#,
        r#"{"kind":"forma-snapshot","structure":"x","design":"a","tokens":[{"name":"a","value":"b","slices":[null]}]}"#,
        // Each refusal of the kind and of the four required fields.
        r#"{"kind":"forma-other","structure":"x","design":"a","tokens":[]}"#,
        r#"{"kind":1,"structure":"x","design":"a","tokens":[]}"#,
        r#"{"kind":"forma-snapshot","structure":1,"design":"a","tokens":[]}"#,
        r#"{"kind":"forma-snapshot","structure":"x","design":null,"tokens":[]}"#,
        r#"{"kind":"forma-snapshot","structure":"x","design":"a","tokens":{}}"#,
        r#"{"kind":"forma-batch","structure":"x","design":"a","tokens":[]}"#,
        r#"{"kind":"forma-batch","structure":"x","base":"b","design":"a","tokens":[]}"#,
        r#"{"kind":"forma-snapshot","structure":"x","design":"a","tokens":[{"name":"a","value":1,"slices":[]}]}"#,
    ] {
        parse(s);
    }
}
fn bridge_cases() {
    use kh::bridge::*;
    let new = || PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST, 1);
    for path in [
        "",
        "a",
        "evenodd:M1 2",
        "evenodd:",
        "evenodd: \u{2002}",
        "unknown:d",
        "evenodd:d:e",
    ] {
        let mut b = new();
        b.icon("x", "star", "0 0 1 1", path, "image");
        let p = b.plan();
        let icon = icon_of(p, &p.icons[0]);
        emit(
            "icon",
            path.as_bytes(),
            icon.map_or(0, |i| 1 + i.even_odd as u64),
            b"",
        );
        for s in [
            "symbol:x",
            "symbol:sf/star",
            "symbol:sf/",
            "symbol:none",
            "x",
        ] {
            let mut wire = pack::Wire::default();
            wire.blob(s.as_bytes());
            wire.0.extend(pack::plan(p, &[]));
            emit(
                "symbol",
                &wire.0,
                0,
                icon_source(p, P::ImageSource, s.into())
                    .as_str()
                    .unwrap()
                    .as_bytes(),
            );
        }
    }
    for count in [0, 2, 65] {
        let mut b = new();
        for i in 0..count {
            b.axis(&format!("x{i}"), if i < 2 { &["a", "b"] } else { &["a"] });
        }
        let p = b.plan();
        emit("tuples", &pack::plan(p, &[]), tuples(p) as u64, b"");
        for s in [
            "",
            "  ,",
            "x0=b",
            "x0=b, x1=a",
            "x0=a x0=b",
            "x64=a",
            "x0=bad",
            "x1",
            "x0=b\tx1=a",
        ] {
            let mut w = pack::Wire::default();
            w.blob(s.as_bytes());
            w.0.extend(pack::plan(p, &[]));
            emit(
                "pins",
                &w.0,
                pinned(p, s, 5).map_or(0, |v| 1 << 32 | v as u64),
                b"",
            );
        }
        for pins in [
            vec![],
            vec![("x0", "a")],
            vec![("x0", "a"), ("x0", "b")],
            vec![("x64", "a")],
        ] {
            let mut pairs = pack::Wire::default();
            for (a, b) in &pins {
                pairs.blob(a.as_bytes());
                pairs.blob(b.as_bytes());
            }
            let mut w = pack::Wire::default();
            w.blob(&pairs.0);
            w.0.extend(pack::plan(p, &[]));
            emit(
                "pairs",
                &w.0,
                window_with(p, 5, &pins).map_or(0, |v| 1 << 32 | v as u64),
                b"",
            );
        }
    }
}

#[allow(dead_code)]
mod analysis;
fn put(b: &mut Vec<u8>, s: &str) {
    b.extend(pack::word(s.len()).to_le_bytes());
    b.extend(s.as_bytes());
}

fn overflow_cases() {
    use kh::bridge::*;
    use std::panic::{catch_unwind, AssertUnwindSafe};
    for count in [31, 32, 33] {
        let mut b = PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST, 1);
        for i in 0..count {
            b.axis(&format!("x{i}"), &["a", "b"]);
        }
        let p = b.plan();
        let data = pack::plan(p, &[]);
        let total = catch_unwind(AssertUnwindSafe(|| tuples(p)));
        emit("tuples", &data, total.map_or(1 << 32, u64::from), b"");
        for repeat in [false, true] {
            let mut pairs = vec![("x0", "b")];
            if repeat { pairs.push(("x0", "a")); }
            let s = if repeat { "x0=b,x0=a" } else { "x0=b" };
            let mut bytes = pack::Wire::default();
            for (key, value) in &pairs {
                bytes.blob(key.as_bytes());
                bytes.blob(value.as_bytes());
            }
            for (tag, input, result) in [
                ("pins", s.as_bytes(), catch_unwind(AssertUnwindSafe(|| pinned(p, s, 5)))),
                ("pairs", &bytes.0[..], catch_unwind(AssertUnwindSafe(|| window_with(p, 5, &pairs)))),
            ] {
                let mut w = pack::Wire::default();
                w.blob(input);
                w.0.extend(&data);
                emit(tag, &w.0, result.map_or(2 << 32, |v| v.map_or(0, |n| 1 << 32 | u64::from(n))), b"");
            }
        }
        let pins = (0..count).map(|i| format!("x{i}=b")).collect::<Vec<_>>().join(",");
        let mut patch = exact_kernel_style::StyleProps::default();
        let value = exact_plan::Value::str(&pins);
        let id = exact_kernel_style::StyleId::Mode as u16;
        let panic = catch_unwind(AssertUnwindSafe(|| set_plan_style(&mut patch, id, &value, p))).is_err();
        let mut w = pack::Wire::default();
        w.value(&value);
        w.0.extend(&data);
        emit("mode_limit", &w.0, panic.into(), b"");
    }
}
