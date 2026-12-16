mod dt_directory;
use std::path::Path;
static SKIP:std::sync::OnceLock<usize>=std::sync::OnceLock::new();
mod original;
mod adapted;
#[allow(unused_imports)] mod bindings {include!("abi/gate.rs");}
use bindings::ffi as dt_ffi;
mod leanrun {
    pub fn project()->std::path::PathBuf{
        std::path::PathBuf::from(std::env::var_os("RUST_TREE").unwrap()).join("semantics")
    }
}
fn hex(s:&[u8])->String{s.iter().map(|b|format!("{b:02x}")).collect()}
fn random(seed:&mut u64)->u8 {
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed>>56) as u8
}
fn frames(name:&str,data:Option<&[u8]>,emit:bool){
    let mut bytes=Vec::new();
    adapted::frame(name,data,&mut bytes);
    let mut want=(name.len() as u64).to_le_bytes().to_vec();
    want.extend(name.as_bytes());
    want.push(data.is_some() as u8);
    if let Some(data)=data {
        want.extend((data.len() as u64).to_le_bytes());
        want.extend(data);
    }
    assert_eq!(want,bytes);
    if emit {
        println!("F\t{}\t{}\t{}\t{}",hex(name.as_bytes()),hex(data.unwrap_or_default()),data.is_some() as u8,hex(&want));
    }
}
fn order(files:&[String],emit:bool){
    let mut want=(0..files.len() as u32).collect::<Vec<_>>();
    want.sort_by_key(|&i|&files[i as usize]);
    assert_eq!(adapted::order(files),want);
    if emit {
        let keys=files.iter().map(|name|format!(":{}",hex(name.as_bytes()))).collect::<String>();
        println!("O\tv{keys}\tv{}",hex(&want.iter().map(|&i|i as u8).collect::<Vec<_>>()));
    }
}
fn main(){
    let rounds=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    if let Some(i)=std::env::args().nth(2) {SKIP.set(i.parse().unwrap()).unwrap();}
    let mut seed=1090;
    for args in [vec![],vec!["--record"],vec!["--refresh"],vec!["--refresh","junk"],vec![""],vec!["--recordx"],vec!["--refrésh"]] {
        let args=args.into_iter().map(str::to_string).collect::<Vec<_>>();
        let mode=original::mode(&args);
        assert_eq!(mode,adapted::mode(&args));
        let code=match mode {Ok((false,false))=>0,Ok((true,false))=>1,Ok((true,true))=>2,_=>3};
        println!("M\t{}\t{}\t{code}",args.len(),hex(args.first().map_or(&[][..],|s|s.as_bytes())));
    }
    assert_eq!(adapted::programs(),original::PROGRAMS);
    for (i,p) in original::PROGRAMS.iter().enumerate(){println!("P\t{i}\t{}",hex(p.as_bytes()));}
    let mut files=vec!["Contract".to_owned(),"difftest/src".into(),"Contract.lean".into(),
                       "lean-toolchain".into(),"lakefile.toml".into(),"lake-manifest.json".into()];
    for name in original::PROGRAMS {
        let path=Path::new("corpus").join(name);
        files.push(path.display().to_string());
        files.push(path.with_extension("test.contract").display().to_string());
    }
    for (i,p) in files.iter().enumerate(){println!("I\t{i}\t{}",hex(p.as_bytes()));}
    order(&files,true);
    order(&[],true);
    order(&["b".into(),"a".into(),"b".into(),"bb".into(),"é".into(),"".into()],true);
    let path=Path::new("copy/expectations.json");
    let baseline=std::fs::read(leanrun::project().join("gate/expectations.json")).unwrap();
    let checksum=std::fs::read(leanrun::project().join("gate/expectations.sha256")).unwrap();
    assert_eq!(adapted::digest(&baseline,true),checksum);
    assert_eq!(adapted::inputs(),original::inputs());
    assert!(original::inputs().is_ok());
    let _=std::fs::remove_dir_all("copy");
    assert_eq!(original::check_checksum(path,&baseline),adapted::check_checksum(path,&baseline));
    adapted::write_record(path,&baseline).unwrap();
    assert!(path.is_file());
    assert_eq!(std::fs::read(path).unwrap(),baseline);
    assert_eq!(std::fs::read(path.with_extension("sha256")).unwrap(),checksum);
    for data in [&baseline[..],&baseline[..baseline.len()/2],b"bad"] {
        assert_eq!(original::check_checksum(path,data),adapted::check_checksum(path,data));
        assert_eq!(original::verify_derivation(path,data),adapted::verify_derivation(path,data));
    }
    for broken in [b"".as_slice(), &checksum[..64],b"invalid\n",b"\xff"] {
        std::fs::write(path.with_extension("sha256"),broken).unwrap();
        assert_eq!(original::verify_derivation(path,&baseline),adapted::verify_derivation(path,&baseline));
    }
    let names=["","b","a","aa","a/b","é","a.b","0","foo/../x","\0","a"];
    for i in 0..rounds {
        let data=(0..i%132).map(|_|random(&mut seed)).collect::<Vec<_>>();
        let want=original::hash(&data);
        assert_eq!(adapted::hash(&data),want);
        let mut check=want.as_bytes().to_vec();
        check.push(10);
        assert!(dt_ffi::dt_gate_checksum(&data,&check).unwrap());
        check[i%65]^=1;
        assert!(!dt_ffi::dt_gate_checksum(&data,&check).unwrap());
        let keys=(0..i%11).map(|_|names[random(&mut seed) as usize%names.len()].to_owned()).collect::<Vec<_>>();
        order(&keys,i<8);
        frames(names[i%names.len()],(i%3!=0).then_some(&data[..]),i<8);
        if matches!(i,0|1|3|54|55|56|63|64|65|119|120|128) {println!("H\t{}\t{want}",hex(&data))}
    }
    eprintln!("inputs {}",original::inputs().unwrap());
}
