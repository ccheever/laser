pub fn leases_main() -> Result<String,String> {
    let args=std::env::args().skip(1).take(3).collect::<Vec<_>>();
    let verb=args.first().map_or("",String::as_str);
    let mut step=0;
    let mut job=[0u64;18];
    let mut listing=None;
    let mut path=PathBuf::new();
    let mut value=vec![];
    let mut dst=vec![0;64];
    let mut error=[0;128];
    let mut present=false;
    let mut at=0;
    let mut failure=None;
    loop {
        step=k::ios_main(&mut job,step,verb.as_bytes(),args.len() as u32,failure.is_none(),present).unwrap();
        match step {
            1=>match fs::read_dir(&args[1]){
                Ok(entries)=>listing=Some(entries),
                Err(e)=>failure=Some(e.to_string())
            }
            2=>match listing.as_mut().unwrap().next(){
                None=>present=false,
                Some(Err(e))=>failure=Some(e.to_string()),
                Some(Ok(e))=>{path=e.path().join("lease.json");present=true}
            }
            3=>present=path.is_file(),
            4=>match fs::read(&path) {
                Ok(v)=>value=v,
                Err(e)=>failure=Some(e.to_string())
            }
            5|6=>{
                let mut tape=vec![0;value.len()];
                loop {
                    let n=k::ios_lease_json(&value,at,step==6,&mut tape,&mut dst,&mut error).unwrap();
                    if n == -1 { dst.resize(dst.len()*2,0); continue }
                    if n<0 {
                        failure=Some(String::from_utf8(error[..(-n-2) as usize].to_vec()).unwrap());
                    } else {
                        at=n.try_into().unwrap();
                    }
                    break
                }
            }
            7=>{
                let n=k::ios_usage(&mut error).unwrap();
                return Err(String::from_utf8(error[..n as usize].to_vec()).unwrap())
            }
            8=>return Err(failure.unwrap()),
            0=>{dst.truncate(at as usize);return Ok(String::from_utf8(dst).unwrap())}
            _=>unreachable!()
        }
    }
}
