use crate::*;
use exact_kernel_style::{Dimension, Env, style::ViewportUnit};
use exact_plan::{RegionKind, StrId, Value};
use exact_plan_analysis::viewport::Viewport;
use std::sync::atomic::{AtomicUsize, Ordering};
type Writer = fn(&[u8], &mut [u8]) -> Result<i64, cli_k::LaserError>;
include!("writers.rs");
static ROUND: AtomicUsize = AtomicUsize::new(0);
static GENERATE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn number(bytes: &[u8], offset: usize) -> f64 {
    f64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap())
}
fn agrees(kind: &str, a: &[u8], b: &[u8]) -> bool {
    if a == b {
        return true;
    }
    if a.len() != b.len() {
        return false;
    }
    // Present, record with one numeric field. Converting a signaling
    // font NaN to f64 may canonicalize its payload. Keep every tag exact.
    if kind == "facts" && a.len() == 15 && a[..7] == [1, 7, 1, 0, 0, 0, 0] && a[..7] == b[..7] {
        return number(a, 7).is_nan() && number(b, 7).is_nan();
    }
    if kind == "facts" && a.len()==16 && a[..8]==[1,7,1,0,0,0,5,0] && a[..8]==b[..8] {
        return number(a,8).is_nan() && number(b,8).is_nan();
    }
    if kind == "measure" && a[..36] == b[..36] {
        return number(a, 36).is_nan() && number(b, 36).is_nan();
    }
    if kind == "dimension" && a[..4] == b[..4] {
        if a[0] == 7 {
            return [4, 12].into_iter().all(|i| {
                a[i..i + 8] == b[i..i + 8] || (number(a, i).is_nan() && number(b, i).is_nan())
            });
        }
        let v = |s: &[u8]| f32::from_le_bytes(s[4..8].try_into().unwrap());
        return matches!(a[0], 4 | 5) && a[8..] == b[8..] && v(a).is_nan() && v(b).is_nan();
    }
    false
}
pub fn compare(kind: &str, s: &[u8], expected: &[u8]) -> bool {
    if !GENERATE.load(Ordering::Relaxed) {
        return false;
    }
    let (index, f) = writer(kind);
    let mut dst = vec![0xa5; expected.len() + 1];
    let n = expected.len();
    let observe = cli_k::OBSERVE.load(Ordering::Relaxed);
    if observe {
        *cli_k::RUST.lock().unwrap() = expected.to_vec();
    }
    let result = f(s, &mut dst[..n]);
    if observe {
        let raw = cli_k::RAW.lock().unwrap().take();
        assert_eq!(raw, Some((index, n as i64, dst[..n].to_vec())), "entry={kind} case=raw");
    }
    if !matches!(result,Ok(k) if k==n as i64)
        || dst[n] != 0xa5
        || !agrees(kind, &dst[..n], expected)
    {
        panic!(
            "entry={kind} case={} input={} wanted={} returned={result:?} bytes={}",
            ROUND.load(Ordering::Relaxed),
            hex(s),
            hex(expected),
            hex(&dst)
        );
    }
    COUNTS[index].fetch_add(1, Ordering::Relaxed);
    true
}
fn decode(s: &str) -> Vec<u8> {
    if s == "-" {
        return vec![];
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}
pub fn skip(path: &str, which: usize) {
    let cap = u32::MAX as usize;
    assert_eq!(cli_k::grow(cap/2), cap-1);
    assert_eq!(cli_k::grow(cap/2+1), cap);
    assert_eq!(cli_k::grow(cap-1), cap);
    cli_k::OBSERVE.store(true, Ordering::Relaxed);
    cli_k::SKIP.store(which, Ordering::Relaxed);
    GENERATE.store(true, Ordering::Relaxed);
    for line in std::fs::read_to_string(path).unwrap().lines() {
        let mut fields = line.split('\t');
        let kind = fields.next().unwrap();
        let data = decode(fields.next().unwrap());
        let answer = decode(fields.next().unwrap());
        compare(kind, &data, &answer);
    }
    print_counts(1);
}
fn next(seed: &mut u32) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    *seed
}
fn part(seed: u32, depth: u32) -> Value {
    let x = seed.rotate_left(11).wrapping_add(78139);
    match seed % 10 {
        0 => Value::Bool(x & 64 != 0),
        1 => Value::str(
            [
                "",
                "\0",
                "\n\rλ",
                "👩\u{200d}💻",
                "\u{10ffff}",
                "\u{85}",
                "\u{1}",
                "\u{2028}",
            ][(x % 8) as usize],
        ),
        2 => Value::NONE,
        3 => Value::Unit,
        4 => Value::Number([f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.0][(x % 4) as usize]),
        5 if depth > 0 => Value::some(part(x, depth - 1)),
        6 if depth > 0 => Value::record(vec![part(x, depth - 1), part(seed ^ x, depth - 1)]),
        7 if depth > 0 => Value::list(vec![part(x, depth - 1)]),
        8 => Value::list(vec![]),
        _ => Value::Number(f64::from_bits(((x as u64) << 32) | seed as u64)),
    }
}
fn names(p: &mut Plan, names: &[&str]) -> Vec<StrId> {
    names
        .iter()
        .map(|name| {
            let id = p.strings.iter().len();
            p.strings.push(*name);
            StrId(id as u32)
        })
        .collect()
}
fn answer(x: Result<Option<Value>, BakeRunError>) -> Vec<u8> {
    use exact_data_seam::DataError;
    match x {
        Ok(None) => vec![],
        Ok(Some(v)) => [&[1][..], &v.to_bytes()].concat(),
        Err(BakeRunError::Data {
            error: DataError::BadArguments(m),
            ..
        }) => [&[2][..], m.as_bytes()].concat(),
        Err(BakeRunError::Data {
            error: DataError::Unavailable(m),
            ..
        }) => [&[3][..], m.as_bytes()].concat(),
        e => panic!("{e:?}"),
    }
}
// Keep all references in range while varying the shape's graph and
// the ordered field slices. The shape validators accept a Plan directly.
fn vary_shape(p: &mut Plan, original: &Plan, ids: &[StrId], x: u32, y: u32) {
    use exact_plan::{TypeKind, TypesId};
    p.types.clone_from(&original.types);
    p.fields.clone_from(&original.fields);
    let count = p.types.len() as u32;
    let n = p.fields.len() as u32;
    let field = &mut p.fields[(x % n) as usize];
    field.name = ids[y as usize % ids.len()];
    if x & 8 != 0 {
        field.ty = TypesId(y.rotate_left(13) % count);
    }
    let ty = &mut p.types[(y.rotate_right(11) % count) as usize];
    if x & 16 != 0 {
        ty.kind = [
            TypeKind::Record,
            TypeKind::List,
            TypeKind::String,
            TypeKind::Bool,
            TypeKind::Option,
            TypeKind::Number,
        ][x as usize % 6];
        ty.elem = (y & 4 != 0).then_some(TypesId(x.rotate_left(7) % count));
    }
    if x & 32 != 0 {
        ty.fields.start = y % (n + 1);
        ty.fields.len = x.rotate_right(5) % (n + 1 - ty.fields.start);
    }
    p.resources[0].name = ids[x as usize % ids.len()];
    p.resources[0].source = if y & 15 == 0 {
        ids[x as usize % ids.len()]
    } else {
        original.resources[0].source
    };
}

