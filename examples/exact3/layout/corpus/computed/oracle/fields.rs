// The public type exposes neither the private words nor a repr(C) layout.
// Transport its three named words without assuming a Rust memory layout.
fn parts(value: exact_layout::AuthoredPercentage) -> [u32; 3] {
    let debug = format!("{value:?}");
    let mut fields = debug.split(": ").skip(1).map(|field| {
        field.split([' ', ',']).next().unwrap().parse::<i64>().unwrap() as u32
    });
    [fields.next().unwrap(), fields.next().unwrap(), fields.next().unwrap()]
}
