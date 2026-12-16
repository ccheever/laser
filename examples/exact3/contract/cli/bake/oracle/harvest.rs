use contract::BakeError;
use exact_plan::Plan;

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut buf = String::new();
    for x in bytes {
        write!(buf, "{x:02x}").unwrap();
    }
    buf
}

fn vector(kind: &str, data: &[u8], answer: &[u8]) {
    if generate::compare(kind, data, answer) {
        return;
    }
    let output = if answer.is_empty() {
        "-".to_owned()
    } else {
        hex(answer)
    };
    println!("{kind}\t{}\t{output}", hex(data));
}

fn shape(kind: &str, p: &Plan, verdict: Result<(), BakeError>) {
    let answer = match verdict {
        Ok(()) => String::new(),
        Err(BakeError::Lint {
            site: None,
            id,
            message,
        }) => format!("{id}\0{message}"),
        err => panic!("{err:?}"),
    };
    vector(kind, &plan::pack(p), answer.as_bytes());
}

fn compile(s: &str) -> Plan {
    contract::compile(s).unwrap_or_else(|e| panic!("{s}: {e}"))
}

fn midi_cases() {
    // src is extracted from sent_messages_answer_their_own_fields_only.
    for extra in ["", "  velocity: number\n"] {
        let p = compile(&src(extra));
        shape("midi", &p, midi::shape(&p));
    }
    let mut seed = 0x7d45_u32;
    for name in ["inputs", "outputs", "sent", "state"] {
        for ty in ["number", "string[]", "Item[]"] {
            for member in [
                "id: string, name: string, manufacturer: string, state: string",
                "output: string, data: number[], timeStamp: number",
                "bad: bool, later: string",
            ] {
                let code = format!(
                    "type Item = {{ {member} }}\ntype M = {{ {name}: {ty} }}\ncomponent A\n  resource port = exactMIDI() as shape M\n  view\n    text \"m\"\n"
                );
                let p = compile(&code);
                shape("midi", &p, midi::shape(&p));
                if ty == "Item[]" && name != "state" {
                    let mut q = p.clone();
                    let t = q.resources[0].ty;
                    let f = q.type_(t).fields.iter().next().unwrap();
                    let id = q.field(f).ty;
                    q.types[id.0 as usize].elem = None;
                    shape("midi", &q, midi::shape(&q));
                }
            }
        }
        for _ in 0..4 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let p = compile(&src(&format!("  data{seed}: number\n")));
            shape("midi", &p, midi::shape(&p));
        }
    }
    let unrelated = compile(&src("  velocity: number\n").replace("exactMIDI()", "read()"));
    shape("midi", &unrelated, midi::shape(&unrelated));
    let opt = compile(
        &src("")
            .replace("sent: Message[]", "sent: Message?")
            .replace("m.sent.length", "m.state"),
    );
    shape("midi", &opt, midi::shape(&opt));
    for s in [RELEASE, REFRESH, "component A\n  view\n    text \"none\"\n"] {
        let p = compile(s);
        shape("midi", &p, midi::shape(&p));
    }
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args.len() > 1 {
        match args[1].as_str() {
            "scale" => lint_scale(),
            "generate" => generate::run(args[2].parse().unwrap()),
            "skip" => generate::skip(&args[2], args[3].parse().unwrap()),
            "space" => {
                for i in 0..=0x10ffffu32 {
                    if char::from_u32(i).is_some_and(char::is_whitespace) {
                        println!("{i}");
                    }
                }
            }
            _ => panic!("invalid check mode"),
        }
        return;
    }
    midi_cases();
    for i in 0..128 { computed_case(i, 0xabcdef12 ^ i); }
    frames::cases();
    for tag in [0, 1, 2, 3, 5, 7, 10, 11, 12] {
        for flags in 0..16 {
            bake::layout::leaf_case(tag, flags);
        }
    }
    for key in [0, 1, 2, 3, 7] {
        for seed in [0, 1, 0xdeadbeef, 0x20000011, 0xaaaaaaaa, 0x11111111] {
            for n in [0, 1, 4, 9] {
                bake::slot_case(key, seed, n);
            }
        }
    }
    scope_cases();
    resource_cases();
    bake::layout::probe_dimension();
    activity_cases();
    flow_cases();
    flow_edges();
    branch_cases();
    fact_cases();
    lint_cases();
    tree_cases();
    bake::probe_measure();
    bake::layout::probe_text();
    settle_cases();
    let mut seams=memo_session();
    for x in [4,19,64,124] { for op in 0..3 { bake::live_case(&mut seams,x,x%3,op); } }
    let edge=[-0.,0.,1.,-1.,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(1),f64::from_bits(0x8000000000000001),f64::MAX,17.25];
    for (i,&a) in edge.iter().enumerate(){
        for op in 0..3{bake::settings(&mut seams,op,a,edge[(i+4)%edge.len()]);}
    }
    for i in 0..12u32{
        let x=i.wrapping_mul(1234567891);
        let y=17*i+2;
        for op in 3..13 {bake::turn_case(&mut seams,x,y,op);}
        for op in 0..11 {bake::live_case(&mut seams,x,y,op);}
        for case in 0..5 {bake::batch_case(x,y,case);}
        for op in 0..8 {bake::projection_case(&mut seams,x,y,op);}
    }
    for ok in [false,true] { bake::publish_case(&mut seams,ok); }
    let clock_plan=compile("type Time = { epochAtZero: number }\ncomponent App:\n  resource time = exactTime() as shape Time\n  derive epoch = time.epochAtZero\n  view:\n    text \"time\"\n");
    bake::refresh_case(bake::BakedSession::boot(clock_plan,NoData,Default::default()).unwrap());
    let mut memo=memo_session();
    for x in [0,1,2,6,7,0xdeadbeef,0x2468ace,0x77777777] {
        for op in 0..3 {
            bake::lease_case(&mut memo,x,op,exact_plan::Value::Number(f64::from_bits(x as u64)));
            bake::lease_case(&mut memo,x,op,exact_plan::Value::some(exact_plan::Value::list(vec![exact_plan::Value::str("a\0é"),exact_plan::Value::Number(f64::NEG_INFINITY)])));
        }
        for turns in 0..9 {bake::memo_case(&mut memo,x,turns);}
    }
    for bits in 0..8 {
        for (x,y) in [(0,1),(u32::MAX,0x80000000),(0x7fffffff,65),(1024,32768),(17,0xfffffff0)]{
            bake::layout::fragment_case(x,y,bits);
        }
    }
    let mut r = bake::BakedSession::boot(compile(DEFAULT_APP),NoData,Default::default()).unwrap();
    let mut p=branch_plan();
    for q in 0..9 {
        for bits in [0,1,2,4,8,15,0x56,0xaa,0xff] {
            bake::catalog_case(&mut r,&p,bits,q);
        }
    }
    p.resources[1].name=p.resources[0].name;
    bake::catalog_case(&mut r,&p,0x91,4);
    for q in 0..3 { bake::catalog_case(&mut r,&compile(&press("width=0 height=0")),0,q); }
}

