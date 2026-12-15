// Host storage and ABI conversion only. The bounded transform listing is at
// most 384 bytes. A borrowed refusal may have any representable length.
pub fn render(tag:u32, code:i32, a:u32, b:u32, detail:&[u8])->(bool,Vec<u8>) {
    let mut text=vec![0;384.max(detail.len())];
    let result=bridge::gv_native_render(tag,code,a,b,detail,&mut text).unwrap();
    assert_eq!(result >> 33,1,"render status");
    text.truncate(result as u32 as usize);
    (result & (1<<32)!=0,text)
}
