// Observe file, build and command completions through the three host
// boundaries in the original roster closure. Keep its serde error text.
fn fetch_answer(mut host:impl FnMut(i64,&[u8])->(u32,Vec<u8>))->std::result::Result<Vec<(String,usize)>,String> {
    struct Status(u32);
    impl Status {fn success(&self)->bool {self.0==1}}
    struct Output {status:Status,stdout:Vec<u8>,stderr:Vec<u8>}
    let roster = (|| -> Result<Vec<(String,usize)>> {
        if host(1,b"data/Cargo.toml").0!=1 {
            return Err("no data/Cargo.toml crate in app directory".into());
        }
        let (built,msg)=host(2,b"");
        if built!=1 {return Err(String::from_utf8(msg).unwrap().into())}
        let (ran,raw)=host(3,b"--drawers");
        if ran==2 {return Err(String::from_utf8(raw).unwrap().into())}
        let output=Output{status:Status(ran),stdout:raw.clone(),stderr:raw};
        // ORIGINAL_RESULT
    })();
    roster.map_err(|e|e.to_string())
}