fn activity_cases() {
    for member in [
        "id: string, kind: string, state: string, activityState: string, token: string?",
        "other: string?",
        "kind: string",
        "id: bool",
        "token: string",
        "token: number?",
        "other: number",
        "state: string, other: string",
    ] {
        for fields in [
            "activities: Item[], linked: bool",
            "activities: string[]",
            "activities: string",
            "linked: string, activities: Item[]",
            "frequentPushesEnabled: bool",
        ] {
            let code = format!(
                "type Item = {{ {member} }}\ntype M = {{ {fields} }}\ncomponent A\n  resource live = exactActivities() as shape M\n  view\n    text \"m\"\n"
            );
            let mut p = compile(&code);
            shape("activities", &p, activities::shape(&p));
            for ty in &mut p.types {
                if ty.kind == exact_plan::TypeKind::Option {
                    ty.elem = None;
                }
            }
            if member.contains('?') {
                shape("activities", &p, activities::shape(&p));
            }
        }
    }
    for s in [RELEASE, REFRESH] {
        let p = compile(s);
        shape("activities", &p, activities::shape(&p));
    }
}

fn flow_cases() {
    let mut cases = vec![
        RELEASE.to_owned(),
        REFRESH.to_owned(),
        PAGE.replace("{next}", "some(page)")
            .replace("{gate}", "time.seed > 0"),
        PAGE.replace("{next}", "some(time.seed.toString())")
            .replace("{gate}", "true"),
        DEMAND.to_owned(),
        DEMAND.replace("more feed", "retry feed"),
    ];
    for body in [
        "count = a",
        "if a > 0:\n      count = 1",
        "if a > 0:\n      count = 1\n    else:\n      count = 2",
        "if a > 0:\n      count = 1\n    count = 2",
    ] {
        cases.push(format!("type Time = {{ epochAtZero: number, seed: number, utcOffset: number }}\ncomponent App:\n  state count = 0\n  resource time = exactTime() as shape Time\n  derive a = time.seed\n  resource feed = read(count) as shape number\n  action advance:\n    {body}\n  view:\n    text \"feed\"\n"));
    }
    for case in cases {
        let p = compile(&case);
        settle(&p);
        for flags in [vec![], vec![true, false, false], vec![false, true, true]] {
            let b = deps::pack(&p, &flags);
            let clock = facts::resources_reading_clock(&p, &flags);
            let store: Vec<_> = (0..p.resources.len())
                .map(|i| resource_reads_store_dep(&p, i, &flags))
                .collect();
            let ready: Vec<_> = p
                .resources
                .iter()
                .map(|r| resource_deps_ready(&p, r, &flags))
                .collect();
            for (name, result) in [("clock", clock), ("store", store), ("ready", ready)] {
                vector(
                    name,
                    &b,
                    &result.into_iter().map(u8::from).collect::<Vec<_>>(),
                );
            }
        }
    }
}