// Vary conditional targets on either side of the instruction boundary,
// local loads, nested branches, arbitrary opcodes and truncated tails.
fn action(plan: &mut Plan, base: usize, op: u8, x: u32, y: u32) {
    let mut body = Vec::with_capacity(48);
    let mut inst = |tag: u8, operand: u32| {
        body.push(tag);
        body.extend(operand.to_le_bytes());
    };
    inst(if y & 16 == 0 { 7 } else { 8 }, 0);
    if x & 2 != 0 {
        inst(29, y % 48);
    }
    inst(30 + (x & 1) as u8, x.rotate_left(8) % 40);
    if y & 32 != 0 {
        inst(31, y.rotate_left(5) % 32);
    }
    body.push(36);
    if x & 4 != 0 {
        body.extend([37, 38, 0, 0]);
    }
    if x & 8 != 0 {
        body.push(op);
        body.extend(y.to_le_bytes());
    }
    body.extend([34, 0, 0, 0, 0]);
    if x & 64 != 0 {
        body.truncate(y as usize % (body.len() + 1));
    }
    plan.code.to_mut().truncate(base);
    plan.actions[0].body = append_code(plan, &body);
    let flags = [false; 2];
    let expected = facts::resources_reading_clock(plan, &flags);
    vector(
        "clock",
        &deps::pack(plan, &flags),
        &expected.into_iter().map(u8::from).collect::<Vec<_>>(),
    );
}

