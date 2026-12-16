// Appended to stock layout.rs. Only the comparison side calls the ABI.
#[test]
fn lo_replay_generated_selection(){
    use super::abi::*;
    let repo=crate::tests::Repo::new();
    repo.write_units(&(0..3).map(|i|format!(
        "---\ncheck = \"cargo test --offline -p leaf --lib -- --exact case_{i}\"\ngate = false\nplatform = \"linux\"\npaths = [\"leaf\"]\nexclusive = [\"r{i}\"]\nhourly_seconds = 10.0\n"
    )).collect::<String>());
    let mut units=Units::load(repo.directory.path(),None).unwrap();
    let (mut catalog,text,_)=crate::units::lo_report_catalog(&units);
    let mut seed=0x51f01u32;
    let mut round=0;
    let test=[0,(-0.0f64).to_bits(),f64::INFINITY.to_bits(),f64::NEG_INFINITY.to_bits(),
              0x7ff8000000000042,1,1.25f64.to_bits()];
    let mut cmd=Command{command:"cargo test --offline -p leaf --lib".into(),..Command::default()};
    let mut seen=std::collections::HashSet::new();
    while round<1_000_000u32 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let bits=test[round as usize%test.len()];
        let reading=test[(round as usize+3)%test.len()];
        let mut ids=[0;4];
        cmd.units.clear();
        let mut rows=[0;4];
        let mut members=[0;4];
        let mut timing=String::new();
        let mut dirs=[0;20];
        let mut duplicate=0;
        seen.clear();
        for i in 0..4 {
            let j=((seed>>(3*i))%3) as usize;
            units.units[j].hourly_seconds=Some(f64::from_bits(bits));
            catalog[5+28*j+17]=bits;
            ids[i]=catalog[5+28*j];
            cmd.units.push(units.units[j].id.clone());
            let key=(seed>>(16+i*4))&15;
            let name=key.to_string();
            dirs[5*i]=(timing.len() as u64)<<32|name.len() as u64;
            dirs[5*i+1]=u64::MAX;
            timing.push_str(&name);
            if !seen.insert(key) && duplicate==0 {duplicate=i as u32+1;}
        }
        assert_eq!(lo_replay_directories(timing.as_bytes(),&dirs,&mut [0;12],&mut [0;4]).unwrap(),duplicate);
        assert_eq!(lo_replay_members(&catalog,&text,&ids,&[4],&mut rows,&mut members).unwrap(),0);
        let u=unit_for(&units,&cmd).unwrap();
        assert_eq!(units.units[rows[1] as usize].id,u.id);
        let group=units.units.iter().enumerate().filter(|(_,u)|cmd.units.contains(&u.id)).map(|(i,_)|i as u32);
        assert!(members[..rows[0] as usize].iter().copied().eq(group));
        let commands=std::slice::from_ref(&cmd);
        let jobs=jobs_with_timings(&units,commands,&Timings::default());
        assert_eq!(lo_replay_priority(1,true,bits,0,0,true,reading).unwrap(),jobs[0].seconds.to_bits());
        let early=[seed&1!=0];
        let expected=compilation_job(&units,commands,&jobs,&early);
        let flags=1|((artifacts::undeclared(u) as u32)<<9)|((artifacts::check_key(u).is_some() as u32)<<10);
        let mut selected=[0;8];
        let n=lo_replay_compilation(&[flags],&[early[0] as u8],&[jobs[0].exclusive.len() as u32],&mut selected).unwrap();
        let mut names=vec!["build-directory"];
        names.extend(jobs[0].exclusive.iter().map(String::as_str));
        assert!(expected.exclusive.iter().map(String::as_str).eq(selected[..n as usize].iter().map(|&i|names[i as usize])));
        let build=test[(round as usize/7)%test.len()];
        let evidence=if seed&2==0 {timings::Evidence::Measured}else{timings::Evidence::Apportioned};
        let value=timings::Timing{command:cmd.command.clone(),build_prepare:None,
            seconds:f64::from_bits(reading),build_seconds:f64::from_bits(build),evidence};
        let (early,original)=super::replay::Projection::from_record(&units,commands,&Timings::default(),&[&value]);
        let mut packed=[flags as u64,early[0] as u64,bits,reading,build,value.evidence as u64];
        let mut pool=String::new();
        let mut spans=Vec::new();
        for label in &original[0].jobs[0].exclusive {
            spans.push((pool.len() as u64)<<32|label.len() as u64);
            pool.push_str(label);
        }
        let mut out=[0;7];
        let mut times=[0;4];
        let mut ranks=[0;2];
        let mut writers=[u32::MAX;1];
        let count=lo_replay_views(&mut packed,&[],&[spans.len() as u64],&spans,pool.as_bytes(),
            &mut out,&mut times,&mut ranks,&mut writers).unwrap();
        for (i,view) in original.iter().enumerate(){
            assert_eq!(view.shared_writers().count(),count as usize);
            if count>0 {assert_eq!(writers[0],0);}
            assert_eq!(view.jobs[0].seconds.to_bits(),ranks[i]);
            let durations=view.durations(true);
            assert_eq!(durations[0].to_bits(),times[2*i],"{round} {reading:x} {build:x}");
            assert_eq!(durations[1].to_bits(),times[2*i+1]);
            let mut got=[0;2];
            assert!(lo_replay_durations(&times[2*i..2*i+1],times[2*i+1],true,&mut got).unwrap());
            assert_eq!(got,[durations[0].to_bits(),durations[1].to_bits()]);
        }
        round+=1;
    }
    println!("REPLAY_SELECTION {round}");
}
