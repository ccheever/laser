    pub fn new(len: u32) -> Box<DriveBuffer> {
        let mut input = Vec::new();
        let held = usize::try_from(len).is_ok_and(|len| input.try_reserve_exact(len).is_ok());
        let mut st=[0;5];
        let mut reason=[0;128];
        let result=scenario_k::sc_session(&mut st,0,len,held,&mut reason).unwrap();
        assert_ne!(result,u32::MAX);
        input.resize(st[2] as usize,0);
        Box::new(Self{input,st,pins:Vec::new(),refusal:reason[..st[4] as usize].to_vec()})
    }
    fn request(&mut self,op:u32,value:u32)->u32 {
        let mut reason=[0;128];
        let result=scenario_k::sc_session(&mut self.st,op,value,true,&mut reason).unwrap();
        assert_ne!(result,u32::MAX);
        if op==3 && result==2 { self.refusal=reason[..self.st[4] as usize].to_vec(); }
        result
    }
    pub fn retire(&mut self){self.request(6,0);}
    pub fn history(&mut self,number:u32){self.request(1,number);}
    pub fn input(&mut self)->*mut u8 {
        if self.request(2,0)==0 { self.input.as_mut_ptr() } else { std::ptr::null_mut() }
    }
    pub fn run<G:Game>(&mut self)->u32 {
        if self.request(3,0)!=1 {return u32::MAX}
        match drive_history::<G>(&self.input,History::ALL[self.st[1] as usize]){
            Ok(hashes)=>{
                let ticks=hashes.iter().map(|h|h.tick.0).collect::<Vec<_>>();
                let world=hashes.iter().map(|h|h.world).collect::<Vec<_>>();
                let emitted=hashes.iter().map(|h|h.emitted).collect::<Vec<_>>();
                let mut pins=vec![0;3*hashes.len()];
                let count=scenario_k::sc_pack(&ticks,&world,&emitted,&mut pins).unwrap();
                self.request(4,count);
                self.pins=pins;
                self.st[3]
            }
            Err(reason)=>{
                self.request(5,u32::try_from(reason.len()).expect("length exceeds field width"));
                self.refusal=reason.into_bytes();
                u32::MAX
            }
        }
    }
}