fn fact_case(source: &str, fields: &str, params: &str) {
    use exact_data_seam::DataError;
    use exact_plan::{TypeKind, Value};
    use exact_plan_analysis::viewport::Viewport;
    let code = format!(
        "type Item = {{ text: string }}\ntype M = {{ {fields} }}\ncomponent A\n  resource r = {source}({params}) as shape M\n  view\n    text \"m\"\n"
    );
    let mut p = contract::compile(&code).unwrap_or_else(|_| {
        let mut p = compile(&code.replace(source, "queryFacts"));
        let id = p.strings.iter().len();
        p.strings.push(source);
        p.resources[0].source = exact_plan::StrId(id as u32);
        p
    });
    let id = p.resources[0].ty;
    let fonts = [
        20.999998f32,
        21.,
        21.000002,
        -0.,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::MAX,
        f32::NAN,
    ];
    let steps = if source == "exactMIDI" { 8 } else { 4 };
    let extra = if source == "exactViewport" && fields.contains("accessibilityTextSize") {
        fonts.len()
    } else {
        0
    };
    for trial in 0..steps + extra {
        let step = if trial < steps { trial } else { 0 };
        let grants = [
            "",
            "device.midi purpose.midi",
            "other\n\u{2000}\u{200a}\u{2003}\u{85}\u{a0}\u{1680}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000} device.midi\r\n",
            "device.midi",
            "device.midi",
            "longerword!\nshort",
            "x\rdevice.midi",
            "x\ndevice.midi",
        ][step];
        let mut vp = Viewport::sized(321., 654.);
        vp.device_pixel_ratio = Some(2.);
        let font = if trial >= steps {
            fonts[trial - steps]
        } else if step == 0 {
            20.
        } else {
            21.
        };
        let args = if step == 1 { vec![Value::Unit] } else { vec![] };
        p.types[id.0 as usize].kind = if step == 3 {
            TypeKind::List
        } else {
            TypeKind::Record
        };
        if step == 2 && source == "exactPage" && fields.starts_with("platform") {
            let field = p.type_(id).fields.iter().next().unwrap();
            let text = p.field(field).ty;
            p.types[text.0 as usize].fields = p.type_(id).fields;
        }
        let input = host_pack::pack(
            &p,
            0,
            args.len() as u32,
            vp,
            1234.5,
            -8.,
            font,
            "fr-CA",
            grants,
        );
        let got =
            facts::host_fact_answer(&p, 0, source, &args, vp, 1234.5, -8., font, "fr-CA", grants);
        let mut answer = Vec::new();
        match got {
            Ok(None) => {}
            Ok(Some(v)) => {
                answer.push(1);
                answer.extend(v.to_bytes());
            }
            Err(BakeRunError::Data { resource, error }) => {
                assert_eq!(resource, "r");
                let (tag, msg) = match error {
                    DataError::BadArguments(m) => (2, m),
                    DataError::Unavailable(m) => (3, m),
                    e => panic!("{e:?}"),
                };
                answer.push(tag);
                answer.extend(msg.as_bytes());
            }
            e => panic!("{e:?}"),
        }
        vector("facts", &input, &answer);
        if source == "exactPage" {
            let mut input = plan::pack(&p);
            input[92..96].copy_from_slice(&id.0.to_le_bytes());
            let bytes = match facts::page_answer(&p, id) {
                Ok(v) => [&[1][..], &v.to_bytes()].concat(),
                Err(m) => [&[3][..], m.as_bytes()].concat(),
            };
            vector("page", &input, &bytes);
        }
    }
}

