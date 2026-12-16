include!(env!("TINY_ABI"));
include!("../schedule.rs");
fn main(){
    cases(|a,b,w,h|{
        let d=ffi::gnp_diff(a,b,w,h).unwrap();
        [d.valid as u32,d.count,d.largest,d.left,d.top,d.right,d.bottom,d.first,d.ours,d.theirs]
    },|site,during,limit,losses,attach,shown,interleaved|{
        ffi::gnp_fault(site as u32,during as u32,limit,losses,attach,shown,interleaved).unwrap()
    })
}
