use exact_apple_session::{accessibility::*, links::*};
use std::{ffi::c_void, ptr};
use exact_apple_session::{identifiers::*, exact_revision_header, exact_revision_rows, exact_revision_release};
use exact_plan::*;
use serde_json::json;
mod columns { include!("columns.inc"); }
mod fixture { use exact_scene::*; include!("fixture.inc"); }
include!("../link_table.rs");

macro_rules! emit {
    ($($element:expr),+ $(,)?) => { println!("{}", json!([$($element),+])); };
}

fn flags(r: &Registry) -> u32 {
    let mut value = 0;
    for (i, on) in [r.open_at_creation, r.accessible, r.requests, r.account_requests,
        r.lists, r.list_seek, r.router, r.transport].into_iter().enumerate() {
        value |= u32::from(on) << i;
    }
    #[cfg(target_vendor = "apple")]
    if r.settings.is_some() { value |= 256; }
    if r.row_pairs.is_some() { value |= 512; }
    value
}

fn accessibility() {
    // The two selections and the no-selection control in tests/roles.rs,
    // plus the row-pair export, repeated selection and independent bits.
    let selectors: [unsafe extern "C" fn(*mut c_void); 3] = [
        exact_links_accessibility_walk, exact_links_accessibility_receipts,
        exact_links_accessibility_row_pairs,
    ];
    let mut seed = 0x5eedu32;
    for i in 0..12 {
        let mut r = Registry::core();
        if i > 0 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            r.open_at_creation = seed & 1 != 0;
            r.accessible = seed & 2 != 0;
            r.router = seed & 4 != 0;
            r.transport = seed & 8 != 0;
            if seed & 16 != 0 { r.select_seek(); }
            if seed & 32 != 0 { r.select_account_requests(); }
        }
        for (selector, f) in selectors.iter().enumerate() {
            let mut after = r;
            unsafe { f((&mut after as *mut Registry).cast()) };
            emit!("access", selector, flags(&r), flags(&after));
        }
    }
}

#[derive(Clone, Copy)]
struct Link(u32);
impl Link {
    fn classifies_accounts(&self) -> bool { self.0 == 2 }
    fn has_seek(&self) -> bool { self.0 == 2 }
}
struct Required {
    requests: Option<Link>, transport: Option<Link>, router: Option<Link>,
    settings: Option<Link>, lists: Option<Link>, canvas: Option<Link>,
    format: Option<Link>, geometry: Option<Link>, surface_answer: Option<Link>,
    keyframes: Option<Link>, components: Option<Link>,
}
macro_rules! catalogue {
    ($($name:ident => $field:ident [$kind:ident $(if $filter:ident)?]),*) => {
        for (i, (name, kind)) in [$( (stringify!($name), stringify!($kind)) ),*].iter().enumerate() {
            emit!("name", i, name, *kind == "core");
        }
        for n in 0..15 {
            let mut fields = [0u32; 11];
            if n < 11 { fields[n] = 1 } else { fields.fill(n as u32 - 11); }
            let link = |i: usize| (fields[i] != 0).then_some(Link(fields[i]));
            let required = Required {
                requests:link(0), transport:link(1), router:link(2), settings:link(3),
                lists:link(4), canvas:link(5), format:link(6), geometry:link(7),
                surface_answer:link(8), keyframes:link(9), components:link(10),
            };
            let selected = [$(apple_links!(@required required, $field [$kind $(if $filter)?])),*];
            let rows: Vec<_> = selected.iter().enumerate().filter_map(|(i,&yes)| yes.then_some(i)).collect();
            emit!("rows", fields, rows);
        }
    }
}

unsafe fn registry() {
    apple_links!(catalogue);
    let a = Registry::take(exact_links_create());
    let b = Registry::take(exact_links_create_deferred());
    let null = Registry::take(ptr::null_mut());
    emit!("create", flags(&a), flags(&b), flags(&null));
    for mut r in [a, b] {
        for action in [5,6,0,1,3,7,8,9,10,11,12,5,0,6,4] {
            let before = flags(&r);
            let raw = (&mut r as *mut Registry).cast();
            match action {
                0 => r.select_requests(),
                1 => r.select_account_requests(),
                3 => router::select(raw),
                4 => settings::select(raw),
                5 => lists::select(raw),
                6 => list_seek::select(raw),
                7 => canvas::select(raw),
                8 => format::select(raw),
                9 => geometry::select(raw),
                10 => surface::select(raw),
                11 => keyframes::select(raw),
                12 => components::select(raw),
                _ => unreachable!(),
            }
            emit!("select", action, before, cfg!(target_vendor="apple"), flags(&r));
        }
    }
    let mut seed = 89u32;
    let selected = exact_links_create_deferred();
    for bits in [0, 0x80000000, 0x3f7fffff, 0x3f800000, 0x3f800001, 3f32.to_bits(),
        0x7f7fffff, 0x7f800000, 0xff800000, 0x7fc00000, u32::MAX].into_iter()
        .chain((0..16).map(|_| { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); seed })) {
        exact_links_border_grid(selected, f32::from_bits(bits));
        emit!("grid", bits, (*selected.cast::<Registry>()).border_grid.is_some());
    }
    drop(Box::from_raw(selected.cast::<Registry>()));
}