fn fact_cases() {
    for (source, fields) in [
        (
            "exactTime",
            "epochAtZero: number, utcOffset: number, locale: string, formatLocale: string, resolvedLocale: string, timeZone: string, seed: number",
        ),
        (
            "exactViewport",
            "width: number, height: number, devicePixelRatio: number?, safeAreaTop: number, safeAreaRight: number, safeAreaBottom: number, safeAreaLeft: number, segments: Item[], keyboardHeight: number, gpuTier: string, accessibilityTextSize: number",
        ),
        (
            "exactViewport",
            "prefersReducedMotion: bool, prefersReducedTransparency: bool, prefersContrast: string, prefersColorScheme: string, colorGamut: string, dynamicRange: string, displayMode: string, devicePosture: string, horizontalViewportSegments: number, verticalViewportSegments: number, pointer: string, hover: string, accessibilityTextSize: bool, update: string",
        ),
        (
            "exactDelivery",
            "stream: string, seq: number, embeddedSeq: number, staged: bool, sunset: string, interpreted: string[], compatibilityId: string, version: string, buildNumber: string",
        ),
        (
            "exactPage",
            "platform: string, visibilityState: string, frozen: bool, onLine: bool, canShare: bool, canShareFiles: bool, canSharePictures: bool, canOpenFiles: bool, hasFocus: bool, navigationType: string, persisted: bool, restores: number, iframePartition: bool, name: string",
        ),
        ("exactPage", "restores: bool"),
        ("exactPage", "name: bool"),
        ("exactPage", "frozen: number"),
        (
            "exactActivities",
            "activities: Item[], frequentPushesEnabled: bool, linked: bool",
        ),
        (
            "exactMIDI",
            "state: string, inputs: Item[], outputs: Item[], sent: Item[]",
        ),
        (
            "exactTransport",
            "state: string, reason: string, clock: string, bpm: number, anchorAt: number, anchorBeat: number",
        ),
        ("regular", "x: bool"),
    ] {
        fact_case(source, fields, "");
        fact_case(source, "unknownField: bool", "");
    }
    for params in ["\"scene\"", ""] {
        fact_case(
            "exactSurface",
            "item: Item, enabled: bool, count: number, levels: number[], data: string?",
            params,
        );
        fact_case(
            "exactCanvasPerformance",
            "fps: number?, idle: bool?, quality: string?",
            params,
        );
        fact_case("exactCanvasPerformance", "fps: number", params);
        fact_case("exactCanvasPerformance", "bad: bool", params);
    }
}

