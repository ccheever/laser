mod ledger {include!("link.rs");}
fn hex(b:&[u8])->String {b.iter().map(|x|format!("{x:02x}")).collect()}
fn main(){
    let map=b"# Object files:\n[1] /tmp/name\".o\n[2] linker synthesized\n# Symbols:\n0\t0x3\t[1] label\n1\t1\t[2] label\n2\t1\t[2] __ZN4test\n";
    for (raw,n) in [(&b""[..],0),(&b"x"[..],u64::MAX),(map.as_slice(),7),(map,4),
        (b"# Symbols:\n0\t03\t[8] orphan",6),(b"# Object files:\n[5] \xff.o\n# Symbols:\n1\t0x4\t[5] x\n",5)] {
        let result=match ledger::of_link_map(raw,n) {
            Ok(rows)=>format!("00{}",hex(&serde_json::to_vec_pretty(&rows).unwrap())),
            Err(e)=>format!("01{}",hex(e.as_bytes()))
        };
        println!("{n}\t{}\t{result}",hex(raw));
    }
}
