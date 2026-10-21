use super::parser_integration::checked;
use super::*;

#[test]
fn instance_messages_are_checked_after_body_inference() {
    let source = "fn init(c:Caps)->i53 {1}\nasync fn handle<T>(inout s:i53,r:Frozen<T>)->Frozen<T> {r}\nfn start(c:Caps)->Result<Instance<fn(),fn()>,Fault> {let child=Instance.spawn(init,handle,c)\n child}";
    let (t, d) = checked(source);
    has(&d, "E_OBJECT_ACROSS_INSTANCE");
    assert!(t.recoverable.is_empty());
    let (t, d) = checked(&source.replace("Instance<fn(),fn()>", "Instance<i53,i53>"));
    clean(&d);
    assert_eq!(t.recoverable.len(), 1);
    let (t, d) = checked(
        "fn init(c:Caps)->i53 {1}\nasync fn handle<T>(inout s:i53,r:Frozen<T>)->Frozen<T> {r}\nfn start(c:Caps) {let _=Instance.spawn(init,handle,c)}",
    );
    has(&d, "E_OBJECT_ACROSS_INSTANCE");
    assert!(t.recoverable.is_empty());
}

#[test]
fn ambiguous_from_derive_reports_only_the_payload_conflict() {
    for source in [
        "#[derive(From)] enum Error {First(NetError),Second(NetError)}",
        "#[derive(From)] enum Error<T> {First(T),Second(T)}",
    ] {
        let (t, d) = checked(source);
        assert_eq!(codes(&d), vec!["E_AMBIGUOUS_FROM"], "{:#?}", d.items);
        let target = &t.def_types[&decl(&t, "Error")];
        assert!(!t.from_impls.keys().any(|(_, to)| to == target));
    }
    let (_, d) = checked("#[derive(From,Eq)] enum Error {First(fn()),Second(fn())}");
    has(&d, "E_AMBIGUOUS_FROM");
    assert_eq!(
        d.items
            .iter()
            .filter(|d| d.code == "E_MISSING_BOUND")
            .count(),
        1,
        "{:#?}",
        d.items
    );
    assert!(
        d.items
            .iter()
            .any(|d| d.code == "E_MISSING_BOUND" && d.message.contains("bound Eq"))
    );
}

#[test]
fn generic_projections_cannot_discard_potential_obligations() {
    for payload in ["T", "List<T>", "Option<T>", "(i53,T)"] {
        let source = format!(
            "value type Input<T>={{keep:i53,pending:{payload}}}\nvalue type Output<T>=Input<T>.{{keep}}\nfn lose(own x:Input<Unresolved>)->Output<Unresolved> {{Output.from(x)}}"
        );
        let (_, d) = checked(&source);
        has(&d, "E_RESOURCE_UNCLOSED");
    }
    let (_, d) = checked(
        "value type Input<T>={keep:T,other:i53}\nvalue type Output<T>=Input<T>.{keep}\nfn keep(own x:Input<i53>)->Output<i53> {Output.from(x)}",
    );
    clean(&d);
}

#[test]
fn fresh_storage_is_preserved_in_origin_branch_unions() {
    for body in [
        "let mut x=p\n if b {x=bytes.from_list([1])}\n x.view()",
        "let mut x=bytes.from_list([1])\n if b {x=p}\n x.view()",
        "let mut x=p\n if b {x=p} else {x=bytes.from_list([1])}\n x.view()",
        "let x=if b {p} else {bytes.from_list([1])}\n x.view()",
    ] {
        let (_, d) = checked(&format!("fn bad(p:bytes,b:bool)->[]u8 @p {{{body}}}"));
        has(&d, "E_VIEW_ORIGIN");
    }
    let (_, d) = checked("fn good(p:bytes,b:bool)->[]u8 @p {let mut x=p\n if b {x=p}\n x.view()}");
    clean(&d);
}

