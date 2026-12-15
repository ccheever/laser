// The harness splices in the actual set-difference loop from publish.rs
// and the input operations from the private present_reads test.
fn diff(mut before: &[u16], mut after: &[u16], delta: bool) -> Vec<u16> {
    let mut edits=Vec::new();
    ORIGINAL_DIFF
    edits
}
fn main() {
    for n in [32usize,256] {
        let ids:Vec<u16>=(0..u16::try_from(n).unwrap()+2).collect();
        let mut current=Vec::new();
        let mut check=|rows:&[u16],tick:Option<u16>, count:Option<usize>| {
            let mut next=Vec::new();
            for row in rows {
                if !next.contains(row) {next.push(*row);}
            }
            if let Some(t)=tick { next.push(500+t); }
            for trim in [true,false] {
                let ops=diff(&current,&next,trim);
                if trim { if let Some(n)=count {assert_eq!(ops.len(),n);} }
                println!("{}|{current:?}|{next:?}|{ops:?}",u8::from(trim));
            }
            current=next;
        };
        ORIGINAL_CHECKS
    }
}
