
impl Report {
    fn init(name:String,why:Option<String>)->Self{
        let reason=why.as_deref().unwrap_or("");
        let mut bytes=vec![0;name.len()+reason.len()];
        let mut meta=[0;3];
        let n=scenario_k::sc_header(name.as_bytes(),reason.as_bytes(),why.is_some(),&mut meta,&mut bytes).unwrap();
        assert_eq!(n as usize,bytes.len());
        let reason=bytes.split_off(meta[1] as usize);
        let outcome=match meta[0]{
            0=>RunOutcome::Opened,
            1=>RunOutcome::Refused{why:String::from_utf8(reason).unwrap()},
            _=>unreachable!()
        };
        Self{name:String::from_utf8(bytes).unwrap(),outcome,lines:Vec::new(),summary:Summary::default(),
            opened_at:Tick(0),stopped_at:Tick(0),stopping_save:Vec::new(),pins:Vec::new(),journal:Vec::new(),
            refusal_details:Vec::new()}
    }
}