#[test]
fn trait_adapter_contracts_survive_multiple_implementations() {
    let prefix = "trait Ping {fn ping(self) ! {io}}\nvalue type Loud={out:Console}\nvalue type Quiet={n:i53}\n";
    let loud = "impl Ping for Loud {fn ping(self) ! {io} {self.out.print(\"hello\")}}\n";
    let quiet = "impl Ping for Quiet {fn ping(self) ! {} {}}\n";
    for impls in [format!("{loud}{quiet}"), format!("{quiet}{loud}")] {
        let (t, d) = checked(&format!("{prefix}{impls}"));
        clean(&d);
        let fns = decl(&t, "Ping");
        let fns = t
            .defs
            .iter()
            .position(|d| d.parent == Some(fns) && d.name == "Fns")
            .unwrap();
        assert!(
            matches!(&t.fields[&DefId(fns as u32)][0].1, Ty::Fn {effects,..} if effects.contains(Effect::Io))
        );
        let (_, d) = checked(&format!(
            "{prefix}{impls}fn run(own x:Loud) ! {{}} {{let p=Ping.of(x)\n p.ping()}}"
        ));
        has(&d, "E_EFFECT_NOT_DECLARED");
        assert!(!codes(&d).contains(&"E_NO_METHOD"));
    }
}

#[test]
fn trait_adapter_fields_keep_the_declared_effect_row() {
    let (t, _) = checked(
        "trait Ping {fn ping(self) ! {io}}\nvalue type A={n:i53}\nvalue type B={n:i53}\nimpl Ping for A {fn ping(self) ! {io} {}}\nimpl Ping for B {fn ping(self) ! {} {}}",
    );
    let fns = DefId(t.defs.iter().position(|d| d.name == "Fns").unwrap() as u32);
    assert!(matches!(&t.fields[&fns][0].1, Ty::Fn {effects,..} if effects.contains(Effect::Io)));
}

#[test]
fn shared_trait_records_cannot_change_self_types_between_receivers() {
    let (_, d) = checked(
        "trait Make {fn make(self)->Self ! {}}\nobject type A={n:i53}\nobject type B={n:i53}\nimpl Make for A {fn make(self)->A ! {} {self}}\nimpl Make for B {fn make(self)->B ! {} {self}}\nfn wrong(own a:A)->B {let f=Make.of(a)\n f.make()}",
    );
    has(&d, "E_UNSUPPORTED");
}

#[test]
fn provision_keeps_read_facts_on_direct_and_implicit_capabilities() {
    for body in [
        "console.print(\"changed\")",
        "write()",
        "inferred()",
        "let alias=console\n alias.print(\"changed\")",
        "provide console as console {write()}",
    ] {
        let (_, d) = checked(&format!(
            "fn write() uses console {{console.print(\"changed\")}}\nfn inferred() {{console.print(\"changed\")}}\nfn bypass(read c:Console) {{provide c as console {{{body}}}}}"
        ));
        assert!(
            codes(&d)
                .iter()
                .any(|c| matches!(*c, "E_READ_WRITE" | "E_READ_ESCAPE")),
            "{body}: {:#?}",
            d.items
        );
    }
    let (_, d) = checked(
        "fn write() uses console {console.print(\"ok\")}\nfn f(c:Console) {provide c as console {write()}}",
    );
    clean(&d);
}

#[test]
fn try_conversion_records_effects_and_call_edges() {
    let prefix = "value type A={n:i53}\nfrozen type B=A.{n}\nfn source()->Result<(),A> ! {} {Err(A {n:1})}\n";
    let (_, d) = checked(&format!(
        "{prefix}fn convert()->Result<(),B> ! {{}} {{source()?\n Ok(())}}"
    ));
    has(&d, "E_EFFECT_NOT_DECLARED");
    assert!(d.items.iter().any(|d| {
        d.related
            .iter()
            .any(|r| r.note.contains("from contributes alloc"))
    }));
    let (t, d) = checked(&format!(
        "{prefix}fn convert()->Result<(),B> {{source()?\n Ok(())}}"
    ));
    clean(&d);
    assert!(sig(&t, "convert").effects.contains(Effect::Alloc));
}

#[test]
fn path_assignment_transfers_read_facts_to_writes_and_captures() {
    for (body, code) in [("y.n=1", "E_READ_WRITE"), ("keep(||y.n)", "E_READ_ESCAPE")] {
        let (_, d) = checked(&format!(
            "object type Cell={{n:i53}}\nfn keep(own f:fn()->i53) {{}}\nfn f(read x:Cell) {{let mut y=Cell {{n:0}}\n y=x\n {body}}}"
        ));
        has(&d, code);
    }
}

