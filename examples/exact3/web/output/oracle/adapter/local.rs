// Raise the panic only after the K call released its private allocations.
fn bounds(count:u64)->! {
    panic!("index out of bounds: the len is {count} but the index is {count}");
}
fn checked(n:i64,dst:&[u8])->Result<(),String>{
    if n==0 {Ok(())} else {Err(String::from_utf8(dst[..usize::try_from(n).unwrap()].to_vec()).unwrap())}
}
// One input loan and three opaque rows. Only K chooses byte and row
// offsets, allocates logical rows and interprets the returned data.
fn parts(script:&str,chunk:usize)->Result<(),String>{
    let mut st=[0u64;20];
    let mut rows:Vec<[u64;5]>=Vec::new();
    let mut dst=[0;128];
    loop {
        let i=usize::try_from(st[0]).unwrap();
        let at=usize::try_from(st[1]).unwrap();
        let end=at.saturating_add(chunk).min(script.len());
        if rows.len()<i+3 { rows.resize(i+3,[0;5]); }
        let row=rows[i..i+3].as_flattened_mut();
        match web_output_k::web_local_delivery_part(&script.as_bytes()[at..end],
                end==script.len(),&mut st,row,&mut dst).unwrap(){
            -4=>continue,
            -3=>bounds(st[3]),
            n=>return checked(n,&dst),
        }
    }
}
pub(super) fn check(script: &str) -> Result<(), String> {
    const CHUNK:usize=8*1024*1024;
    if script.len()>CHUNK {return parts(script,CHUNK)}
    let mut dst=[0;128];
    let n=web_output_k::web_local_delivery_check(script.as_bytes(),&mut dst).unwrap();
    if n<=-3 {bounds((-3-n) as u64)}
    checked(n,&dst)
}
