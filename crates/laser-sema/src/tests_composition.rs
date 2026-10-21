use super::parser_integration::{checked, errors};
use super::*;
fn has(source: &str, code: &str) {
    let (_, d) = checked(source);
    assert!(
        d.items.iter().any(|d| d.code == code),
        "expected {code}: {:#?}",
        d.items
    );
}
#[test]
fn read_paths_aliases_clones_and_escape() {
    let prefix = "object type Cell = { n: i53 }\nvalue type Wrap = { cell: Cell }\n";
    for body in [
        "fn f(read x: Cell) { x.n = 2 }",
        "fn f(read x: Wrap) { let y = x.cell\n y.n = 2 }",
        "fn f(read x: Wrap) { let y = x.clone()\n y.cell.n = 2 }",
        "fn write(inout x: Cell) {}\nfn f(read x: Cell) { write(x) }",
    ] {
        has(&format!("{prefix}{body}"), "E_READ_WRITE");
    }
    for body in [
        "fn take(x: Cell) {}\nfn f(read x: Cell) { take(x) }",
        "fn f(read x: Cell) -> Wrap { Wrap { cell: x } }",
        "fn keep(own cb: fn() -> i53) {}\nfn f(read x: Cell) { keep(|| x.n) }",
    ] {
        has(&format!("{prefix}{body}"), "E_READ_ESCAPE");
    }
    errors(
        &format!(
            "{prefix}fn take(read x: Cell) -> i53 {{ x.n }}\nfn f(read x: Wrap) -> i53 {{ take(x.cell) }}"
        ),
        &[],
    );
}
#[test]
fn redundant_read_rewrite_purity_and_receiver_inference() {
    let (t, d) = checked(
        "fn f(read n: i53) -> i53 { n }\nobject type Cell = { n: i53 }\nimpl Cell { fn get(self) -> i53 { self.n }\n pub fn public_get(self) -> i53 ! {} { self.n } }\nfn use_read(read x: Cell) -> i53 { x.get() }",
    );
    clean(&d);
    assert!(
        d.items
            .iter()
            .any(|d| d.code == "W_READ_REDUNDANT" && d.rewrite.is_some())
    );
    assert!(
        d.items
            .iter()
            .any(|d| d.code == "N_READ_SELF" && d.rewrite.is_some())
    );
    let get = DefId(
        t.defs
            .iter()
            .position(|d| d.name == "get" && d.span.is_some())
            .unwrap() as u32,
    );
    assert!(t.inferred_read_self.contains(&get));
    assert_eq!(t.fn_sigs[&get].self_mode, Some(ParamMode::Read));
    assert_eq!(t.purity.get(&get), Some(&true));
}
#[test]
fn view_origins_compose_and_record_backing_loan() {
    let (t, d) = checked(
        "value type Buffer = { data: bytes }\nfn lend(p: Buffer) -> []u8 @p { p.data.view() }\nfn forward(p: Buffer) -> []u8 @p { lend(p) }\nfn size(p: Buffer) -> size { let v = forward(p)\n v.len() }",
    );
    clean(&d);
    assert!(t.view_origins.len() >= 6);
    assert_eq!(t.view_loans.len(), 3);
    has(
        "fn bad(p: bytes, q: bytes) -> []u8 @p { q.view() }",
        "E_VIEW_ORIGIN",
    );
    has(
        "fn bad(p: bytes) -> []u8 @p { let x = b\"x\"\n x.view() }",
        "E_VIEW_ORIGIN",
    );
    has(
        "object type Inner = { data: bytes }\nvalue type Outer = { inner: Inner }\nfn bad(p: Outer) -> []u8 @p { p.inner.data.view() }",
        "E_VIEW_ORIGIN",
    );
    has(
        "fn bad(own p: bytes) -> []u8 @p { p.view() }",
        "E_VIEW_ORIGIN",
    );
    has("fn bad(p: bytes) -> bytes @p { p }", "E_UNSUPPORTED");
    has(
        "fn bad(p: bytes) -> []u8 @p { p.clone().view() }",
        "E_VIEW_ORIGIN",
    );
    errors("fn slice(p: bytes) -> []u8 @p { p[0..1] }", &[]);
}
#[test]
fn projection_patch_and_enum_conversions() {
    let (t, d) = checked(
        "value type User = { name: string, secret: i53 }\nvalue type UserCard = User.{ name }\nvalue type Article = { title: string, author: User, count: size }\nvalue type Card = Article.{ title, author: UserCard, likes: count }\nvalue type Edit = Article.patch { title, count }\nfn project(own x: Article) -> Card { Card.from(x) }\nenum A { A }\n#[derive(From)] enum E { A(A) }\nfn source() -> Result<i53, A> { Ok(1) }\nfn convert() -> Result<i53, E> { Ok(source()?) }",
    );
    clean(&d);
    assert_eq!(t.projections.len(), 2);
    assert_eq!(t.patches.len(), 1);
    assert_eq!(t.try_conversions.len(), 1);
    assert!(
        t.expansions
            .values()
            .flatten()
            .any(|s| s.contains("impl From<Article>"))
    );
    assert!(
        t.generated_bodies
            .values()
            .any(|b| matches!(b, crate::tables::GeneratedBody::Patch { .. }))
    );
    has(
        "enum A { A }\n#[derive(From)] enum E { First(A), Second(A) }",
        "E_AMBIGUOUS_FROM",
    );
    has(
        "enum A { A }\nenum B { B }\nfn a() -> Result<i53,A> {Ok(1)}\nfn b() -> Result<i53,B> {Ok(a()?)}",
        "E_INVALID_TRY",
    );
}
#[test]
fn authority_bounds_captures_aliases_returns_and_footprints() {
    has(
        "fn accept(own f: fn() uses clock) {}\nfn f(caps: Caps) { let net = caps.net\n accept(|| { let _ = net.https_origin(\"https://example.com\") }) }",
        "E_CAPTURE_AUTHORITY",
    );
    has(
        "value type Boxed = { f: fn() ! {io} uses clock }\nfn f(net: Net) -> Boxed { Boxed { f: || { let _ = net.https_origin(\"https://example.com\") } } }",
        "E_CAPTURE_AUTHORITY",
    );
    errors(
        "fn accept(own f: fn() ! {io} uses net) {}\nfn f(net: Net) { accept(|| { let _ = net.https_origin(\"https://example.com\") }) }",
        &[],
    );
    let (t, d) = checked(
        "pub value type Known = { callback: fn() uses clock }\npub value type Unknown = { callback: fn() }\nfn relay(own f: fn() uses clock) -> (fn() uses clock) { f }",
    );
    clean(&d);
    for (name, unknown, caps) in [
        ("Known", false, vec!["clock".to_owned()]),
        ("Unknown", true, vec![]),
    ] {
        let id = DefId(t.defs.iter().position(|d| d.name == name).unwrap() as u32);
        assert_eq!(t.footprints[&id].unknown, unknown);
        assert_eq!(t.footprints[&id].capabilities, caps);
        assert!(t.summaries.contains_key(&id));
    }
}
#[test]
fn trait_adapter_retains_receiver_authority() {
    let (t, d) = checked(
        "trait Read { fn get(read self) -> i53 ! {} }\nvalue type Service = { net: Net }\nimpl Read for Service { fn get(read self) -> i53 ! {} { 1 } }\nfn adapt(own x: Service) -> Read.Fns { Read.of(x) }",
    );
    clean(&d);
    assert_eq!(t.trait_adapters.len(), 1);
    let record = t.defs.iter().position(|d| d.name == "Fns").unwrap();
    let fields = &t.fields[&DefId(record as u32)];
    assert!(matches!(&fields[0].1,Ty::Fn {uses:Some(uses),..} if uses==&["net"]));
}
#[test]
fn instances_require_function_items_and_data_messages() {
    let source = "fn init(c: Caps) -> i53 { 1 }\nasync fn handle(inout s: i53, r: Frozen<i53>) -> Frozen<i53> { r }\nfn start(c: Caps) -> Result<Instance<i53,i53>,Fault> { Instance.spawn<i53,i53,i53>(init, handle, c) }";
    let (t, d) = checked(source);
    clean(&d);
    assert_eq!(t.recoverable.len(), 1);
    has(
        &source.replace("(init, handle, c)", "(|c| 1, handle, c)"),
        "E_OBJECT_ACROSS_INSTANCE",
    );
    has(
        "object type Cell = { n: i53 }\nvalue type Message = { child: Cell }\nfn init(c: Caps) -> i53 {1}\nasync fn handle(inout s: i53, r: Frozen<Message>) -> Frozen<i53> { Frozen.new(1) }\nfn start(c: Caps) { let _ = Instance.spawn<i53,Message,i53>(init,handle,c) }",
        "E_OBJECT_ACROSS_INSTANCE",
    );
}
#[test]
fn stub_bodies_preserve_example_file_diagnostics() {
    for package in ["subscription", "key_encoder", "data_module"] {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples")
            .join(package);
        let mut entries = std::fs::read_dir(&root)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "lsr"))
            .collect::<Vec<_>>();
        entries.sort();
        let mut files = vec![];
        let mut paths = vec![];
        let mut next = 0;
        let mut parse_diags = Diagnostics::new();
        for (i, path) in entries.iter().enumerate() {
            let id = FileId(i as u32);
            let source = std::fs::read_to_string(path).unwrap();
            let (file, end) = laser_syntax::parse_file(id, &source, next, &mut parse_diags);
            next = end;
            files.push(file);
            paths.push((id, path.file_name().unwrap().to_str().unwrap().into()));
        }
        clean(&parse_diags);
        let mut normal = Diagnostics::new();
        check_package_with_paths(&files, &paths, &mut normal);
        for file in &files {
            let mut stubbed = Diagnostics::new();
            check_package_with_stubs(&files, file.file, &paths, &mut stubbed);
            let local = |ds: Diagnostics| {
                let mut ds = ds
                    .items
                    .into_iter()
                    .filter(|d| d.span.file == file.file)
                    .collect::<Vec<_>>();
                ds.sort_by_key(|d| (d.span.start, d.span.end, d.code));
                ds
            };
            assert_eq!(
                local(normal.clone()),
                local(stubbed),
                "missing summary facet: {package} file {}",
                file.file.0
            );
        }
    }
}

