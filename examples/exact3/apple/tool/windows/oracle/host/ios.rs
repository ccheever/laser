mod k {include!("abi/host.rs");}
use std::fs;
fn order(apply:&str,recycle:&str)->Option<bool>{
    let (_,remove_body)=apply.split_once("func remove(_ id: UInt32)")?;
    let remove_body=remove_body.split_once("func platformFont(").map_or(remove_body,|(head,_)|head);
    let prep=remove_body.find("prepareExitMotionHook(")?;
    let cancel_img=remove_body.find("cancelImage()")?;
    let retire_nav=remove_body.find("retireNavigationView(")?;
    let retire_motion=remove_body.find("retireMotionHook(")?;
    Some(prep<cancel_img && prep<retire_nav && retire_nav<retire_motion &&
         !recycle.contains("layer.removeAllAnimations()") && recycle.contains("resetPooledLayerMotion("))
}
fn main(){
    if std::env::args().nth(1).unwrap()=="products" {
        for (i,path) in std::env::args().skip(2).enumerate(){
            assert!(k::at_windows_motion_symbols((i/2) as u32,i%2==1,&fs::read(&path).unwrap()).unwrap(),"{path}");
        }
        return
    }
    let root=std::path::PathBuf::from(std::env::var("RUST_TREE").unwrap()).join("apple/swift");
    assert!(k::at_windows_remove_order(&fs::read(root.join("ApplierApply.swift")).unwrap(),&fs::read(root.join("RowRecycle.swift")).unwrap()).unwrap());
    let hooks=["func remove(_ id: UInt32)","prepareExitMotionHook(","cancelImage()","retireNavigationView(","retireMotionHook(","func platformFont("];
    let keys=["MotionHost","MotionWire","syncMotionApplyHook","reapplyMotionTransformsHook","prepareExitMotionHook","retireMotionHook","resetPooledLayerMotion",
        "MotionAnimSpec","CAKeyframeAnimation","UIAccessibilityIsReduceMotionEnabled"];
    let mut seed=0x487063b1u32;
    let mut count=0;
    let mut ordered=0;
    for i in 0..std::env::args().nth(1).unwrap().parse::<usize>().unwrap(){
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut parts=hooks;
        parts.swap(seed as usize%6,(seed>>4)as usize%6);
        if seed&256!=0 {parts[(seed>>9)as usize%6]=""}
        let apply=parts.join("\n\0");
        let recycle=match (seed>>13)%3 {0=>"",1=>"resetPooledLayerMotion(",_=>"layer.removeAllAnimations()resetPooledLayerMotion("};
        let expected=order(&apply,recycle).unwrap_or(false);
        assert_eq!(k::at_windows_remove_order(apply.as_bytes(),recycle.as_bytes()).unwrap(),expected,"{apply:?} {recycle:?}");
        if expected{ordered+=1}
        let enabled=seed&32768!=0;
        let kind=(seed>>16)%3;
        let mut s=String::from(if seed&262144==0 {"MOTION_PROBE_OK"}else{""});
        for (j,key) in keys.iter().enumerate(){if seed&(1<<(19+j))!=0{s.push_str("\r\n");s.push_str(key)}}
        let has=|key:&&str|s.lines().any(|l|l.contains(key));
        let pass=match (enabled,kind){
            (true,1)=>keys[8..].iter().all(has),(true,_)=>keys[..2].iter().all(has),
            (false,0)=>!keys[..7].iter().any(has),_=>!keys[..2].iter().chain(&keys[7..]).any(has)
        };
        let mut raw=s.as_bytes().to_vec();
        raw.push(i as u8);
        assert_eq!(k::at_windows_motion_symbols(kind,enabled,&raw).unwrap(),pass,"{kind} {enabled} {raw:?}");
        assert_eq!(k::at_windows_motion_verdict(enabled,&raw).unwrap(),enabled&&String::from_utf8_lossy(&raw).contains("MOTION_PROBE_OK"),"{raw:?}");
        count+=1
    }
    println!("{{\"generated\":{count},\"ordered\":{ordered}}}");
}
