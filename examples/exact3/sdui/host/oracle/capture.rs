use exact_sdui_wire::{Profile,Frame,WireError};
thread_local! {
    static FRAMES:std::cell::RefCell<Vec<Vec<u8>>>=const {std::cell::RefCell::new(Vec::new())};
}
fn tap_encode_frame(p:Profile,f:&Frame)->Vec<u8>{
    let b=exact_sdui_wire::encode_frame(p,f);
    FRAMES.with(|x|x.borrow_mut().push(b.clone()));
    b
}
fn tap_try_encode_frame(p:Profile,f:&Frame)->Result<Vec<u8>,WireError>{
    let b=exact_sdui_wire::try_encode_frame(p,f)?;
    FRAMES.with(|x|x.borrow_mut().push(b.clone()));
    Ok(b)
}
fn capture(name:&str,test:fn()){
    use exact_engine_wire::DecodeBudget;
    test();
    let frames=FRAMES.with(|x|x.take());
    println!("// {name} frames {}",frames.len());
    for b in frames {
        let sandbox=b.starts_with(b"X3WD");
        let result=if sandbox {
            exact_sdui_wire::decode_x3wd(&b,&mut DecodeBudget::sandboxed_widget().track())
        } else {
            exact_sdui_wire::decode_x3rs(&b,&mut DecodeBudget::first_party_remote().track())
        };
        let rc=result.err().map_or(0,|e|e as u32+1);
        println!("\tif not sh_fixture(b: {},sandbox: {sandbox},rc: {rc}): return false",literal(&b));
    }
}
fn fixtures(){
    FRAMES.with(|x|x.borrow_mut().clear());
    println!("pub fn test_sh_fixtures() -> bool:");
    hardening_1222::cases();
    scene_projection::cases();
    println!("\treturn true");
}
fn tap_prj(s:&ProjectedScene,kind:u32)->Result<Vec<u8>,WireError>{
    let result=s.to_prj1_bytes(None,0);
    let (rc,hash)=match &result {
        Ok(bytes)=>(0,bytes.iter().fold(0xcbf29ce484222325u64,|h,&b|(h^b as u64).wrapping_mul(0x100000001b3))),
        Err(e)=>(e.clone() as u32+1,0)
    };
    println!("\tif not sh_large_scene(kind: {kind},rc: {rc},hash: {hash}): return false");
    result
}
