fn main(){
    let path=std::env::temp_dir().join("writer-files");
    let _=fs::remove_dir_all(&path);
    fs::create_dir(&path).unwrap();
    let file=path.join("save");
    let steps=[Step::TemporaryWrite,Step::FileFlush,Step::Rename,Step::DirectoryFlush];
    for fault in 0usize..=4 {
        for stop in 0usize..=4 {
            for full in 0usize..=4 {
                if fault!=0 && full!=0 {continue}
                let seed=match fault {
                    1=>Some(DirectorySeed::WriteInPlace),
                    2=>Some(DirectorySeed::DoneAtWrite),
                    3=>Some(DirectorySeed::DirectoryOpenFails),
                    4=>Some(DirectorySeed::DirectoryOpenFailureReturned),
                    _=>steps.get(full.wrapping_sub(1usize)).copied().map(DirectorySeed::FullAt)
                };
                let mut writer=Writer::seeded(seed,steps.get(stop.wrapping_sub(1usize)).copied());
                fs::write(&file,b"aaaa").unwrap();
                let mut trace=0;
                let index=|step|steps.iter().position(|&v|v==step).unwrap()+1;
                let result=writer.replace(&file,b"bbbb",|step| trace=trace*10+index(step));
                let recorded=writer.steps.into_iter().fold(0,|n,step|n*10+index(step));
                let status=match result {
                    Ok(())=>100,Err(Refusal::Unavailable)=>101,Err(Refusal::Quota{size:4})=>102,
                    Err(Refusal::Fault)=>103,_=>panic!()
                };
                let published=match &fs::read(&file).unwrap()[..] {
                    b"aaaa"=>0,b"bbbb"=>1,b"bbaa"=>2,_=>panic!()
                };
                let mut left=false;
                for e in fs::read_dir(&path).unwrap() {
                    let f=e.unwrap().path();
                    if f!=file {left=true;fs::remove_file(f).unwrap()}
                }
                println!("writer {fault} {stop} {full} {trace} {recorded} {status} {published} {left}");
            }
        }
    }
    for code in [0,1,27,28,29,68,69,70,121,122,123]{
        let status=match refused(io::Error::from_raw_os_error(code),3) {
            Refusal::Quota{size:3}=>2,Refusal::Unavailable=>1,_=>panic!()
        };
        println!("errno {code} {status}");
    }
}