#[test]
fn record_update_keeps_base_borrow_during_local_rebinding() {
    let (_, d) = checked(
        "value type Row={a:i53,b:i53}\nfn change()->Row {let mut x=Row {a:1,b:2}\n {..x,a:{x=Row {a:3,b:4}\n 5}}}",
    );
    has(&d, "E_INOUT_OVERLAP");
}

#[test]
fn enum_from_honors_explicit_and_inferred_type_arguments() {
    let prefix = "#[derive(From)] enum Wrapped<T> {Value(T)}\n";
    let (_, d) = checked(&format!(
        "{prefix}fn wrong()->Wrapped<i53> {{Wrapped.from<string>(1)}}"
    ));
    has(&d, "E_TYPE_MISMATCH");
    for body in [
        "let x=Wrapped.from<i53>(1)\n x",
        "let x=Wrapped.from(1)\n x",
        "Wrapped.from<i53>(1)",
    ] {
        let (_, d) = checked(&format!("{prefix}fn good()->Wrapped<i53> {{{body}}}"));
        clean(&d);
    }
    let (_, d) = checked(&format!(
        "{prefix}fn wrong() {{let _=Wrapped.from<i53,string>(1)}}"
    ));
    has(&d, "E_ARITY");
    let (_, d) = checked(
        "#[derive(From)] enum Ambiguous<T> {First(T),Second(i53)}\nfn bad() {let _=Ambiguous.from<i53>(1)}",
    );
    has(&d, "E_AMBIGUOUS_FROM");
}

#[test]
fn stubbing_preserves_inferred_receiver_declarations() {
    let sources = [
        "object type Cell={n:i53}\nimpl Cell {fn get(self)->i53 {self.n}}",
        "fn use_read(read c:Cell)->i53 {c.get()}",
    ];
    let mut files = vec![];
    let mut next = 0;
    let mut parse = Diagnostics::new();
    for (n, source) in sources.iter().enumerate() {
        let (file, end) = laser_syntax::parse_file(FileId(n as u32), source, next, &mut parse);
        files.push(file);
        next = end;
    }
    clean(&parse);
    let mut normal = Diagnostics::new();
    let normal_tables = check_package(&files, &mut normal);
    clean(&normal);
    let mut stubbed = Diagnostics::new();
    let t = check_package_with_stubs(&files, FileId(1), &[], &mut stubbed);
    let local = |d: Diagnostics| {
        d.items
            .into_iter()
            .filter(|d| d.span.file == FileId(1))
            .collect::<Vec<_>>()
    };
    assert_eq!(local(normal), local(stubbed));
    assert_eq!(
        sig(&t, "get").self_mode,
        sig(&normal_tables, "get").self_mode
    );
    assert!(t.inferred_read_self.contains(&decl(&t, "get")));
}

#[test]
fn interface_queries_include_private_inferred_declarations() {
    let (t, d) = checked("object type Cell={n:i53}\nimpl Cell {fn get(self)->i53 {self.n}}");
    clean(&d);
    assert!(
        t.summaries[&decl(&t, "get")]
            .ownership_and_access
            .contains("Read")
    );
    assert!(t.summaries.contains_key(&decl(&t, "Cell")));
}

#[test]
fn views_cannot_claim_storage_reached_through_a_shared_owner() {
    for source in [
        "object type Buf={data:bytes}\nfn share(p:Buf)->[]u8 @p {p.data.view()}",
        "resource Buf {data:bytes}\nfn share(p:Buf)->[]u8 @p {p.data.view()}",
        "object type Buf={data:bytes}\nfn share(p:Buf)->[]u8 @p {p.data[0..1]}",
        "object type Buf={data:bytes}\nfn share(p:Buf)->[]u8 @p {let {data}=p\n data.view()}",
        "object type Buf={data:bytes}\nenum Wrap {Wrapped(Buf)}\nfn share(p:Wrap)->[]u8 @p {match p {Wrap.Wrapped(Buf {data})=>data.view()}}",
    ] {
        let (_, d) = checked(source);
        has(&d, "E_VIEW_ORIGIN");
    }
    let (_, d) = checked("value type Buf={data:bytes}\nfn share(p:Buf)->[]u8 @p {p.data.view()}");
    clean(&d);
}

