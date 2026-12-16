// Build once for each exported adapter function. The input and answer come
// from a real case. A changed byte at the binding must reach its caller.
#[path="abi/symbols.rs"] mod cli_k;
struct Pack(Vec<u8>);
impl Pack { fn finish(self) -> Vec<u8> { self.0 } }
include!("fault_entry.rs");

fn main() {
    let mode=std::env::args().nth(1).unwrap();
    let data=std::fs::read("control.in").unwrap();
    let rust=std::fs::read_to_string("control.out").unwrap();
    assert!(!rust.is_empty());
    assert_eq!(project(Pack(data.clone()),entry),rust);
    let output=project(Pack(data),changed);
    let mut expected=rust.into_bytes();
    expected[0]=if expected[0]==b'!' { b'?' } else { b'!' };
    if output.as_bytes()!=expected {
        eprintln!("response bypass: {} {}", env!("ENTRY"),mode);
        std::process::exit(41)
    }
}
