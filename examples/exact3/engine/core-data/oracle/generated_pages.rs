// This probe lives beside the original projection tests in the scratch
// crate to reuse their validated plan and private View implementation.
#[test]
fn cd_generated_pages() {
    extern crate cd_bridge as k;
    let p=plan(false);
    let (mut rows,base,pages,resources,types,fields)=crate::cd_projection(&p);
    let cache=Cache::new(&p,0);
    let view=&cache.views[&0];
    let mut seed=0x6743_12a5_bffe_0101u64;
    let mut accepted=[0usize;3];
    let mut code=Vec::new();
    let mut dst=[0u8;256];
    let mut out=[0u32;4];
    let mut total=0;
    for i in 0..1_000_000 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let r=(seed>>32) as usize;
        code.clear();
        code.extend_from_slice(&base);
        let j=r%base.len();
        match i%6 {
            0=>code[j]=(i/6) as u8,
            1=>code.truncate(j),
            2=>code.extend(seed.to_le_bytes()),
            3=>code[1..5].copy_from_slice(&(r as u32).to_le_bytes()),
            4=>code[14..16].copy_from_slice(&(r as u16).to_le_bytes()),
            _=>{}
        }
        rows[1]=code.len() as u32;
        let expected=page_projection(&p,&code);
        let result=k::cd_derive(&rows,&code,0,&pages,&resources,&types,&fields,&mut out).unwrap();
        assert_eq!(result,u32::from(expected.is_some()),"derive {i} {code:?}");
        if let Some(ref v)=expected {
            assert_eq!(out,[v.resource as u32,v.field as u32,v.item.0,v.pc as u32],"view {i} {code:?}");
            accepted[0]+=1;
        }
        let landing=k::cd_landing(&code,&rows,&base,&pages,&resources,&types,&fields).unwrap();
        assert_eq!(landing,expected.map_or(u64::MAX,|v|((v.resource as u64)<<32)|v.field as u64),"landing {i} {code:?}");

        let value=Value::Number(f64::from_bits(if i%13==0 {f64::INFINITY.to_bits()} else {seed}));
        let items=Value::list(vec![value;r%4]);
        let page=Value::record(vec![items,Value::NONE]);
        let aggregate=Value::list(vec![page;(r>>4)%4]);
        let mut wire=aggregate.to_bytes();
        let valid=crate::finite(&aggregate);
        assert_eq!(k::cd_finite(&wire).unwrap(),valid,"finite {i} {wire:?}");
        assert_eq!(k::cd_first_invalid(&[wire.len() as u32],&wire).unwrap(),if valid {u32::MAX}else{0},"arg {i} {wire:?}");
        accepted[1]+=usize::from(valid);
        let damaged=i%4==0;
        if damaged {wire.pop();}
        let n=k::cd_collect_projection(&wire,0,&mut dst).unwrap();
        if let Ok(decoded)=Value::from_bytes(&wire) {
            assert!(valid && !damaged);
            let flat=view.collect(&decoded).to_bytes();
            assert_eq!(flat,&dst[..n as usize],"items {i} {wire:?}");
            accepted[2]+=1;
        } else {
            assert!(!valid || damaged);
            assert_eq!(n,0,"truncated {i} {wire:?}");

        }
        total+=1;
    }
    for (name,index) in [("derive",0),("landing",0),("finite",1),("arguments",1),("collect",2)] {
        println!("GENERATED {name} {total} {}",accepted[index]);
    }
}
