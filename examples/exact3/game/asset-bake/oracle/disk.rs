use crate::hex;
use exact_game_asset_bake::{Made, Seed, Seeds, prepare_dir, write_dir_between};
use std::{fs, path::PathBuf};

// Drive the public two-step API. Observe callback order, committed
// records, stale temporary files, memo bytes and delivery names.
pub fn harvest() {
    let root=PathBuf::from(std::env::var_os("S").unwrap()).join("disk");
    for (i,(seed,bit)) in [
        (None,0),(Some(Seed::RecordTrusted),16),(Some(Seed::SharedPart),1),
        (Some(Seed::Unlocked),2),(Some(Seed::LeftoversKept),4),
        (Some(Seed::CleanupEntryError),8),(None,0),(None,0),(None,0),(None,0)
    ].into_iter().enumerate() {
        let dir=root.join(i.to_string());
        if dir.exists(){fs::remove_dir_all(&dir).unwrap();}
        let assets=dir.join("assets");
        let out=dir.join("out");
        let records=out.join("records");
        fs::create_dir_all(&assets).unwrap();
        fs::create_dir_all(&records).unwrap();
        fs::write(out.join("old.part"),b"").unwrap();
        fs::write(records.join("r.part"),b"").unwrap();
        fs::write(out.join("model-clips"),b"").unwrap();
        let seeds=seed.map(Seeds::seeded).unwrap_or_default();
        let mut prepared=prepare_dir(&assets,&out,vec![],vec![],60,seeds).unwrap();
        let baked=&mut prepared.baked;
        if i==9 {
            use exact_game_clips::{Clip,Kind,Key};
            baked.clips.push(Clip::build("test/loop",1).channel("frame",Kind::Frame,vec![Key::step(0,0i32)]).finish().unwrap());
        }
        baked.records=vec![(u64::MAX,(&b"X"[..]).into()),(0,b"Y".as_slice().into()),(1,b"Z".as_slice().into())];
        baked.memo.0.insert(0x100000002,Made{digest:u64::MAX,source:[43,987],record:b"X".as_slice().into(),clips:vec![]});
        fs::write(records.join("ffffffffffffffff"),b"X").unwrap();
        fs::write(records.join("0000000000000000"),b"y").unwrap();
        let lock=(i==6).then(||fs::File::create(out.join(".lock")).unwrap());
        if let Some(f)=lock.as_ref(){f.try_lock().unwrap();}
        if i==7 {fs::create_dir(out.join("facts")).unwrap();}
        if i==8 {fs::remove_file(out.join("old.part")).unwrap();fs::create_dir(out.join("bad.part")).unwrap();}
        let mut trace=Vec::new();
        let result=write_dir_between(&out,prepared,&mut |path| {
            let name=path.strip_prefix(&out).unwrap().to_str().unwrap();
            let mut part=path.as_os_str().to_owned();
            if bit!=1 {part.push(format!(".{}-{}",std::process::id(),trace.iter().filter(|&&v|v==0).count()+1));}
            part.push(".part");
            assert!(std::path::Path::new(&part).is_file());
            trace.extend_from_slice(name.as_bytes());
            trace.push(0);
        });
        let mut observation=vec![out.join("old.part").exists() as u8,records.join("r.part").exists() as u8,out.join("model-clips").exists() as u8];
        match result {
            Ok(r)=>{
                observation.push(0);
                observation.push(r.written as u8);
                observation.extend(fs::read(out.join("memo")).unwrap());
                observation.extend(fs::read(out.join("runtime-files")).unwrap());
            }
            Err(e)=>{
                assert_eq!(e.len(),1);
                observation.push(if e[0].contains("another bake"){2}else if e[0].contains("seeded"){3}else{1});
            }
        }
        println!("disk {i} {bit} {} {}",hex(&trace),hex(&observation));
    }
}

pub fn directory(){
    use exact_game_asset_bake::bake_dir;
    let root=PathBuf::from(std::env::var_os("S").unwrap()).join("preparation");
    for publish in [false,true]{
        for mode in 0..4{
            let dir=root.join(format!("{publish}-{mode}"));
            if dir.exists(){fs::remove_dir_all(&dir).unwrap();}
            let assets=dir.join("assets");
            let out=dir.join("out");
            fs::create_dir_all(&assets).unwrap();
            let mut seeds=Seeds::default();
            if mode==1{seeds=Seeds::seeded(Seed::WalkEntryError);}
            if mode==2{fs::write(assets.join("manifest"),[0xff]).unwrap();}
            let lock=if mode==3{
                fs::create_dir_all(&out).unwrap();
                let f=fs::File::create(out.join(".lock")).unwrap();
                f.try_lock().unwrap();
                Some(f)
            }else{None};
            let result=if publish{
                bake_dir(&assets,&out,vec![],vec![],60,seeds).map(|_|())
            }else{
                prepare_dir(&assets,&out,vec![],vec![],60,seeds).map(|_|())
            };
            drop(lock);
            let mut failure=0;
            if let Err(errors)=result{
                assert_eq!(errors.len(),1);
                let reason=&errors[0];
                let (code,path)=if reason.contains("another bake"){failure=4;(2,out.join(".lock"))}
                    else if reason.contains("seeded directory"){failure=1;(3,assets.clone())}
                    else{assert!(reason.contains("UTF-8"));failure=3;(0,assets.clone())};
                if code!=0{
                    let suffix=reason.strip_prefix(&path.display().to_string()).unwrap();
                    println!("ioissue {code} {} {}",hex(b"assets"),hex(format!("assets{suffix}").as_bytes()));
                }
            }
            println!("directory {publish} {failure} {}",out.join("catalogue").exists());
        }
    }
}
