// Compare the stock public function with the same K boundary as the adapter.
// The two complete pool/directory layouts come from newly compiled plans.
#[link(name="admit",kind="static")]
#[link(name="apple",kind="static")]
extern "C" {}
fn main() {
    use exact_apple_session::links::Registry;
    const MASK:u128 = exact_core_link::dynamic_images(exact_core_plan::StyleColumn::Web).admitted_tables_mask();
    let registry=Registry::core();
    let layouts = [include_bytes!("page.bin").as_slice(),include_bytes!("seek.bin").as_slice()];
    let mut seed=0x9134c2d7u32;
    let mut next=|| {seed ^= seed<<13; seed ^= seed>>17; seed ^= seed<<5; seed as usize};
    let mut accepted=0;
    let mut missing=0;
    let mut rejected=0;
    let mut data=Vec::new();
    for i in 0..1_000_000 {
        data.clear();
        let base=layouts[next()%2];
        let n=base.len();
        let cut=next()%(n+1);
        match i%32 {
            0 => data.extend_from_slice(base),
            1..=3 => data.extend_from_slice(&base[..cut]),
            4 => {data.extend_from_slice(base); data.extend_from_slice(&[i as u8,0,255]);}
            5 => {data.extend_from_slice(&base[..cut]); data.extend_from_slice(&layouts[1][..next()%layouts[1].len()]);}
            6..=10 => {
                data.extend_from_slice(base);
                let j=next()%n;
                data[j]=(i/32) as u8;
                if i%32==6 { data[j..(j+4).min(n)].fill(255); }
            }
            11..=19 => {
                data.extend_from_slice(base);
                let j=next()%64;
                data[j..j+4].copy_from_slice(&(next() as u32).to_le_bytes());
            }
            _ => {
                data.extend_from_slice(&base[..next()%11]);
                for _ in 0..next()%96 { data.push(next() as u8); }
            }
        }
        let expected=registry.check_session_bytes(&data);
        let actual=apple_wire::check(&data,MASK).and_then(|code| {
            if code==0 { accepted+=1; return Ok(()) }
            missing+=1;
            let mut out=[0;128];
            let n=apple_k::apple_links_diagnostic(code,&mut out).unwrap();
            Err(String::from_utf8(out[..n as usize].to_vec()).unwrap())
        });
        if expected != actual {
            std::fs::write("first-mismatch.bin",&data).unwrap();
            panic!("case {i} input {data:?}, Rust {expected:?}, K {actual:?}");
        }
        if i+1>accepted+missing+rejected { rejected+=1; }
    }
    println!("{{\"seed\":{},\"accepted\":{accepted},\"missing_seek\":{missing},\"refused\":{rejected}}}",0x9134c2d7u32);
}
