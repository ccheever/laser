// This binary only transfers the packer's loans and the K result. Its
// generated bindings carry the same call audit as the rest of the graph.
#[allow(unused_imports,dead_code)]
mod xtc;
use std::io::Read;

fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().unwrap().as_str() {
        "count" => {
            let integer = args.next().unwrap() == "int";
            let keep = args.next().unwrap().parse().unwrap();
            let rows = args.next().unwrap().parse().unwrap();
            println!("{}", xtc::xtc_archive_retention(integer, keep, rows).unwrap());
        }
        "live" => {
            let mut buf = Vec::new();
            std::io::stdin().read_to_end(&mut buf).unwrap();
            let (hashes, name) = buf.split_at(args.next().unwrap().parse().unwrap());
            println!("{}", xtc::xtc_archive_live(hashes, name).unwrap());
        }
        _ => unreachable!(),
    }
}