fn append_code(p: &mut Plan, bytes: &[u8]) -> Code {
    let c = Code {
        offset: p.code.len() as u32,
        len: bytes.len() as u32,
    };
    p.code.to_mut().extend_from_slice(bytes);
    c
}

fn flow_edges() {
    let base = compile(
        "type Time = { seed: number }\ncomponent App:\n  state count = 0\n  resource time = exactTime() as shape Time\n  derive a = time.seed\n  derive b = a + 1\n  resource feed = read(count) as shape number\n  resource other = read(count) as shape number\n  action advance:\n    count = b\n  view:\n    text \"feed\"\n",
    );
    fn emit(p: &Plan) {
        let flags = [true, false, false];
        let input = deps::pack(p, &flags);
        let got = facts::resources_reading_clock(p, &flags);
        vector(
            "clock",
            &input,
            &got.into_iter().map(u8::from).collect::<Vec<_>>(),
        );
    }
    let mut p = base.clone();
    p.derives.clear();
    let r = p.resources[1].args.start as usize;
    for body in [
        vec![8, 0, 0, 0, 0, 37, 38, 0, 0, 34, 0, 0, 0, 0],
        vec![8, 0, 0, 0, 0, 37, 34, 0, 0, 0, 0],
        vec![
            8, 0, 0, 0, 0, 30, 16, 0, 0, 0, 36, 29, 21, 0, 0, 0, 34, 0, 0, 0, 0, 40,
        ],
        vec![8, 0, 0, 0, 0, 31, 11, 0, 0, 0, 36, 34, 0, 0, 0, 0],
        vec![8, 0, 0, 0, 0, 35, 0, 0, 0, 0, 0, 0, 34, 0, 0, 0, 0],
        vec![
            8, 0, 0, 0, 0, 41, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 34, 0, 0, 0, 0,
        ],
        vec![8, 0, 0, 0, 0, 34, 1, 0, 0, 0],
    ] {
        p.actions[0].body = append_code(&mut p, &body);
        emit(&p);
    }
    p.actions.clear();
    for op in [8, 43, 45, 50, 53, 56, 57, 58, 59, 60, 61, 250] {
        p.args[r].expr = append_code(&mut p, &[op, 0, 0, 0, 0, 40]);
        emit(&p);
    }
    for body in [vec![8, 0], vec![7, 0, 0, 0, 0], vec![]] {
        p.args[r].expr = append_code(&mut p, &body);
        emit(&p);
    }
    p.args[r].expr = append_code(&mut p, &[8, 2, 0, 0, 0]);
    let other = p.resources[2].args.start as usize;
    p.args[other].expr = append_code(&mut p, &[8, 0, 0, 0, 0]);
    p.resources[2].gate = p.resources[2].args;
    p.resources[2].args.len = 0;
    emit(&p);
    p.resources[2].args.len = 1;
    p.slots[0].init = append_code(&mut p, &[8, 2, 0, 0, 0]);
    p.args[r].expr = append_code(&mut p, &[6, 0, 0, 0, 0]);
    emit(&p);
    let mut q = base;
    let mut a = q.clone();
    a.derives[0].body = append_code(&mut a, &[6, 0, 0, 0, 0]);
    a.derives[1].body = append_code(&mut a, &[]);
    a.args[r].expr = append_code(&mut a, &[7, 0, 0, 0, 0]);
    for id in [0, 1] {
        a.actions[0].body = append_code(&mut a, &[8, 0, 0, 0, 0, 34, id, 0, 0, 0]);
        emit(&a);
    }
    q.actions.clear();
    let r = q.resources[1].args.start as usize;
    q.args[r].expr = append_code(&mut q, &[7, 0, 0, 0, 0]);
    q.derives[0].body = append_code(&mut q, &[7, 1, 0, 0, 0]);
    q.derives[1].body = append_code(&mut q, &[8, 0, 0, 0, 0]);
    emit(&q);
    q.derives[1].body = append_code(&mut q, &[8, 2, 0, 0, 0]);
    q.args[other].expr = append_code(&mut q, &[8, 0, 0, 0, 0]);
    emit(&q);
    let empty = Plan::default();
    vector("clock", &deps::pack(&empty, &[]), &[]);
}

