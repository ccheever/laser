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
    let mut streamed=adapted::header(name,data.is_some(),data.unwrap_or_default().len() as u64);
    if let Some(data)=data {streamed.extend(data);}
    assert_eq!(want,streamed);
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
    for n in [0,1,55,56,63,64,65,127,128,129,65535,65536,65537,131085] {
        let data=(0..n).map(|i|(i%251) as u8).collect::<Vec<_>>();
        let mut want=original::hash(&data).into_bytes();
        assert_eq!(adapted::hash(&data).as_bytes(),want);
        for size in [1,63,64,65,65536] {
            if n>129 && size<63 {continue}
            assert_eq!(adapted::streamed(&data,false,size),want,"size {size}, n {n}");
        }
        want.push(10);
        assert_eq!(adapted::streamed(&data,true,127),want);
        let mut other=data.clone();
        assert!(adapted::same(&data,&other));
        if n>0 {
            other[n-1]^=1;
            assert!(!adapted::same(&data,&other));
            other.pop();
            assert!(!adapted::same(&data,&other));
            assert!(!adapted::same(&other,&data));
        }
    }
    for size in [0,1,1<<32,(1<<32)+7,u64::MAX] {
        let mut want=1u64.to_le_bytes().to_vec();
        want.extend([b'X',1]);want.extend(size.to_le_bytes());
        assert_eq!(adapted::header("X",true,size),want);
    }
    if rounds>=1_000_000 {adapted::wide_check();}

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
    let large=vec![42u8;131077];
    adapted::write_record(path,&large).unwrap();
    assert_eq!(original::verify_derivation(path,&large),Ok(()));
    assert_eq!(adapted::verify_derivation(path,&large),Ok(()));
    let mut changed=large.clone();
    changed[131076]^=1;
    assert_eq!(original::verify_derivation(path,&changed),adapted::verify_derivation(path,&changed));
    std::fs::write(path.with_extension("sha256"),vec![b'a';65537]).unwrap();
    assert_eq!(original::check_checksum(path,&baseline),adapted::check_checksum(path,&baseline));
    let names=["","b","a","aa","a/b","é","a.b","0","foo/../x","\0","a"];
    for i in 0..rounds {
        let data=(0..i%132).map(|_|random(&mut seed)).collect::<Vec<_>>();
        let want=original::hash(&data);
        assert_eq!(adapted::hash(&data),want);
        let split=1+i%67;
        assert_eq!(adapted::streamed(&data,false,split),want.as_bytes(),"{split} {data:?}");
        let other=if i%3==0 {&data[..]}else{&data[..i%data.len().max(1)]};
        assert_eq!(adapted::same(&data,other),data==other);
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
