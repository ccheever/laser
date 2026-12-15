def change_observe(src,forward,replace):
    path=src/"observe.rs"
    s=forward(path.read_text(),{
        "run":"profile_run(false)",
        "merged_run":"profile_run(true)",
        "switch":"""let mut clock=CLOCK.get()?;
            let now=Instant::now();
            let elapsed=(now-clock.since).as_nanos() as u64;
            let previous=clock.part;
            let current=crate::k::sw_observe_switch(previous as u32,part as u32,elapsed,count,&mut clock.reading.nanos,&mut clock.reading.spans).unwrap();
            assert_eq!(current,previous as u32);
            clock.since=now;
            clock.part=part;
            CLOCK.set(Some(clock));
            Some(previous)""",
        "finish":"""switch(Part::Other,false);
            CLOCK.take().expect("start the read profile first").reading"""
    })
    path.write_text(s+"""
fn profile_run(merged:bool){
    if let Some(mut clock)=CLOCK.get(){
        let r=&mut clock.reading;
        let mut totals=[r.runs,r.merged_runs];
        assert!(crate::k::sw_observe_run(&mut totals,merged).unwrap());
        [r.runs,r.merged_runs]=totals;
        CLOCK.set(Some(clock));
    }
}
""")
    path=src/"observe/write.rs"
    s=replace(path.read_text(),"job","""Active(WRITE.with_borrow_mut(|reading|{
        reading.as_mut().and_then(|r|{
            let next=crate::k::sw_observe_job(file,r.jobs.contains_key(&file)).unwrap();
            std::mem::replace(&mut r.current,next.checked_sub(1).map(|id|id as FileNumber))
        })
    }))""")
    start=s.index("            work.calls += 1;")
    end=s.index("        };",start)
    s=s[:start]+"""            let mut w=[work.bytes,work.calls,work.nanos,work.max_nanos];
            assert!(crate::k::sw_observe_add(&mut w,self.bytes,nanos).unwrap());
            [work.bytes,work.calls,work.nanos,work.max_nanos]=w;
"""+s[end:]
    path.write_text(s)
    path=src/"format.rs"
    s=path.read_text()
    start=s.index('let _span=scalar_span(bytes.len());\n            let start=out.len();')
    s=s[:start]+"""{
                #[cfg(all(unix,any(target_arch="aarch64",target_arch="x86_64")))]
                if k::sw_observe_instructions(bytes.len() as u64,native::available().is_some()).unwrap(){
                    assert!(native::extend(self,out,bytes));
                    return
                }
            }
            #[cfg(feature="observe")]
            """+s[start:]
    s=s.replace('sum.0=!k::sw_wide_update(tables.as_flattened(),!sum.0,bytes).unwrap();', '''let split=bytes.len()/16*16;
        sum.0=!k::sw_wide_update(tables.as_flattened(),!sum.0,&bytes[..split]).unwrap();''').replace('drop(span);','drop(span);\n        sum.update(&bytes[split..]);')
    path.write_text(s)
