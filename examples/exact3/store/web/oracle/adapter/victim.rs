        #[cfg(any(test,feature="observe"))]
        let (fullest,disabled)=(self.seed==super::Seed::FullestValuesFirst,self.seed==super::Seed::NoOwedMerge);
        #[cfg(not(any(test,feature="observe")))]
        let (fullest,disabled)=(false,false);
        self.marked.clear();
        let mut state=[0;12];
        for f in cold.candidates {
            let (plan,slices)=self.planned(f.number);
            match crate::k::sw_victim_offer(&mut state,f.number,self.used(&f),f.referenced,self.seal,plan,slices,fullest).unwrap(){
                0=>(),
                1=>{self.marked.insert(f.number);},
                _=>unreachable!()
            }
        }
        let choice=crate::k::sw_victim_choose(&state,self.binds(),disabled).unwrap();
        let at=match choice{0=>return Ok(Choice::None),1=>0,2=>6,_=>unreachable!()};
        Ok(Choice::File(Relocating{
            file:state[at+2] as u32,forced:choice==2,plan:state[at+3],
            bound:state[at+4],rewritten:0,used:state[at+5],skipped:false,
        }))
