mod k {include!(env!("ABI"));}
fn main(){
    let mut dst=[0u8;512];
    let mut status=[99];
    let size=k::web_viewport_emit(0,0,0,b"",b"",&[],&mut status,&mut dst).unwrap();
    assert_eq!(status[0],0);
    assert_eq!(&dst[..size as usize],include_bytes!(env!("ADOPTION")));
}