#[test]
fn read_patterns_and_flow_snapshots_do_not_leak_handles() {
    for body in [
        "fn f(read xs: List<Cell>) { for x in xs { x.n = 1 } }",
        "fn f(read x: Option<Cell>) { match x { Some(c) => { c.n = 1 }, None => () } }",
        "fn f(read x: Wrap) { let {cell} = x\n cell.n = 1 }",
        "fn f(read x: Wrap) { let y = { ..x }\n y.cell.n = 1 }",
    ] {
        has(
            &format!("object type Cell = {{ n: i53 }}\nvalue type Wrap = {{cell: Cell}}\n{body}"),
            "E_READ_WRITE",
        );
    }
    errors(
        "object type Cell = { n: i53 }\nfn keep(own f: fn() -> i53) {}\nfn f(read x: Cell, other: Cell) { let mut y = x\n y = other\n keep(|| y.n) }",
        &[],
    );
    has(
        "object type Cell = { n: i53 }\nfn keep(own f: fn() -> i53) {}\nfn f(read x: Cell, other: Cell) { let mut y = x\n let callback = || y.n\n y = other\n keep(callback) }",
        "E_READ_ESCAPE",
    );
}
#[test]
fn readonly_inference_does_not_change_handle_returning_getters() {
    errors(
        "object type Cell = {n:i53}\nobject type Outer = {cell:Cell}\nimpl Outer { fn get(self) -> Cell {self.cell} }\nfn f(x:Outer) -> Cell {x.get()}",
        &[],
    );
}
#[test]
fn result_views_follow_last_use_and_existing_escape_checks() {
    has(
        "async fn f(data:bytes) { let v = data.view()\n let _ = await yield_now()\n let _ = v.len() }",
        "E_VIEW_ACROSS_AWAIT",
    );
    errors(
        "async fn f(data:bytes) { let v = data.view()\n let _ = v.len()\n let _ = await yield_now() }",
        &[],
    );
    has(
        "value type Bad = {view:[]u8}\nfn f(data:bytes) -> Bad {Bad {view:data.view()}}",
        "E_VIEW_STORED",
    );
    has(
        "fn keep(own f:fn()->size) {}\nfn f(data:bytes) {let v=data.view()\n keep(||v.len())}",
        "E_CLOSURE_CAPTURES_VIEW",
    );
    has(
        "fn bad(p:bytes, b:bool)->[]u8 @p { if b {p.view()} else {p.clone().view()} }",
        "E_VIEW_ORIGIN",
    );
    let (t, d) = checked(
        "fn take(inout p:List<u8>)->[]mut u8 @p {p[0..1]}\nfn f(own xs:List<u8>) {let mut p=xs\n let v=take(p)\n let _=v.len()}",
    );
    clean(&d);
    assert!(t.view_loans.values().any(|v| v.mode == ParamMode::Inout));
}
#[test]
fn projection_generation_is_forward_resolved_and_field_first() {
    let (t, d) = checked(
        "value type Card = A.{title:label}\nvalue type label = A.{label}\nvalue type A = {label:string}\nfn f(own a:A)->Card {Card.from(a)}",
    );
    clean(&d);
    let card = DefId(t.defs.iter().position(|d| d.name == "Card").unwrap() as u32);
    assert_eq!(t.fields[&card], vec![("title".into(), Ty::Str)]);
    has(
        "value type A = B.{n}\nvalue type B = A.{n}",
        "E_TYPE_MISMATCH",
    );
}
#[test]
fn authority_bounds_survive_generic_return_and_join() {
    has(
        "fn identity<T>(own x:T)->T {x}\nfn accept(own f:fn() ! {io} uses clock) {}\nfn f(net:Net) { let cb=identity(|| {let _=net.https_origin(\"https://example.com\")})\n accept(cb) }",
        "E_CAPTURE_AUTHORITY",
    );
    has(
        "fn make(net:Net)->(fn() ! {io} uses clock) {|| {let _=net.https_origin(\"https://example.com\")}}",
        "E_CAPTURE_AUTHORITY",
    );
    has(
        "fn use_callback(f:fn() uses clock) {}\nfn f(own x:fn(),b:bool) {let y=if b {x} else {||()}\n use_callback(y)}",
        "E_CAPTURE_AUTHORITY",
    );
}

