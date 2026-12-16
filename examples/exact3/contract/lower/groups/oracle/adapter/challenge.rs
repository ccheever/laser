// Test builds only. Change the selected result after the native call
// succeeds. Give each decoder a valid alternative, including for edits
// whose normal answer is empty. Other nested calls run unmodified.
thread_local! {
    static CHANGE:std::cell::Cell<Option<u32>>=const {std::cell::Cell::new(None)};
    static HITS:std::cell::Cell<u32>=const {std::cell::Cell::new(0)};
}
pub fn change_answer(op:Option<u32>){
    CHANGE.with(|c|c.set(op));
    HITS.with(|c|c.set(0));
}
pub fn changed_calls()->u32{HITS.with(|c|c.get())}
fn challenged(op:u32,answer:u32,dst:&mut [u8])->u32 {
    if !CHANGE.with(|c|c.get()==Some(op)){return answer}
    HITS.with(|c|c.set(c.get()+1));
    let replacement:&[u8]=match op {
        13|14|22|59|86=>return if answer==0{1}else{0},
        20|43=>return if answer==u32::MAX{0}else{u32::MAX},
        25|26|60|61=>b"probe\0sother\0",
        69|70=>b"=", // keep the author's value
        77=>&[0;4], // no side defaults and no class rows
        82=>{assert_eq!(answer,1);dst[0]^=1;return 1},
        83|84=>b"Eprobe",
        85=>{assert_eq!(dst[0],b'+');dst[3]=b'z';return answer},
        5|7|9|16..=19|21|24|27|28|34|35|38..=41|45..=52|54|55|58|66..=68|
        71..=76|78..=81=>b"",
        _=>return answer^1,
    };
    dst[..replacement.len()].copy_from_slice(replacement);
    replacement.len() as u32
}
