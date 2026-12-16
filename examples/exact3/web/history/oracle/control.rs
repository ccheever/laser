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
        if skip.as_ref().is_some_and(|s|s!=name && !s.starts_with("forward_")) {continue}
        let m=fields.next().unwrap().split(',').filter(|s|!s.is_empty()).map(|s|s.parse().unwrap()).collect();
        let input=Input{m,data:unhex(fields.next().unwrap())};
        let want=unhex(fields.next().unwrap());
        let got=input.bytes(writer(name),name);
        if got!=want {eprintln!("different answer for {name}");std::process::exit(42)}
        seen.insert(name.to_owned());
        // The part-wise loops, at 32-byte parts: the streamed writers and
        // the code_replace scanner.
        let op=match name {"persist_commit"=>Some(0),"persist_init"=>Some(1),"fragment_href"=>Some(2),
            // A tab_emit without a root has no data to stream.
            "tab_emit" if input.m.last()==Some(&1)=>Some(3),_=>None};
        if let Some(op)=op {
            if skip.as_ref().map_or(true,|s|s=="forward_parts") {
                if input.parts(op,32)!=want {eprintln!("different answer for forward_parts");std::process::exit(42)}
                seen.insert("forward_parts".to_owned());
            }
        }
        // The adapter never streams an empty needle (bodies.rs).
        if name=="route_instances" && input.m[3]!=0 && skip.as_ref().map_or(true,|s|s=="forward_ranges") {
            let text=|i:usize|std::str::from_utf8(&input.data[input.m[2*i] as usize..][..input.m[2*i+1] as usize]).unwrap();
            if Input::replace_parts(text(0),text(1),text(2),true,32).into_bytes()!=want {eprintln!("different answer for forward_ranges");std::process::exit(42)}
            seen.insert("forward_ranges".to_owned());
        }
    }
    for name in seen {println!("{name}");}
}
