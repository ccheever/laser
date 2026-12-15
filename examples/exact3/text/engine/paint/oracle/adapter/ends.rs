        let cells=&p.flow.cells;
        loop {
            let (phase,stepped,last,index)=match self.ends {
                None=>return false,
                Some(Ends::Content{stepped})=>(0,stepped,0,self.fit_end),
                Some(Ends::Places)=>(1,false,0,self.places),
                Some(Ends::Hyphen{last})=>(2,false,last,last),
            };
            let mut q=[phase,stepped as u32,self.fit_end as u32,self.first as u32,self.space as u32,self.places as u32,self.end as u32,last as u32,self.start as u32,0];
            let paragraph=self.b.byte()>=p.flow.text.len();
            let paint=p.flow.has_paint_positions&&p.settings.applies(PlaceRule::SoftHyphen);
            let lend=if phase==2{!paragraph&&last>self.start}else{p.flow.has_place&&index>self.first};
            let c=lend.then(||cells[index-1]);
            let trimmed=if stepped&&!c.is_some_and(|c|c.is_place()){p.trim_end_at(index)}else{0};
            let spent=engine_k::te_end_step(&mut q,p.flow.has_place,paint,paragraph,c.map_or(0,|c|c.ch()as u32),c.is_some_and(|c|c.is_place()),c.is_some_and(|c|c.is_outside_line_breaking()),trimmed as u32).unwrap();
            assert!(spent>=0);
            self.fit_end=q[2]as usize;
            self.space=q[4]!=0;
            self.places=q[5]as usize;
            self.ends=match q[0]{
                0=>Some(Ends::Content{stepped:q[1]!=0}),
                1=>Some(Ends::Places),
                2=>Some(Ends::Hyphen{last:q[7]as usize}),
                3=>{
                    if q[9]!=0{self.hyphen_end=Some(p.flow.byte(q[9]as usize));}
                    if !self.space&&self.hyphen_end.is_none(){self.fit_end=p.trim_end_at(self.end).max(self.first);}
                    let nonempty=self.fit_end>self.first;
                    self.skipped_space=engine_k::te_skip_space(q[3],self.fit_end as u32,p.base_at(self.start)as u32,p.styles[0].white_space==WhiteSpace::BreakSpaces,nonempty&&cells[self.first].ch()==' ',nonempty&&cells[self.fit_end-1].ch()==' ').unwrap()as usize;
                    None
                }
                _=>unreachable!()
            };
            if spent==1 {
                #[cfg(test)] {
                    self.end_reads[phase as usize]+=1;
                    if self.whole_walk==Some(phase as usize){continue;}
                }
                return true;
            }
        }
    }
}
