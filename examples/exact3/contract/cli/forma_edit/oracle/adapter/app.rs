// The compiler supplies opaque typed lists. Select the retained handles
// from the K result before exposing a load to any request.
fn fe_load(path:&Path,status:u32,mut value:AppParams)->AppParams{
    let mut row=[0;10];
    // This loan contains a single path. Use the same slot for set and find.
    let paths=[path];
    let id=paths.iter().position(|p|*p==path).unwrap() as u32;
    assert_eq!(crate::fe::cli_fe_app(id,status,value.inline as u32,&mut row),Ok(10));
    if row[0]==0 {value.tokens.clear()}
    if row[1]==0 {value.library.clear()}
    if row[2]==0 {value.identities.clear()}
    if row[3]==0 {value.files.clear()}
    if row[4]==0 {value.paths.clear()}
    value.failed=row[5]!=0;
    if row[6]==0 {value.packages.clear()}
    value.inline=row[7]!=0;
    if row[8]==0 {value.package_roots.clear()}
    value.shown_index=[ShownIndex::default()].into_iter().nth(row[9] as usize).unwrap();
    value
}

#[derive(Clone)]
struct FeShown {
    data:Vec<u8>,slots:Vec<u32>,lengths:Vec<u32>,
}
impl FeShown{
    fn new(tokens:&[ParamToken])->Self{
        let mut data=vec![];
        for p in tokens {
            data.extend(u32::try_from(p.token.len()).unwrap().to_le_bytes());
            data.extend(u32::try_from(p.full.len()).unwrap().to_le_bytes());
            data.extend(p.token.as_bytes());
            data.extend(p.full.as_bytes());
        }
        let mut slots=vec![0;5*(tokens.len()*2+1)];
        let mut lengths=vec![0;tokens.len()];
        let n=crate::fe::cli_fe_index(&data,&mut slots,&mut lengths).unwrap();
        assert!(n>=1 && n-1<=tokens.len() as i64);
        lengths.truncate((n-1) as usize);
        Self{data,slots,lengths}
    }
    fn text(&self,message:&str)->String{
        let mut dst=vec![0;message.len()+64];
        loop {
            let n=crate::fe::cli_fe_shown(message.as_bytes(),&self.data,&self.slots,&self.lengths,&mut dst).unwrap();
            if n==-1 {dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize),0);continue}
            assert!((0..=dst.len() as i64).contains(&n));
            dst.truncate(n as usize);
            return String::from_utf8(dst).unwrap()
        }
    }
}
