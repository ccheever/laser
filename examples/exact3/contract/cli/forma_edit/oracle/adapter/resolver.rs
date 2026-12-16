// Borrow one immutable declaration table for the transaction. The
// lowerer's index maps a spelling to its first token declaration.
struct FeResolver<'a> {
    params:&'a [contract_lower::params::ParamToken],
    data:Vec<u8>,
    slots:Vec<u32>,
}
impl<'a> FeResolver<'a>{
    fn new(params:&'a [contract_lower::params::ParamToken],identities:&[String])->Self{
        let mut data=vec![];
        for p in params {
            data.extend(u32::try_from(p.full.len()).unwrap().to_le_bytes());
            data.extend(u32::try_from(p.token.len()).unwrap().to_le_bytes());
            data.extend(p.full.as_bytes());
            data.extend(p.token.as_bytes());
        }
        for id in identities {
            data.extend(u32::try_from(id.len()).unwrap().to_le_bytes());
            data.extend(u32::MAX.to_le_bytes());
            data.extend(id.as_bytes());
        }
        let mut slots=vec![0;5*(1+8*params.len()+2*identities.len())];
        assert_eq!(crate::fe::cli_fe_resolver(&data,&mut slots),Ok(1));
        Self{params,data,slots}
    }
    fn resolve(&self,name:&str)->Result<&'a contract_lower::params::ParamToken,contract_lower::LowerError>{
        let mut dst=vec![0;128+name.len()];
        let mut meta=[0;3];
        loop{
            let status=crate::fe::cli_fe_resolve(&self.data,&self.slots,name.as_bytes(),&mut meta,&mut dst).unwrap();
            match status {
                1=>return Ok(&self.params[meta[0] as usize]),
                2|4=>{
                    dst.truncate(meta[1] as usize);
                    return Err(contract_lower::LowerError{
                        id:if status==2 {"forma-param-unknown"}else{"forma-param-ambiguous"},
                        message:String::from_utf8(dst).unwrap(),span:Default::default()})
                }
                3 if dst.len()==u32::MAX as usize=>return Err(contract_lower::LowerError{id:"forma-param-unknown",message:"resolution too large".into(),span:Default::default()}),
                3=>dst.resize(dst.len().saturating_mul(2).saturating_add(self.data.len()).min(u32::MAX as usize),0),
                _=>panic!("invalid K resolver result {status}"),
            }
        }
    }
    fn lines<'d>(&self,d:&'d exact_forma::Design)->std::collections::HashMap<&'a str,&'d exact_forma::Token>{
        let mut lines=std::collections::HashMap::new();
        for e in &d.params {
            if let Ok(p)=self.resolve(&e.name.value){lines.entry(p.token.as_str()).or_insert(e);}
        }
        lines
    }
}
