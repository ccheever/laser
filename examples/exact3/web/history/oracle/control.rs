// Run the real forwarding loop against each vector. The selected early return
// avoids all calls to its K writer, including capacity retries.
mod history_ffi { include!(env!("BINDINGS")); }
use history_ffi::ffi;
#[derive(Default)]
struct Input {m:Vec<u32>,data:Vec<u8>}
include!(env!("FORWARD"));
include!(env!("DISPATCH"));

fn unhex(s:&str)->Vec<u8>{
    (0..s.len()).step_by(2).map(|i|u8::from_str_radix(&s[i..i+2],16).unwrap()).collect()
}
fn main() {
    let skip=std::env::args().nth(1);
    let mut seen=std::collections::BTreeSet::new();
    for row in std::fs::read_to_string("oracle/vectors.tsv").unwrap().lines() {
        let mut fields=row.split('\t');
        let name=fields.next().unwrap();
        if skip.as_ref().is_some_and(|s|s!=name) {continue}
        let m=fields.next().unwrap().split(',').filter(|s|!s.is_empty()).map(|s|s.parse().unwrap()).collect();
        let input=Input{m,data:unhex(fields.next().unwrap())};
        let want=unhex(fields.next().unwrap());
        let got=input.bytes(writer(name),name);
        if got!=want {eprintln!("different answer for {name}");std::process::exit(42)}
        seen.insert(name.to_owned());
    }
    for name in seen {println!("{name}");}
}
