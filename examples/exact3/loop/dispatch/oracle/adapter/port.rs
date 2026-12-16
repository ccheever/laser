use super::*;
pub(super) mod binding { include!("dispatch.rs"); }
mod sha { include!("digest.rs"); }
use binding::ffi::*;
include!("catalog.rs");
pub(super) fn hit(operation: &str) {
    use std::io::Write;
    if let Some(path)=std::env::var_os("LO_DISPATCH_LOG") {
        let mut file=std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
        let name=std::thread::current();
        let line=format!("{}\t{operation}\n",name.name().unwrap_or("worker"));
        file.write_all(line.as_bytes()).unwrap();
    }
    assert_ne!(std::env::var("LO_DISPATCH_BYPASS").as_deref(),Ok(operation),"disabled dispatch operation");
}
fn string(mut dst:Vec<u8>,n:u32)->String {
    assert!(n as usize<=dst.len());
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
pub(super) fn label(tier:Tier,dir:bool,subset:bool,count:usize,full:usize)->String {
    let mut dst=vec![0;96];
    let n=lo_dispatch_text(tier as u32,dir,subset,count.try_into().unwrap(),full.try_into().unwrap(),&mut dst).unwrap();
    hit("label");
    string(dst,n)
}
pub(super) fn processor(counts:&str)->ProcessorClass {
    let tag=lo_dispatch_processor(counts.as_bytes()).unwrap();
    hit("processor");
    [ProcessorClass::PerformanceMajority,ProcessorClass::Uncalibrated][tag as usize]
}
pub(super) fn worker_error(reason:String)->String {
    let mut dst=vec![0;reason.len()+100];
    let n=lo_dispatch_worker_error(reason.as_bytes(),&mut dst).unwrap();
    hit("worker");
    string(dst,n)
}
pub(super) fn commands(units:&Units,host:u32,tier:Tier)->Vec<Command> {
    let (w,mut text)=catalog(units);
    let mut titles=vec![];
    let mut strings=vec![];
    for i in 0..units.units.len()+3 {
        let u=i.checked_sub(3).map(|ix|&units.units[ix]);
        let prepare=u.and_then(|x|x.prepare.as_deref());
        let check=u.map_or("",|x|&x.check);
        let mut dst=vec![0;check.len()+prepare.unwrap_or("").len()+96];
        let n=lo_dispatch_command(i.try_into().unwrap(),prepare.is_some(),prepare.unwrap_or("").as_bytes(),check.as_bytes(),&mut dst).unwrap();
        let s=string(dst,n);
        titles.push(put(&mut text,&s));
        strings.push(s);
    }
    let mut dst=vec![0;6+3*units.units.len()];
    let n=lo_dispatch_commands(&w,&text,&titles,host,tier as u32,&mut dst).unwrap() as usize;
    hit("commands");
    let mut result=vec![];
    let mut rows=&dst[..n];
    while !rows.is_empty() {
        let size=rows[1] as usize;
        let ids=rows[2..2+size].iter().map(|&i|units.units[i as usize].id.clone()).collect();
        result.push(Command{command:strings[rows[0] as usize].clone(),units:ids,..Default::default()});
        rows=&rows[2+size..];
    }
    result
}
pub(super) fn limits(command:&Command,unit:Option<&crate::units::Unit>,recorded:&Timings)->Limits {
    let t=recorded.get(timings::identity(command.command.as_str(),unit));
    let mut dst=[0;2];
    assert!(lo_dispatch_limits(unit.and_then(|u|u.hourly_seconds).unwrap_or_default(),
        t.map_or(0.0,|t|t.seconds),t.map_or(0.0,|t|t.build_seconds),
        t.is_some_and(|t|t.evidence==timings::Evidence::Measured),
        unit.is_some_and(|u|u.publishes.is_some()),
        unit.is_some_and(|u|u.exclusive.iter().any(|r|r=="build:apple-catalogue")),&mut dst).unwrap());
    hit("limits");
    Limits{prepare:Duration::from_nanos(dst[0]),run:Duration::from_nanos(dst[1])}
}
pub(super) fn stem(revision:&str,units:&[String])->String {
    let mut text=vec![];
    let ids:Vec<_>=units.iter().map(|s|put(&mut text,s)).collect();
    let mut scratch=vec![0;text.len()+ids.len()*8];
    let n=lo_dispatch_stem_input(&text,&ids,&mut scratch).unwrap();
    let mut hash=[0;32];
    assert_eq!(sha::ffi::base_sha256(&scratch[..n as usize],&mut hash).unwrap(),32);
    let mut dst=vec![0;revision.len()+17];
    let n=lo_dispatch_stem(revision.as_bytes(),&hash,&mut dst).unwrap();
    hit("stem");
    string(dst,n)
}
pub(super) fn closure(after:&[Vec<usize>],selected:impl Iterator<Item=usize>,mut visit:impl FnMut())->Vec<bool> {
    let mut edges=vec![];
    let rows:Vec<_>=after.iter().map(|list|{
        let span=(edges.len() as u64)<<32 | list.len() as u64;
        edges.extend(list.iter().map(|&i|u32::try_from(i).unwrap()));
        span
    }).collect();
    let seeds:Vec<_>=selected.map(|i|u32::try_from(i).unwrap()).collect();
    let mut keep=vec![0;rows.len()];
    let calls=lo_dispatch_closure(&rows,&edges,&seeds,&mut keep,&mut vec![0;rows.len()]).unwrap();
    assert_ne!(calls,u64::MAX);
    hit("closure");
    for _ in 0..calls {visit();}
    keep.into_iter().map(|k|k!=0).collect()
}
pub(super) fn select(units:&Units,commands:&[Command],only:&[String],platform:Platform,tier:Tier)->Result<(Vec<usize>,Subset),String> {
    let (w,mut text)=catalog(units);
    let pos:Vec<_>=units.units.iter().map(|u|commands.iter().rposition(|c|c.units.contains(&u.id)).map_or(u32::MAX,|i|i.try_into().unwrap())).collect();
    let shell:Vec<_>=units.units.iter().map(|u|u.workspaces.shell_prepare.is_some() as u8).collect();
    let names:Vec<_>=only.iter().map(|s|put(&mut text,s)).collect();
    let mut selected=vec![0;units.units.len()];
    let mut dst=vec![0;256];
    let result=loop {
        let n=lo_dispatch_select(&w,&text,&pos,&shell,&names,platform as u32,tier as u32,&mut selected,&mut dst).unwrap();
        if n!=u64::MAX {break n}
        assert!(dst.len()<u32::MAX as usize);
        dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize),0);
    };
    hit("select");
    if result>>32!=0 {
        let at=(result>>32) as usize;
        return Err(String::from_utf8(dst[at..at+result as u32 as usize].to_vec()).unwrap())
    }
    selected.truncate(result as usize);
    let mut ends=vec![0;names.len()*2+2];
    dst.resize(text.len()+names.len()*6+16,0);
    let count=lo_dispatch_flags(&text,&names,tier as u32,&mut ends,&mut dst).unwrap();
    let mut start=0;
    let flags=ends[..count as usize].iter().map(|&end|{
        let s=String::from_utf8(dst[start..end as usize].to_vec()).unwrap();
        start=end as usize;
        s
    }).collect();
    let ids=selected.iter().map(|&i|units.units[i as usize].id.clone()).collect();
    Ok((selected.iter().map(|&i|pos[i as usize] as usize).collect(),Subset{units:ids,flags}))
}