#[test]
fn generic_derived_conversions_and_projection_instantiation() {
    errors(
        "enum Error {Failed}\n#[derive(From)] enum Wrapped<T> {Error(T)}\nfn source()->Result<i53,Error> {Ok(1)}\nfn f()->Result<i53,Wrapped<Error>> {Ok(source()?)}",
        &[],
    );
    errors(
        "value type A<T> = {value:T, other:i53}\nvalue type B<T> = A<T>.{value}\nfn f(own a:A<i53>)->B<i53> {B.from(a)}",
        &[],
    );
    has(
        "#[derive(From)] enum E<T> {First(T),Second(i53)}\nfn source()->Result<(),i53> {Err(1)}\nfn f()->Result<(),E<i53>> {source()?\n Ok(())}",
        "E_AMBIGUOUS_FROM",
    );
}
#[test]
fn authority_diagnostic_identifies_the_capture_and_two_repairs() {
    let (_, d) = checked(
        "fn use_cb(own cb:fn() ! {io} uses clock) {}\nfn f(transport:Net) {use_cb(|| {let _=transport.https_origin(\"https://example.com\")})}",
    );
    let d = d
        .items
        .iter()
        .find(|d| d.code == "E_CAPTURE_AUTHORITY")
        .unwrap();
    assert!(d.message.contains("transport"));
    assert!(d.message.contains("widen"));
    assert!(d.message.contains("argument"));
}