fn admission() {
    // Session tests exercise the page-only table. The keyed reveal is
    // the positive fixture from contract/lower/tests/llp1245_regressions.rs.
    let page = contract::compile(include_str!("page.inc")).unwrap();
    let seek = contract::compile(r#"component App
  action go
    scrollIntoView("feed", 3)
  view
    column
      button "Go" press=go
      list id="feed" virtualized=true height=100
        for n in range(10) key=n
          text "Row" height=20
"#).unwrap();
    for plan in [&page, &seek] {
        let (p, text) = columns::project(plan);
        let mut r = Registry::core();
        r.select_requests();
        let err = r.check_session_bytes(&plan.encode()).err();
        const MASK:u128 = exact_core_link::dynamic_images(exact_core_plan::StyleColumn::Web).admitted_tables_mask();
        let raw = plan.encode();
        let mut bad = raw.to_vec();
        bad[0] ^= 1;
        for input in [&raw[..], &bad, &raw[..0], &raw[..12], &raw[..raw.len()-1]] {
            let error = r.check_session_bytes(input).err();
            let decision:u64 = match Plan::decode_admitted::<MASK>(input) {
                Ok(_) => if error.is_some() {9} else {0},
                Err(PlanError::Truncated{..}) => 1<<32,
                Err(PlanError::BadMagic) => 2<<32,
                Err(e) => panic!("unclassified fixture {e:?}"),
            };
            emit!("admit", input, MASK as u64, (MASK>>64) as u64, decision, error);
        }
        emit!("seek", flags(&r), p, text, plan.code.as_ref(), err);
        r.select_seek();
        emit!("skip", flags(&r), r.check_session_bytes(&[]).is_ok());
    }
    // Feed validated typed rows into check_origin_plan. Keep the source
    // and resource cases separate to exercise both exactTime exemptions.
    for mask in 0..16 {
        for choice in [0, 1, 2, 4, 8, 12, 15] {
            let mut p = Plan::default();
            let mut r = Registry::core();
            r.lists = choice & 1 != 0;
            r.router = choice & 2 != 0;
            if choice & 4 != 0 { r.select_requests(); }
            if choice & 8 != 0 { r.select_account_requests(); }
            let kind = if mask & 1 != 0 { 4 } else { 3 };
            let mut node = page.nodes.get(0).unwrap();
            node.node_type = kind;
            p.nodes.to_mut().push(node);
            let name = if mask & 2 == 0 { "exactTime" } else { "exactTimE" };
            p.strings.push(name);
            if mask & 4 != 0 { p.router = Some(SlotsId(0)); }
            if mask & 8 != 0 {
                let mut resource = page.resources[0].clone();
                resource.source = StrId(0);
                p.resources.push(resource);
            } else {
                p.sources.push(SourcesRow {name:StrId(0), params:Default::default(), ty:TypesId(0)});
            }
            origin(&r, &p, kind, name, true);
            if mask & 8 != 0 && choice == 4 { origin(&r, &p, kind, name, false); }
        }
    }
    for name in ["", "exactTim", "exactTime!", "λ"] {
        let mut p = Plan::default();
        p.strings.push(name);
        p.sources.push(SourcesRow {name:StrId(0),params:Default::default(),ty:TypesId(0)});
        origin(&Registry::core(), &p, 0, name, false);
    }
    let mut p = Plan::default();
    p.mutations.push(MutationsRow { name: StrId(0), slot: SlotsId(0), ty: TypesId(0),
        refreshes: Default::default(), then: None, mode: MutationMode::Newest });
    origin(&Registry::core(), &p, 5, "exactTime", false);
    p.mutations.clear();
    p.fetches.push(FetchesRow {source:SourcesId(0),method:StrId(0),url:StrId(0),origin:StrId(0),
        params:Default::default(),headers:Default::default(),body:StrId(0),document:StrId(0),pointer:StrId(0)});
    origin(&Registry::core(), &p, 0, "exactTime", false);
}

fn origin(r: &Registry, p: &Plan, kind: u8, name: &str, account: bool) {
    let mut asked = false;
    let error = r.check_origin_plan(p, || { asked = true; account }).err();
    emit!("origin", flags(r), kind, p.fetches.len(), p.mutations.len(), name,
          p.router.is_some(), p.resources.len(), account, asked, error);
}

type Updates = Vec<(u32,u32,Option<String>)>;
extern "C" fn received(ctx:*mut c_void, slot:u32, id:u32, ptr:*const u8, len:usize) {
    let name = (!ptr.is_null()).then(|| unsafe {
        std::str::from_utf8(std::slice::from_raw_parts(ptr,len)).unwrap().to_owned()
    });
    unsafe { (*ctx.cast::<Updates>()).push((slot,id,name)); }
}

unsafe fn identifiers() {
    let mut cursor = ptr::null_mut();
    let mut turn = |stamp:Option<(u64,u64)>, rows:&[(u32,u32,&str)]| {
        let mut updates = Updates::new();
        let mut since = None;
        let mut progress = vec![];
        let ctx = (&mut updates as *mut Updates).cast();
        cursor = read_test_identifiers(|prior, visit| {
            since = prior;
            for &(slot,id,name) in rows {
                visit(slot,id,name);
                progress.push(updates.len());
            }
            stamp
        },cursor,ctx,received);
        emit!("turn",since,stamp,rows,progress,updates);
    };
    turn(Some((7,1)), &[(1,7,"first")]);
    turn(Some((7,2)), &[]);
    for text in [Some("same"),Some("same"),Some(""),Some("same"),Some("same"),None] {
        let rows: Vec<_> = text.into_iter().map(|name|(2,2,name)).collect();
        turn(Some((1,1)), &rows);
    }
    turn(Some((4,5)), &[(u32::MAX,7,"Ω"), (0,0,"a"), (3,2,"bb"), (2,4,"cc")]);
    turn(None, &[]);
    turn(Some((4,6)), &[(2,4,"cd"), (0,0,"abc"), (3,5,"bb"), (u32::MAX,7,"Ω")]);
    turn(Some((4,7)), &[(0,0,"a"),(0,0,"a"), (3,5,"b"), (2,4,"cd"), (7,0,"")]);
    turn(Some((0,9)), &[]);
    turn(None, &[(1,7,"a")]);
    turn(Some((u64::MAX, u64::MAX)), &[(1,7,"a")]);
    turn(Some((42,0)), &[]);
    let mut seed=0x4389_u32;
    for step in 0..20 {
        let mut rows=vec![];
        for j in 0..6 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            rows.push((seed%11, j, ["", "a", "b", "ab", "bcd", "🦊"][(seed as usize>>8)%6]));
        }
        turn(Some((4,step)), &rows);
    }
    turn(Some((4,30)), &[]);
    exact_identifier_cursor_free(cursor);
    exact_identifier_cursor_free(ptr::null_mut());
}