struct NoData;
impl exact_data_seam::DataSource for NoData {
    fn query(
        &mut self,
        source: &str,
        _: &[exact_plan::Value],
    ) -> Result<exact_plan::Value, exact_data_seam::DataError> {
        Err(exact_data_seam::DataError::UnknownSource(source.into()))
    }
}
const LINT_VIEWPORT: (f32, f32) = (390., 844.);
fn lint_result(
    r: &bake::BakedSession,
    vp: (f32, f32),
    answered: bool,
    result: Result<(), BakeError>,
) {
    let mut answer = vec![];
    match result {
        Ok(()) => {}
        Err(BakeError::Lint { site, id, message }) => {
            answer.extend(site.map_or(!0, |x| x.0).to_le_bytes());
            answer.extend(id.as_bytes());
            answer.push(0);
            answer.extend(message.as_bytes());
        }
        e => panic!("{e:?}"),
    }
    vector("lint", &lint_loan::pack(r, vp, answered), &answer);
}

fn lint_cases() {
    let p = compile(&press("width=0 height=0"));
    let mut r = bake::BakedSession::boot(p, NoData, Default::default()).unwrap();
    for vp in [
        (-0., -0.),
        (0., 0.),
        (0.75, 0.6),
        (0.5, 0.49999997),
        (0.50000006, 0.99999994),
        (1., 1.5),
        (2.5, 3.5),
    ] {
        let got = bake_lint::lint_at(&mut r, vp, false);
        assert!(matches!(
            got,
            Err(BakeError::Lint {
                id: "bake-zero-size",
                ..
            })
        ));
        lint_result(&r, vp, false, got);
    }
    bake::lint_boundaries(&mut r);
    bake::sparse_views(&mut r);

    for s in [
        SCROLL,
        BOUNDED,
        HORIZONTAL,
        HIDDEN,
        &HIDDEN
            .replace("    column\n", "    column display=\"none\"\n")
            .replace("display=\"none\" aria-", "aria-"),
        &press("width=0 height=0"),
        &press("flex-basis=0"),
        &press("flex-grow=0"),
        &press("width=40 height=40"),
        &press("height=0").replace(" testId=\"go\"", ""),
        &press("width=0 height=0").replace(
            "aria-label=\"Go\"",
            "aria-label=\"Go\"\n        canvas width=80 height=80",
        ),
    ] {
        for answered in [false, true] {
            let p = compile(s);
            let mut runner = bake::BakedSession::boot(p, NoData, Default::default()).unwrap();
            let vp = (390.5, 843.5);
            let got = bake_lint::lint_at(&mut runner, vp, answered);
            lint_result(&runner, vp, answered, got);
            if answered && [SCROLL, BOUNDED, HORIZONTAL, HIDDEN].contains(&s) {
                bake::probe_walk(&mut runner, vp);
            }
        }
    }
}

