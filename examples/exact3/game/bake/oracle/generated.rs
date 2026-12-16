#[test]
fn generated_names(){
    let mut s=String::new();
    let mut seed=1667u32;
    let mut why=[0u8;256];
    let mut total=0usize;
    for i in 0..1_000_000 {
        total+=1;
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        s.clear();
        let base=["vulkan","macos","ios","ios-sim","", "🦀"][(seed%6) as usize];
        s.push_str(base);
        if i%7!=0 {
            s.extend(char::from_u32(seed%0x110000));
            if i%3==0 {s.push('\0');}
            if i%5==0 {s.insert(0,'+');}
        }
        let tag=crate::k::gb_parse(s.as_bytes(),&mut why).unwrap();
        match crate::TargetKind::parse(&s) {
            Ok(t)=>assert_eq!(tag,t as u64,"{i} {s:?}"),
            Err(text)=>{
                assert_eq!(tag>>32,1,"{i} {s:?}");
                assert_eq!(&why[..tag as u32 as usize],text.as_bytes(),"{i} {s:?}")
            }
        }
    }
    std::fs::write(concat!(env!("PORT"),"/name-count"),total.to_string()).unwrap();
}

#[test]
fn generated_table(){
    use crate::{k,ShaderKey,ShaderKeys,Selection,Row};
    let mut keys=ShaderKeys::default();
    let mut bytes=[0;512];
    let mut at=k::rc_bundle_begin(3,&mut bytes).unwrap() as usize;
    for (name,words,source) in [("a",vec![255],"x"),("a",vec![256],"y"),("🌌",vec![],"")]{
        let row=Row::new(ShaderKey([at as u8;32]),source);
        assert_eq!(k::rc_text_digest(source.as_bytes()).unwrap(),row.text);
        at+=k::rc_bundle_append(name.as_bytes(),&words,&row.key.0,row.text,&mut bytes[at..]).unwrap() as usize;
        keys.0.insert(Selection{name:name.into(),words},row);
    }
    assert_eq!(&bytes[..at],keys.encode());
    for end in 0..=at+1 {
        let s=&bytes[..end];
        let tail=ShaderKeys::decode(s).ok().map_or(0,|(_,tail)|end-tail.len());
        assert_eq!(k::rc_bundle_end(s).unwrap() as usize,tail);
    }
}
#[test]
fn generated_wire(){
    use crate::{ShaderKeys,k};
    let mut seed=0x5bad95ddu32;
    let mut sample=[0u8;256];
    let mut count=0usize;
    for i in 0..1_000_000 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut wire=Vec::from(&b"EXGSKEY1"[..]);
        let rows=(seed>>30) as u32;
        wire.extend(rows.to_le_bytes());
        for r in 0..rows{
            let s=match i%5 {0=>"",1=>"\0",2=>"t\n",3=>"💫",_=>"x"};
            wire.extend((s.len() as u32).to_le_bytes());
            wire.extend_from_slice(s.as_bytes());
            wire.extend(1u32.to_le_bytes());
            wire.extend(r.to_le_bytes());
            wire.extend([seed as u8;40]);
        }
        let at=(seed as usize>>5)%wire.len();
        match i%7{
            0=>wire.truncate(at),
            1=>wire[at]=(i>>8) as u8,
            2 if rows!=0=>wire[12..16].fill(255),
            3 if rows!=0=>wire[16]=255,
            4=>wire[8..12].fill(255),
            5=>wire.extend(seed.to_le_bytes()),
            _=>{}
        }
        let n=wire.len();
        sample[..n].copy_from_slice(&wire);
        let answer=ShaderKeys::decode(&sample[..n]).ok().map_or(0,|(_,tail)|n-tail.len());
        assert_eq!(k::rc_bundle_end(&wire).unwrap() as usize,answer,"{i} {wire:?}");
        count+=1;
    }
    std::fs::write(concat!(env!("PORT"),"/wire-count"),count.to_string()).unwrap();
}

#[test]
fn generated_catalog(){
    use crate::k;
    let mut seed=41959u32;
    let mut n=0usize;
    for i in 0..128 {
        let mut store=k::GbStore::default();
        let mut slots=[k::GbEntry::default();32];
        let mut bytes=[0u8;2048];
        let mut rust=crate::CaptureAccumulator::default();
        let source="@compute @workgroup_size(1) fn main() {}";
        // Duplicate compute declarations exercise the stock accumulator.
        let mut decls=Vec::new();
        for j in 0..8 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let name=format!("s{}",seed>>30);
            let wgsl=format!("{source} //{name}");
            let key=crate::shader_key(&wgsl).unwrap();
            let id=k::gb_intern(&mut store,&mut slots,&mut bytes,0,true,wgsl.as_bytes(),&key.0).unwrap();
            decls.push(crate::ComputeShaderDecl{name,words:vec![j],wgsl:wgsl.clone()});
            rust.add_declared_compute("test",&decls[j as usize..]).unwrap();
            assert_eq!(id as usize,rust.by_text[&wgsl],"{i} {j} {wgsl:?}");
            assert_eq!(store.count as usize,rust.modules.len());
            n+=1;
        }
    }
    std::fs::write(concat!(env!("PORT"),"/catalog-count"),n.to_string()).unwrap();
}

#[test]
fn generated_meta() {
    use crate::{BakeReport,TargetKind,k};
    let mut dst=[0;512];
    let mut v=123u64;
    let mut total=0;
    let limits=[0,1,u32::MAX as u64,1<<32,(1<<32)+1,u64::MAX];
    let targets=[TargetKind::Vulkan,TargetKind::MetalMacOs,TargetKind::MetalIos,TargetKind::MetalIosSimulator];
    for i in 0..8192 {
        v=limits.get(i).copied().unwrap_or_else(||v.wrapping_mul(6364136223846793005).wrapping_add(1));
        let report=BakeReport {
            world:"夜\0world\n".into(), target:targets[i%4],
            bundle:Vec::new(), manifest_len:0, bundle_sha256:[v as u8;32],
            manifest_sha256:[(v>>16) as u8;32], key_rows:v as usize,
            shader_count:(!v) as usize, layout_count:v.rotate_left(32) as usize,
        };
        let expected=report.meta_text();
        let n=k::gb_meta(report.world.as_bytes(),report.target as u32,&report.bundle_sha256,
            &report.manifest_sha256,report.key_rows as u64,report.shader_count as u64,
            report.layout_count as u64,&mut dst).unwrap() as usize;
        assert_eq!(&dst[..n],expected.as_bytes());
        total+=1;
    }
    std::fs::write(concat!(env!("PORT"),"/meta-count"),total.to_string()).unwrap();
}