pub fn run(count: usize) {
    GENERATE.store(true, Ordering::Relaxed);
    let mut seed = 0x5ae71dcb;
    let mut midi = compile(&src("  velocity: number\n"));
    let mut act = compile(
        "type Item = { token: string?, id: string }\ntype M = { activities: Item[], linked: bool }\ncomponent A\n  resource r = exactActivities() as shape M\n  view\n    text \"m\"\n",
    );
    let mut page = compile(
        "type M = { platform: string }\ncomponent A\n  resource r = exactPage() as shape M\n  view\n    text \"m\"\n",
    );
    let mut host = compile(
        "type M = { state: string }\ncomponent A\n  resource r = exactMIDI() as shape M\n  view\n    text \"m\"\n",
    );
    let mut actions = branch_plan();
    let code_len = actions.code.len();
    let fonts = ["bool","number"].map(|kind| compile(&format!(
        "type M = {{ accessibilityTextSize: {kind} }}\ncomponent A\n  resource r = exactViewport() as shape M\n  view\n    text \"m\"\n"
    )));
    let numeric = [
        ("exactTime","epochAtZero"), ("exactTime","utcOffset"),
        ("exactViewport","width"), ("exactViewport","height"),
        ("exactViewport","keyboardHeight"), ("exactViewport","devicePixelRatio"),
    ].map(|(src,field)| {
        let optional=if field=="devicePixelRatio" {"?"} else {""};
        let p=compile(&format!("type M = {{ {field}: number{optional} }}\ncomponent A\n  resource r = {src}() as shape M\n  view\n    text \"m\"\n"));
        (src,p)
    });
    let edge32=[-0.0f32,0.,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,
        f32::from_bits(1),f32::from_bits(0x80000001),f32::MAX];
    let edge64=[-0.0f64,0.,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,
        f64::from_bits(1),f64::from_bits(0x8000000000000001),f64::MAX];
    let keys = [
        "state",
        "name",
        "token",
        "id",
        "inputs",
        "outputs",
        "sent",
        "ports",
        "inputs\0",
        "data",
        "platform",
        "hidden",
        "navigationType",
        "linked",
        "activities",
        "isSecureContext",
        "timeStamp",
        "locale",
        "epochAtZero",
        "\n",
        "😀",
        "exactActivitiez",
        "activitiez",
        "idx",
        "tokem",
        "été|data",
        "exactPage",
        "kind",
        "activityState",
        "",
    ];
    let mid = names(&mut midi, &keys);
    let aid = names(&mut act, &keys);
    let original = (midi.clone(), act.clone());
    let pid = names(&mut page, &keys);
    let hid = names(&mut host, &keys);
    let sources = names(
        &mut host,
        &[
            "exactMIDI",
            "exactTime",
            "exactPage",
            "exactMIDX",
            "exactTransport",
            "exactActivities",
            "exactViewport",
            "exactDelivery",
        ],
    );
    let mut flow = compile(
        "component A\n  resource a = read() as shape number\n  derive x = a\n  resource b = moreData(x) as shape number\n  view\n    text \"m\"\n",
    );
    let mut tree = compile(SCROLL);
    let mut session = bake::BakedSession::boot(
        compile(&press("width=0 height=0")),
        NoData,
        Default::default(),
    )
    .unwrap();
    let mut publication = bake::BakedSession::boot(compile(DEFAULT_APP), NoData, Default::default()).unwrap();
    let mut memo=memo_session();
    let mut seams=memo_session();
    let mut env = Env::default();
    let mut variants = std::collections::BTreeSet::new();
    for i in 0..count {
        ROUND.store(i, Ordering::Relaxed);
        let x = next(&mut seed);
        let y = next(&mut seed);
        let j = x as usize % keys.len();
        for (p, ids) in [(&mut midi, &mid), (&mut act, &aid), (&mut page, &pid)] {
            p.strings
                .set(ids[21].0 as usize, format!("{}\u{0}{x}", keys[j]));
        }
        let set = |p: &mut Plan, ids: &[StrId]| {
            let n = p.fields.len();
            p.fields[y as usize % n].name = ids[j];
            p.resources[0].name = ids[y as usize % ids.len()];
        };
        vary_shape(&mut midi, &original.0, &mid, x, y);
        vary_shape(&mut act, &original.1, &aid, y, x);
        bake::lease_case(&mut memo,x,(i%3) as u32,part(y,3));
        bake::memo_case(&mut memo,x,y%11);
        bake::batch_case(x,y,(i%5) as u32);
        bake::turn_case(&mut seams,x,y,3+(i%10) as u32);
        bake::live_case(&mut seams,x,y,(i%11) as u32);
        bake::projection_case(&mut seams,x,y,(i%8) as u32);
        bake::catalog_case(&mut publication,&midi,x,y);
        shape("midi", &midi, midi::shape(&midi));
        shape("activities", &act, activities::shape(&act));
        set(&mut page, &pid);
        let id = page.resources[0].ty;
        let mut b = plan::pack(&page);
        b[92..96].copy_from_slice(&id.0.to_le_bytes());
        let d = match facts::page_answer(&page, id) {
            Ok(v) => [&[1][..], &v.to_bytes()].concat(),
            Err(m) => [&[3][..], m.as_bytes()].concat(),
        };
        vector("page", &b, &d);
        host.resources[0].source = sources[(x % 8) as usize];
        host.fields[0].name = hid[(y as usize) % keys.len()];
        let source = host.str(host.resources[0].source);
        let tokens = [
            "device.midi",
            " device.midi ",
            "device.midx",
            "DEVICE.MIDI",
            "other",
            "device.midi purpose.midi",
            "",
            "device.midi\0",
        ];
        let sep = [
            "\n", "\r\n", "\r", "\0", " ", "\u{85}", "\u{200a}", "\u{3000}", "\u{2028}",
            "\u{2029}", "\u{180e}", "\u{feff}", "\u{b}", "\u{c}", "\u{1c}", "\u{a0}",
        ];
        let grants = format!(
            "{}{}{}{}{}",
            tokens[(x >> 8) as usize % 8],
            sep[(y >> 5) as usize % 16],
            tokens[(y >> 9) as usize % 8],
            sep[(x >> 11) as usize % 16],
            tokens[(x >> 17) as usize % 8]
        );
        let grants = grants.as_str();
        // Deliberately cover the endpoints for each numeric parameter.
        if i<64 {
            let z=edge32[i%8];
            let w=edge32[i/8];
            for dim in [Dimension::Calc(z,w),Dimension::Percent(z),Dimension::Points(w),
                        Dimension::Viewport(ViewportUnit::Vw,z)]{
                env.viewport_width=w;
                let (s,d)=bake::layout::dimension_case(&dim,&env);
                vector("dimension",&s,&d);
            }
            bake::layout::generated_measure(z,w,i as u32);
            // One nonempty plain run at each of the two authored height tags.
            for height_tag in 1..=2 {
                bake::layout::text_case(z, w, edge32[(i+i/8)%8], 2 + 9*16*15*height_tag);
            }
            bake::generated_walk(&mut session,z.to_bits(),w.to_bits(),true);
            let a=edge64[i%8];
            let b=edge64[i/8];
            for op in 0..3{bake::settings(&mut seams,op,a,b);}
            bake::projection_case(&mut seams,z.to_bits(),w.to_bits(),6);
            let mut view=Viewport::sized(a,b);
            view.device_pixel_ratio=Some(a);
            view.keyboard_height=b;
            for (src,p) in numeric.iter().map(|(src,p)|(*src,p))
                .chain(fonts.iter().map(|p|("exactViewport",p))){
                let loan=host_pack::pack(p,0,0,view,a,b,z,"fr","");
                let got=answer(facts::host_fact_answer(p,0,src,&[],view,a,b,z,"fr",""));
                vector("facts",&loan,&got);
            }
        }
        let font = f32::from_bits(x);
        let vp = Viewport::sized((y % 4096) as f64, (x % 8192) as f64);
        let fp = &fonts[(y & 1) as usize];
        let f = host_pack::pack(fp, 0, 0, vp, 0., 0., font, "fr", "");
        let expected = answer(facts::host_fact_answer(
            fp,
            0,
            "exactViewport",
            &[],
            vp,
            0.,
            0.,
            font,
            "fr",
            "",
        ));
        vector("facts", &f, &expected);
        let a = &[Value::Unit][..usize::from(x & 16 != 0)];
        let ctx = host_pack::pack(
            &host,
            0,
            a.len() as u32,
            vp,
            x as f64,
            -8.,
            font,
            "fr",
            grants,
        );
        let d = answer(facts::host_fact_answer(
            &host, 0, source, a, vp, x as f64, -8., font, "fr", grants,
        ));
        vector("facts", &ctx, &d);
        let mut values = vec![part(x, i as u32 % 8), part(y, 3)];
        if i % 29 == 0 {
            values.reverse();
        }
        let ans = match bake::probe_finite(&values) {
            Ok(()) => String::new(),
            Err(bake::BakeRunError::Data {
                error: exact_data_seam::DataError::BadArguments(m),
                ..
            }) => m,
            e => panic!("{e:?}"),
        };
        vector("finite", &Value::list(values).to_bytes(), ans.as_bytes());
        let arg = flow.resources[1].args.start as usize;
        let expr = flow.args[arg].expr;
        let off = expr.offset as usize;
        let bytes = flow.code.to_mut();
        let op = i as u8;
        variants.insert(op);
        action(&mut actions, code_len, op, x, y);
        bytes[off] = op;
        bytes[off + 1..off + 5]
            .copy_from_slice(&(if x & 1 == 0 { x % 3 } else { x }).to_le_bytes());
        let flags = [x & 4 != 0, y & 1 != 0];
        let b = deps::pack(&flow, &flags);
        let clock = facts::resources_reading_clock(&flow, &flags);
        vector(
            "clock",
            &b,
            &clock.into_iter().map(u8::from).collect::<Vec<_>>(),
        );
        let store: Vec<_> = (0..flow.resources.len())
            .map(|r| u8::from(resource_reads_store_dep(&flow, r, &flags)))
            .collect();
        vector("store", &b, &store);
        let ready: Vec<_> = flow
            .resources
            .iter()
            .map(|r| u8::from(resource_deps_ready(&flow, r, &flags)))
            .collect();
        vector("ready", &b, &ready);
        settle(&flow);
        computed_case(x, y);
        bake::layout::leaf_case(x as u8, y as u8);
        bake::slot_case(y % 6, x, (y >> 7) % 12);
        let kind = [RegionKind::When, RegionKind::Match, RegionKind::Each][i % 3];
        let subject = match y % 6 {
            0 => Value::Bool(false),
            1 => Value::Bool(true),
            2 => Value::NONE,
            3 => Value::some(Value::Unit),
            4 => Value::list(vec![Value::Unit; (x % 38) as usize]),
            _ => Value::Unit,
        };
        let (s, d) = frames::case(kind, x >> 1, y % 3, subject, x & 4 != 0);
        vector("frames", &s, &d);
        let (s, d) = bake::scope_case(&session, x, y % 9, (i % 7) as u32, (x >> 8) % 10);
        vector("scope", &s, &d);
        for (k, node) in tree.nodes.to_mut().iter_mut().enumerate() {
            node.order = x.rotate_left(k as u32) % ((y % 12) + 1);
        }
        vector(
            "tree",
            &tree_loan::pack(&tree),
            &bake::probe_tree(&tree, &session),
        );
        let z = f32::from_bits(x);
        let w = f32::from_bits(y);
        env.viewport_width = w;
        let dim = match i % 5 {
            0 => Dimension::Calc(z, w),
            1 => Dimension::Percent(z),
            2 => Dimension::Points(z),
            3 => Dimension::Viewport(ViewportUnit::Vw, z),
            _ => Dimension::Percent((x as i32 % 10000) as f32 / 100.0),
        };
        let (s, d) = bake::layout::dimension_case(&dim, &env);
        vector("dimension", &s, &d);
        bake::layout::generated_measure(z, w, i as u32);
        bake::layout::text_case(z, w, f32::from_bits(x.rotate_left(9)), y);
        bake::layout::fragment_case(x,y,i as u32);
        bake::resource_case(
            &mut session,
            x & 15,
            (i % 12) as u8,
            "bad",
            &format!("{x}"),
            keys[j],
        );
        bake::generated_walk(&mut session, x, y, false);
    }
    println!("generated seed 0x5ae71dcb opcodes {}", variants.len());
    print_counts(count);
}