fn tree_cases() {
    for p in [
        compile(DEFAULT_APP),
        contract::compile_at_tier(FRAMED_APP, contract::ComponentTier::Frames).unwrap(),
        compile(SCROLL),
        compile(RELEASE),
        compile(REFRESH),
        compile(PERCENT),
        compile(DEMAND),
    ] {
        let session = bake::BakedSession::boot(
            compile("component A\n  view\n    text \"root\"\n"),
            NoData,
            Default::default(),
        )
        .unwrap();
        let mut varied = p;
        for i in 0..3 {
            if i == 1 {
                for n in varied.nodes.to_mut() {
                    n.order = 0;
                }
                for r in &mut varied.regions {
                    r.order = 0;
                }
            }
            if i == 2 {
                let mut seed = 125u32;
                for n in varied.nodes.to_mut() {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    n.order = seed % 9;
                }
                if let Some(first) = varied.regions.first().cloned() {
                    varied.regions.push(first);
                }
            }
            vector(
                "tree",
                &tree_loan::pack(&varied),
                &bake::probe_tree(&varied, &session),
            );
        }
    }
}

fn settle(p: &Plan) {
    let n = p.resources.len();
    let each: Vec<_> = p.resources.iter().map(|r| r.each.len != 0).collect();
    let mut settled = vec![false; n];
    let mut trace = vec![];
    let mut pair = |r: usize, i: usize| {
        trace.extend((r as u32).to_le_bytes());
        trace.extend((i as u32).to_le_bytes());
    };
    for (i, row) in p.resources.iter().enumerate() {
        if row.each.len != 0 || p.pagination(exact_plan::ResourcesId(i as u32)).is_some() {
            settled[i] = true;
            pair(0, i);
        }
    }
    for round in 0..=n + 4 {
        let mut progress = false;
        for (i, row) in p.resources.iter().enumerate() {
            if !settled[i] && resource_deps_ready(p, row, &settled) {
                settled[i] = true;
                progress = true;
                pair(round + 1, i);
            }
        }
        if !progress {
            break;
        }
    }
    vector("schedule", &deps::pack(p, &each), &trace);
    for seed in 0..=n {
        let mut flags: Vec<_> = (0..n).map(|i| i == seed).collect();
        let data = deps::pack(p, &flags);
        loop {
            let mut changed = false;
            for i in 0..n {
                if !flags[i] && resource_reads_store_dep(p, i, &flags) {
                    flags[i] = true;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        vector(
            "closure",
            &data,
            &flags.into_iter().map(u8::from).collect::<Vec<_>>(),
        );
    }
}

fn settle_cases() {
    use exact_plan::Value;
    let mut p = compile(
        "component A\n  resource a = read() as shape number\n  derive x = a\n  resource b = moreData(x) as shape number\n  resource c = third(b) as shape number\n  view\n    text \"m\"\n",
    );
    settle(&p);
    // Row 1 waits for row 2, which waits for row 0. Both readiness
    // and provenance must revisit the earlier row after marking row 2.
    let mut chain = p.clone();
    for (row, dep) in [(1, 2), (2, 0)] {
        let i = chain.resources[row].args.start as usize;
        chain.args[i].expr = append_code(&mut chain, &[8, dep, 0, 0, 0]);
    }
    settle(&chain);
    p.resources.reverse();
    settle(&p);
    p.resources[0].each.len = 1;
    settle(&p);
    for x in [
        Value::Bool(true),
        Value::Number(f64::MAX),
        Value::Number(f64::NAN),
        Value::Number(f64::INFINITY),
        Value::Number(f64::NEG_INFINITY),
    ] {
        for position in [0, 1, 11] {
            let mut args = vec![Value::Unit; position];
            args.push(Value::record(vec![
                Value::str("©"),
                Value::Option(None),
                Value::some(Value::list(vec![Value::Bool(false), x.clone()])),
            ]));
            args.push(Value::Number(12.));
            let message = match bake::probe_finite(&args) {
                Ok(()) => String::new(),
                Err(bake::BakeRunError::Data {
                    error: exact_data_seam::DataError::BadArguments(m),
                    ..
                }) => m,
                err => panic!("{err:?}"),
            };
            vector("finite", &Value::list(args).to_bytes(), message.as_bytes());
        }
    }
}

fn scope_cases() {
    let session =
        bake::BakedSession::boot(compile(DEFAULT_APP), NoData, Default::default()).unwrap();
    for op in 0..7 {
        for n in [0, 1, 6, 9] {
            for key in [0, 1, 2, 3, 7, 9] {
                let (s, d) = bake::scope_case(&session, 19, n, op, key);
                vector("scope", &s, &d);
            }
        }
    }
}

fn resource_cases() {
    let mut session =
        bake::BakedSession::boot(compile(DEFAULT_APP), NoData, Default::default()).unwrap();
    for op in 0..12 {
        for flags in [0, 1, 2, 4, 8, 15, 16] {
            bake::resource_case(&mut session, flags, op, "data", "\0\n世界", "refused");
        }
    }
}

fn branch_plan() -> Plan {
    compile(
        "type Time = { seed: number }\ncomponent App:\n  state count = 0\n  resource time = exactTime() as shape Time\n  derive a = time.seed\n  resource feed = read(count) as shape number\n  action advance:\n    count = a\n  view:\n    text \"feed\"\n",
    )
}

fn branch_cases() {
    fn emit(body: &[u8]) {
        let mut p = branch_plan();
        p.actions[0].body = append_code(&mut p, body);
        let flags = [false; 2];
        let got = facts::resources_reading_clock(&p, &flags);
        vector(
            "clock",
            &deps::pack(&p, &flags),
            &got.into_iter().map(u8::from).collect::<Vec<_>>(),
        );
    }
    // LoadDerive, Jump, conditional, Pop, StoreSlot. Include rejected
    // branch targets because this pass also runs on unvalidated inputs.
    for op in [30, 31] {
        for target in [0, 9, 10, 11, 15, 16, 17, 21] {
            emit(&[
                7, 0, 0, 0, 0, 29, 40, 0, 0, 0, op, target, 0, 0, 0, 36, 34, 0, 0, 0, 0,
            ]);
        }
        // A conditional ending at BindLocal and one ending immediately
        // after it differ even when Pop has reset the current statement.
        for target in [10, 11, 12, 15] {
            emit(&[
                7, 0, 0, 0, 0, op, target, 0, 0, 0, 36, 37, 38, 0, 0, 34, 0, 0, 0, 0,
            ]);
        }
    }
}

fn memo_session()->bake::BakedSession{
    let p=compile("component A\n  state count = 0\n  derive first = count\n  derive second = count\n  view\n    text \"m\"\n");
    bake::BakedSession::boot(p,NoData,Default::default()).unwrap()
}

// Measure the two public calls independently on the same hidden subtree.
// Rust includes layout. The K writer takes the resulting frame loan.
fn lint_scale() {
    use std::{hint::black_box, time::Instant};
    let vp = (390., 844.);
    for n in [1000, 4000, 16000, 32000] {
        let mut source = String::from("component A\n  state n = 0\n  action go\n    n = 1\n  view\n    column display=\"none\"\n");
        source.push_str(&"      button \"B\" press=go width=0 height=0\n".repeat(n));
        let mut session = bake::BakedSession::boot(compile(&source), NoData, Default::default()).unwrap();
        bake_lint::lint_at(&mut session, vp, true).unwrap();
        let input = lint_loan::pack(&session, vp, true);
        let rows = u32::from_le_bytes(input[12..16].try_into().unwrap()) as usize;
        assert!(rows > n);
        let mut out = [0; 256];
        let mut rust = [0; 5];
        let mut k = [0; 5];
        for i in 0..rust.len() {
            let at = Instant::now();
            bake_lint::lint_at(black_box(&mut session), vp, true).unwrap();
            rust[i] = at.elapsed().as_nanos();
            let at = Instant::now();
            assert_eq!(cli_k::cli_lint_at(black_box(&input), &mut out).unwrap(), 0);
            k[i] = at.elapsed().as_nanos();
        }
        rust.sort_unstable();
        k.sort_unstable();
        println!("{n} {rows} {} {}", rust[2], k[2]);
    }
}