unsafe fn revisions() {
    use exact_scene::{Acknowledgement,Array,Producer,Revision};
    let mut producer = Producer::new(1,1).unwrap();
    for whole in [true,false] {
        let frame = producer.next(fixture::tables(whole,"deep")).unwrap().unwrap();
        let raw = Box::into_raw(Box::new(frame)).cast();
        assert_eq!(exact_revision_header(raw), &(*raw.cast::<Revision>()).header as *const _);
        emit!("header", true);
        for i in (0..=Array::Replaces as u32 + 1).chain([u32::MAX]) {
            let mut n = usize::MAX;
            let rows = exact_revision_rows(raw,i,&mut n);
            let expected = Array::of(i).map(|a|(*raw.cast::<Revision>()).array(a));
            assert_eq!((rows.cast(),n),expected.unwrap_or((ptr::null(),0)));
            emit!("revision", i, Array::Replaces as u32, !rows.is_null(), n);
        }
        exact_revision_release(raw);
        if whole { producer.acknowledge(&Acknowledgement::new(1,1,1)).unwrap(); }
    }
    exact_revision_release(ptr::null_mut());
}

// Exercise PAIR and grid dispatch in an actual selected-session constructor.
unsafe fn configured() {
    use exact_engine_api::Metrics;
    unsafe extern "C" fn measure(_: *const u8, n:usize, size:f32, width:f32, out:*mut Metrics) {
        *out=Metrics {width:(n as f32 * size * 0.5).min(width),height:size,baseline:size*0.8};
    }
    let links=exact_links_create_deferred();
    exact_links_border_grid(links,3.0);
    lists::select(links);
    let bytes=contract::compile("component Hello\n  view\n    text \"Hello world\"\n").unwrap().encode();
    let raw=exact_apple_session::create::<true>((bytes.as_ptr(),bytes.len()),17,390.,700.,17.,Some(measure),links);
    assert!((*raw.cast::<exact_apple_session::Session>()).engine().is_ok());
    exact_apple_session::exact_session_free(raw);
}

fn main() {
    accessibility();
    unsafe { registry(); revisions(); identifiers(); configured(); }
    admission();
}
