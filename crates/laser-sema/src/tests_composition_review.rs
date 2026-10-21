use super::parser_integration::checked;
use super::*;

#[test]
fn instance_messages_are_checked_after_body_inference() {
    let source = "fn init(c:Caps)->i53 {1}\nfn handle<T>(inout s:i53,r:Frozen<T>)->Frozen<T> {r}\nfn start(c:Caps)->Result<Instance<fn(),fn()>,Fault> {let child=Instance.spawn(init,handle,c)\n child}";
    let (t, d) = checked(source);
    has(&d, "E_OBJECT_ACROSS_INSTANCE");
    assert!(t.recoverable.is_empty());
    let (t, d) = checked(&source.replace("Instance<fn(),fn()>", "Instance<i53,i53>"));
    clean(&d);
    assert_eq!(t.recoverable.len(), 1);
    let (t, d) = checked(
        "fn init(c:Caps)->i53 {1}\nfn handle<T>(inout s:i53,r:Frozen<T>)->Frozen<T> {r}\nfn start(c:Caps) {let _=Instance.spawn(init,handle,c)}",
    );
    has(&d, "E_OBJECT_ACROSS_INSTANCE");
    assert!(t.recoverable.is_empty());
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