#[test]
fn mutable_ranges_require_mutable_buffer_storage() {
    for source in [
        "object type Buf={data:bytes}\nfn edit(inout p:Buf)->[]mut u8 @p {p.data[0..1]}",
        "fn edit(inout p:bytes)->[]mut u8 @p {p[0..1]}",
        "fn edit(inout p:[]u8)->[]mut u8 @p {p[0..1]}",
    ] {
        let (_, d) = checked(source);
        has(&d, "E_ASSIGN_IMMUTABLE");
    }
    let (_, d) = checked("fn edit(inout p:List<u8>)->[]mut u8 @p {p[0..1]}");
    clean(&d);
}

#[test]
fn opaque_storage_types_keep_read_and_instance_restrictions() {
    let (_, d) = checked("fn f(read c:Cursor) {let _=c.take(1)}");
    has(&d, "E_READ_WRITE");
    assert!(!codes(&d).contains(&"W_READ_REDUNDANT"));
    for ty in [
        "Cursor",
        "Slice",
        "List<Cursor>",
        "Option<Slice>",
        "List<List<Cursor>>",
    ] {
        let (_, d) = checked(&format!(
            "fn init(c:Caps)->i53 {{1}}\nfn handle(inout s:i53,r:Frozen<{ty}>)->Frozen<{ty}> {{r}}\nfn start(c:Caps) {{let _=Instance.spawn<i53,{ty},{ty}>(init,handle,c)}}"
        ));
        has(&d, "E_OBJECT_ACROSS_INSTANCE");
    }
    let (t, d) = checked("fn f(read s:Slice) {}");
    clean(&d);
    assert!(!codes(&d).contains(&"W_READ_REDUNDANT"));
    assert_eq!(sig(&t, "f").params[0].1, ParamMode::Read);
}

#[test]
fn read_inference_tracks_pattern_and_assignment_aliases() {
    let sources = [
        "impl Cell {fn bump(self) {match self {c=>{c.n=1}}}}",
        "object type Group={cells:List<Cell>}\nimpl Group {fn bump(self) {for c in self.cells {c.n=1}}}",
        "object type Group={cell:Cell}\nimpl Group {fn bump(self) {let {cell}=self\n cell.n=1}}",
        "object type Group={cell:Cell}\nimpl Group {fn bump(self) {let {cell:c}=self\n c.n=1}}",
        "object type Group={cell:Option<Cell>}\nimpl Group {fn bump(self) {match self.cell {Some(c)=>{c.n=1},None=>()}}}",
        "impl Cell {fn bump(self) {match self {c if {c.n=1\n true}=>(),_=>()}}}",
        "impl Cell {fn bump(self,other:Cell) {let mut c=other\n c=self\n c.n=1}}",
        "impl Cell {fn bump(self,other:Cell,b:bool) {let mut c=other\n if b {c=self}\n c.n=1}}",
        "impl Cell {fn bump(self,other:Cell,b:bool) {let mut c=other\n while b {c.n=1\n c=self}}}",
    ];
    for source in sources {
        let (t, d) = checked(&format!("object type Cell={{n:i53}}\n{source}"));
        clean(&d);
        assert_eq!(
            sig(&t, "bump").self_mode,
            Some(ParamMode::Default),
            "{source}"
        );
    }
    let (t, d) =
        checked("object type Cell={n:i53}\nimpl Cell {fn get(self)->i53 {match self {c=>c.n}}}");
    clean(&d);
    assert_eq!(sig(&t, "get").self_mode, Some(ParamMode::Read));
}

#[test]
fn patch_lowering_retains_clone_and_conversion_operations() {
    let (t, d) = checked(
        "value type Item={name:string,payload:List<u8>}\nvalue type Edit=Item.patch {name,payload}",
    );
    clean(&d);
    let body = t
        .generated_bodies
        .values()
        .find(|b| matches!(b, crate::tables::GeneratedBody::Patch { .. }))
        .unwrap();
    let lowering = format!("{body:?}");
    assert!(lowering.contains("clone: true"), "{lowering}");
    assert!(lowering.contains("clone: false"), "{lowering}");
    assert!(lowering.contains("conversion: None"), "{lowering}");
}
