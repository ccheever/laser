use crate::k_canvas as k;

pub fn surfaces<'a>(kinds:&[u8], canvas:u8, names:&[k::AppleSpan], text:&[u8],
    has_undrawn:bool, mut resolve:impl FnMut(usize)->&'a str)->Option<&'a str> {
    let mut after=0;
    let mut name="";
    loop {
        match k::apple_canvas_surfaces(kinds,canvas,after,names,text,name.as_bytes(),has_undrawn).unwrap() {
            0=>return None,
            -1=>return Some(name),
            cursor=>{
                after=u32::try_from(cursor).expect("invalid surface cursor");
                name=resolve((after-1) as usize);
            }
        }
    }
}
