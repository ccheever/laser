use crate::{dt_ffi as k,dt_pack,script::{Case,Scripted}};
use std::{path::{Path,PathBuf},os::unix::ffi::{OsStrExt,OsStringExt}};

fn companion(file:&Path, checking:bool)->Option<PathBuf> {
    let path=file.as_os_str().as_bytes();
    let n=k::dt_sidecar_path(path,checking,&mut []).unwrap();
    if n==u64::MAX {return None}
    let mut bytes=vec![0;n as usize];
    k::dt_sidecar_path(path,checking,&mut bytes).unwrap();
    Some(PathBuf::from(std::ffi::OsString::from_vec(bytes)))
}

fn load(file:&Path,checking:bool)->Result<Option<(PathBuf,String)>,String> {
    let Some(path)=companion(file,checking) else {return Ok(None)};
    let mut op=0;
    let mut exists=false;
    let mut bytes=vec![];
    loop {
        op=k::dt_sidecar_load(op,exists,&bytes).unwrap();
        match op {
            0=>return Ok(None),
            1=>exists=path.is_file(),
            2=>bytes=std::fs::read(&path).map_err(|e|e.to_string())?,
            3=>return Ok(Some((path,String::from_utf8(bytes).unwrap()))),
            4=>return Err("stream did not contain valid UTF-8".into()),
            _=>unreachable!(),
        }
    }
}

fn directive(source:&str,refused:bool)->Vec<u64> {
    let n=k::dt_sidecar_directive(source.as_bytes(),refused,&mut []).unwrap();
    let mut spans=vec![0;n as usize];
    k::dt_sidecar_directive(source.as_bytes(),refused,&mut spans).unwrap();
    spans
}
fn value(source:&str,span:u64)->&str {
    &source[(span>>32) as usize..span as u32 as usize]
}

pub(crate) fn cases(file:&Path,name:&str,source:&str)->Result<Option<Vec<Scripted>>,String>{
    let Some((test_file,text))=load(file,false)? else {return Ok(None)};
    let properties=contract::properties(&text).map_err(|e|e.to_string())?;
    let checked=contract::check_properties_path(file,&properties);
    let ok=checked.is_ok();
    let errors=checked.err().unwrap_or_default();
    let (msgs,ends)=dt_pack(&errors.iter().map(|e|e.message.clone()).collect::<Vec<_>>());
    let refused=directive(source,true);
    let display=||errors.iter().map(ToString::to_string).collect::<Vec<_>>().join("; ");
    match k::dt_sidecar_checked(source.as_bytes(),&refused,ok,msgs.as_bytes(),&ends).unwrap() {
        0=>{},
        1=>return Err(format!("{}: {}",test_file.display(),display())),
        2=>return Err(format!("{}: expected a property read refusal containing {:?}",file.display(),value(source,refused[0]))),
        3=>return Err(format!("{}: expected {:?}; got {errors:?}",file.display(),value(source,refused[0]))),
        4=>{
            println!("PROPERTY REFUSED {}: {} (expected)",test_file.display(),display());
            return Ok(Some(vec![]))
        }
        _=>unreachable!(),
    }
    let tests=contract::tests(&text).map_err(|e|e.to_string())?;
    let mut out=vec![];
    loop {
        match k::dt_sidecar_tests(tests.len().try_into().unwrap(),out.len().try_into().unwrap()).unwrap() {
            0=>return Ok(Some(out)),
            1=>out.push(crate::explore(name,source,Some(file))),
            2=>out.push(crate::script::test_case(name,source,Some(file),&tests[out.len()],None)?),
            _=>unreachable!(),
        }
    }
}

pub(crate) fn check(case:&Case,observation:&[String],announce:bool)->Result<(),String> {
    let file=case.path.as_deref().unwrap_or(Path::new(""));
    let Some((_,text))=load(file,true)? else {return Ok(())};
    let properties=contract::properties(&text).map_err(|e|e.to_string())?;
    let report=crate::property::evaluate(&properties,observation);
    let expected=directive(&case.source,false);
    let failures=&report.failures;
    let (names,ends)=dt_pack(&failures.iter().map(|f|properties[f.property].name.clone()).collect::<Vec<_>>());
    let mut info=[0;2];
    let mut rows=vec![0;expected.len()];
    let status=k::dt_sidecar_report(case.source.as_bytes(),&expected,names.as_bytes(),&ends,announce,&mut rows,&mut info).unwrap();
    for &idx in &rows[..info[0] as usize] {
        let f=&failures[idx as usize];
        let name=&properties[f.property].name;
        println!("PROPERTY {name:?} is false at step {}: {} (expected; {})",f.step,f.observed,case.name);
    }
    let i=info[1] as usize;
    match status {
        0=>Ok(()),
        1=>Err(format!("property {:?} was expected false but was not falsified",value(&case.source,expected[i]))),
        2=>{
            let f=&failures[i];
            Err(format!("PROPERTY {:?} is false at step {}: {}",properties[f.property].name,f.step,f.observed))
        }
        _=>unreachable!(),
    }
}