#[test]
fn adapter_contracts_do_not_export_hidden_inference() {
    has(
        "trait Ping {fn ping(read self) ! {io}}\nvalue type Service = {n:i53}\nimpl Ping for Service {fn ping(read self) {let _=net.https_origin(\"https://example.com\")}}",
        "E_CAPABILITY_NOT_PROVIDED",
    );
    errors(
        "trait Ping {fn ping(read self) ! {io} uses net}\nvalue type Service = {n:i53}\nimpl Ping for Service {fn ping(read self) {let _=net.https_origin(\"https://example.com\")}}\nfn adapt(own x:Service)->Ping.Fns uses net {Ping.of(x)}",
        &[],
    );
}

#[test]
fn summary_is_stable_across_body_edits_and_changes_with_authority() {
    fn summary(source: &str) -> String {
        let (t, d) = checked(source);
        clean(&d);
        let id = DefId(t.defs.iter().position(|d| d.name == "api").unwrap() as u32);
        assert_eq!(t.summaries[&id].facets().len(), 7);
        t.summaries[&id].canonical()
    }
    let first = summary("pub fn api(x:i53)->i53 ! {} {x}");
    assert_eq!(
        first,
        summary("pub fn api(x:i53)->i53 ! {} {let result=x\n result}")
    );
    assert_ne!(
        summary("pub fn api(f:fn() uses clock) ! {} {}"),
        summary("pub fn api(f:fn() uses net) ! {} {}")
    );
}

#[test]
fn read_normalization_waits_for_forward_type_declarations() {
    has(
        "fn f(read x:Cell) {x.n=1}\nobject type Cell={n:i53}",
        "E_READ_WRITE",
    );
    errors(
        "fn identity(read n:i53)->i53 {n}\nfn apply(f:fn(i53)->i53)->i53 {f(1)}\nfn f()->i53 {apply(identity)}",
        &[],
    );
}

#[test]
fn contextual_closure_modes_govern_parameter_permissions_and_obligations() {
    errors(
        "fn invoke(f: fn(inout List<i53>) ! {alloc}, inout xs: List<i53>) { f(xs) }\nfn use_it() { let mut xs = [1]\ninvoke(|items| { items.push(2) }, xs) }",
        &[],
    );
    has(
        "object type Cell = { n: i53 }\nfn invoke(f: fn(read Cell), c: Cell) { f(c) }\nfn use_it(c: Cell) { invoke(|cell| { cell.n = 2 }, c) }",
        "E_READ_WRITE",
    );
    has(
        "fn invoke(f: fn(own Scope) ! {async}, own scope: Scope) { f(scope) }\nfn use_it() { invoke(|scope| {}, Scope.new()) }",
        "E_RESOURCE_UNCLOSED",
    );
    errors(
        "fn invoke(f: fn(own Scope) ! {async}, own scope: Scope) { f(scope) }\nfn use_it() { invoke(|scope| { scope.close() }, Scope.new()) }",
        &[],
    );
}
