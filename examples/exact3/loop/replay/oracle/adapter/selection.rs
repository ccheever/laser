pub(super) fn compilation_job(
    units:&Units, commands:&[Command], jobs:&[schedule::Job], early:&[bool],
)->schedule::Job {
    let mut bits=Vec::new();
    let mut starts=Vec::new();
    let mut ends=Vec::new();
    let mut names=vec!["build-directory"];
    for (i,j) in jobs.iter().enumerate(){
        let c=&commands[i];
        let unit=unit_for(units,c);
        bits.push(flags(unit,&c.command,j).0);
        starts.push(early[i] as u8);
        names.extend(j.exclusive.iter().map(String::as_str));
        ends.push(u32::try_from(names.len()-1).unwrap());
    }
    let mut ids=vec![0;names.len()];
    let n=super::abi::lo_replay_compilation(&bits,&starts,&ends,&mut ids).unwrap();
    assert_ne!(n,0);
    let exclusive=ids[..n as usize].iter().map(|&i|names[i as usize].to_owned()).collect();
    schedule::Job{exclusive,..Default::default()}
}

fn check_directories(names:&[String]){
    let (text,rows)=timings::identities(names.iter().map(|s|(s.as_str(),None)));
    let n=super::abi::lo_replay_directories(&text,&rows,&mut vec![0;3*names.len()],
        &mut vec![0;names.len()]).unwrap();
    if n!=0 {panic!("duplicate hourly target directory {}",names[n as usize-1]);}
}
