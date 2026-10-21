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
