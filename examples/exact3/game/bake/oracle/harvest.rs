use super::*;
fn literal(s:&[u8])->String {
    let escaped=s.iter().map(|b|format!("\\x{b:02x}")).collect::<String>();
    format!("b\"{escaped}\"")
}
#[test]
fn vectors(){
    let mut long_cases=Vec::new();
    for len in [4096,4097,8192,8193,16384]{
        let world=if len<4100{"x".repeat(len)}else{"x".repeat(4095)+"夜\0"+&"z".repeat(len-4099)};
        long_cases.extend(TargetKind::parse(&world).unwrap_err().into_bytes());
        let report=BakeReport{world:world.clone(),target:TargetKind::Vulkan,bundle:vec![],manifest_len:0,
            bundle_sha256:[0;32],manifest_sha256:[255;32],key_rows:usize::MAX,shader_count:1,layout_count:0};
        long_cases.extend(report.meta_text().into_bytes());
        let path=Path::new(env!("PORT")).join("long.meta");
        write_none_meta(&path,&world,report.target).unwrap();
        long_cases.extend(std::fs::read(path).unwrap());
    }
    std::fs::write(Path::new(env!("PORT")).join("long-results"),long_cases).unwrap();
    let mut v=String::new();
    for (i,s) in ["vulkan","macos","ios","ios-sim","ios-simx","IOS","", "🦀","ios\0","vulkan\n"].into_iter().enumerate(){
        writeln!(v,"pub fn test_target_{i}() -> bool:\n\tvar d:FixedArray[u8,384]=fixed_new()\n\tlet tag=gb_parse(name:{},edit why:d.as_mut_slice())",literal(s.as_bytes())).unwrap();
        match TargetKind::parse(s){
            Err(why)=>{
                writeln!(v,"\treturn tag=={} and d.as_slice().eq_at(0,{})",(1u64<<32)+why.len() as u64,literal(why.as_bytes())).unwrap();
            }
            Ok(t)=>{
                let metal=t.metal_target().map_or(u32::MAX,|m|m as u32);
                let report=BakeReport{world:"greybox".into(),target:t,bundle:vec![],manifest_len:0,bundle_sha256:sha256(s.as_bytes()),manifest_sha256:sha256(b"drift"),key_rows:17,shader_count:11,layout_count:21};
                let meta=report.meta_text();
                let dir=Path::new(env!("VECTORS")).parent().unwrap().join("artifacts");
                let path=dir.join("sub/world.meta");
                write_none_meta(&path,"夜",t).unwrap();
                let none=std::fs::read(&path).unwrap();
                writeln!(v,"\tlet len=gb_none(world:{},target:{i},edit dst:d.as_mut_slice())",literal("夜".as_bytes())).unwrap();
                writeln!(v,"\tif len!={} or not d.as_slice().eq_at(0,{}): return false",none.len(),literal(&none)).unwrap();
                write_meta(&path,&report).unwrap();
                assert_eq!(std::fs::read(&path).unwrap(),meta.as_bytes());
                assert!(write_bundle(&path.join("child"),&report).unwrap_err().starts_with("create directory "));
                assert!(write_bundle(&dir,&report).unwrap_err().starts_with("rename "));
                assert!(!dir.with_file_name(format!(".artifacts.tmp.{}",std::process::id())).exists());
                let temp=path.with_file_name(format!(".world.meta.tmp.{}",std::process::id()));
                std::fs::create_dir(&temp).unwrap();
                assert!(write_bundle(&path,&report).unwrap_err().starts_with("write "));
                std::fs::remove_dir(temp).unwrap();
                write_bundle(&path,&report).unwrap();
                assert_eq!(std::fs::read(&path).unwrap(),report.bundle);
                writeln!(v,"\tif tag!={i} or gb_caps({i})!={} or gb_format({i})!={} or gb_metal({i})!={metal}: return false",t.capabilities().0,t.target_format() as u32).unwrap();
                writeln!(v,"\tvar digest:FixedArray[u8,32]=fixed_new()\n\tif gm_sha256(s:{},edit dst:digest.as_mut_slice())!=32: return false",literal(s.as_bytes())).unwrap();
                writeln!(v,"\tlet n=gb_meta(world:b\"greybox\",target:{i},bundle:digest.as_slice(),manifest:{},keys:17,shaders:11,layouts:21,edit dst:d.as_mut_slice())",literal(&report.manifest_sha256)).unwrap();
                writeln!(v,"\treturn n=={} and d.as_slice().eq_at(0,{})",meta.len(),literal(meta.as_bytes())).unwrap();
            }
        }
    }
    let vs="@vertex fn vs() -> @builtin(position) vec4<f32> { return vec4<f32>(0.0); }";
    let cs="@compute @workgroup_size(1) fn main() {}";
    for (i,(text,render,layouts)) in [(vs,true,false),(cs,true,true),(vs,true,true),(vs,false,false),(cs,false,false),("bad",false,false),("bad",true,true)].into_iter().enumerate(){
        let mut table=ShaderKeys::default();
        let result=if render{add_render_keys(&mut table,"test",&[RenderShaderDecl{name:"test".into(),wgsl:text.into(),words:vec![7],layouts:if layouts{vec![vec![]]}else{vec![]}}])}else{add_compute_keys(&mut table,"test",&[ComputeShaderDecl{name:"test".into(),words:vec![7],wgsl:text.into()}])};
        let answer=match result{Ok(())=>0,Err(s) if s.contains("at least one")=>1,Err(s) if s.contains("failed reflection")=>2,Err(s) if s.contains("no @vertex")=>3,Err(s) if s.contains("no @compute")=>4,Err(s)=>panic!("{s}")};
        writeln!(v,"pub fn test_decl_{i}() -> bool:\n\treturn gb_declare(render:{render},layouts:{layouts},reflected:{},vertex:{},compute:{})=={answer}",text!="bad",text==vs,text==cs).unwrap();
    }
    let mut seed=99u32;
    for i in 0..12 {
        let mut rows=vec![];
        let mut keys=vec![];
        for _ in 0..i {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let key=(seed>>30) as u8;
            keys.push(key);
            rows.push((key,(seed>>28) as u8));
        }
        let k:Vec<_>=keys.iter().flat_map(|x|[*x;32]).collect();
        let p:Vec<_>=rows.iter().flat_map(|(x,y)|[ *x;32].into_iter().chain([*y;32])).collect();
        let unique=keys.iter().collect::<BTreeSet<_>>().len();
        let pairs=rows.iter().collect::<BTreeSet<_>>().len();
        let missing=(0u8..4).position(|x|!keys.contains(&x)).unwrap_or(4);
        writeln!(v,"pub fn test_sets_{i}() -> bool:\n\tlet keys={}\n\tlet pairs={}",literal(&k),literal(&p)).unwrap();
        writeln!(v,"\tif gb_missing(expected:{},actual:keys,width:32)!={missing}: return false",literal(&(0u8..4).flat_map(|x|[x;32]).collect::<Vec<_>>())).unwrap();
        for (target,shaders,layouts) in [(0,i,pairs),(2,unique,i)] {
            writeln!(v,"\tif gb_count(target:{target},keys:,pairs:,layouts:false)!={shaders}: return false\n\tif gb_count(target:{target},keys:,pairs:,layouts:true)!={layouts}: return false").unwrap();
        }
        writeln!(v,"\treturn true").unwrap();
    }
    std::fs::write(env!("VECTORS"),v).unwrap();
}
