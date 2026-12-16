// Projection only. K chooses retained commands, dependencies and flag order.
pub(super) fn pick(units:&Units,commands:&[Command],only:&[String],platform:Platform,tier:Tier)
    ->Result<Option<(Vec<u32>,Subset)>,String> {
    let (w,mut text)=catalog(units);
    let mut members=vec![];
    let mut ranges=vec![];
    for c in commands {
        ranges.push((u32::try_from(members.len()).unwrap() as u64)<<32|c.units.len() as u64);
        for name in &c.units {members.push(put(&mut text,name));}
    }
    let shell:Vec<_>=units.units.iter().map(|u|u.workspaces.shell_prepare.is_some() as u8).collect();
    let requests:Vec<_>=only.iter().map(|s|put(&mut text,s)).collect();
    let n=units.units.len();
    let m=commands.len();
    let mut ids=vec![0;n];
    let mut positions=vec![0;n];
    let mut selected=vec![0;n];
    let mut seeds=vec![0;n];
    let mut publications=vec![0;2*m];
    let mut after=vec![0;m];
    let mut edges=vec![];
    let mut keep=vec![0;m];
    let mut order=vec![0;m];
    let mut ends=vec![0;requests.len()*2+2];
    let mut dst=vec![0;256];
    let mut result=[0;4];
    loop {
        let status=lo_dispatch_resolve(&w,&text,&members,&ranges,&shell,&requests,platform as u32,tier as u32,
            &mut ids,&mut positions,&mut selected,&mut seeds,&mut publications,&mut after,&mut edges,
            &mut keep,&mut order,&mut ends,&mut dst,&mut result).unwrap();
        hit("select");
        match status {
            0=>break,
            1=>{
                let at=(result[0]>>32) as usize;
                return Err(String::from_utf8(dst[at..at+result[0] as u32 as usize].to_vec()).unwrap())
            }
            2=>edges.resize(result[2] as usize,0),
            3=>{
                assert!(dst.len()<u32::MAX as usize);
                dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize),0);
            }
            5=>panic!("no entry found for key"),
            6=>return Ok(None),
            _=>panic!("invalid dispatch table"),
        }
    }
    let mut start=0;
    let flags=ends[..result[1] as usize].iter().map(|&end|{
        let s=String::from_utf8(dst[start..end as usize].to_vec()).unwrap();
        start=end as usize;
        s
    }).collect();
    let names=selected[..result[0] as usize].iter().map(|&i|units.units[i as usize].id.clone()).collect();
    order.truncate(result[3] as usize);
    Ok(Some((order,Subset{units:names,flags})))
}

pub(super) fn stem(revision:&str,units:&[String])->String {
    let mut text=vec![];
    let ids:Vec<_>=units.iter().map(|s|put(&mut text,s)).collect();
    let mut dst=vec![0;revision.len()+17];
    let mut scratch=vec![0;text.len()+ids.len()*8];
    let n=lo_dispatch_record_stem(revision.as_bytes(),&text,&ids,&mut scratch,&mut dst).unwrap();
    hit("stem");
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}

pub(super) fn parse_tier(value:&str)->Result<Tier,String> {
    let tag=lo_dispatch_parse(value.as_bytes()).unwrap();
    hit("parse");
    if let Some(tier)=Tier::EVERY.get(tag as usize) {return Ok(*tier)}
    let mut dst=vec![0;128];
    loop {
        let n=lo_dispatch_tier_error(value.as_bytes(),&mut dst).unwrap();
        if n!=u32::MAX {
            dst.truncate(n as usize);
            return Err(String::from_utf8(dst).unwrap())
        }
        assert!(dst.len()<u32::MAX as usize);
        dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize),0);
    }
}

// Reborrow one of the static spellings required by Tier's public API.
pub(super) fn spelling(tier:Tier,directory:bool)->&'static str {
    let mut dst=[0;16];
    let n=lo_dispatch_text(tier as u32,directory,false,0,0,&mut dst).unwrap();
    match &dst[..n as usize] {
        b"hourly"=>"hourly", b"daily"=>"daily", b"all"=>"all", b"all-tiers"=>"all-tiers",
        _=>unreachable!(),
    }
}
