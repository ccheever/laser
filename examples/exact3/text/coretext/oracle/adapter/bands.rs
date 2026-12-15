        let mut state=[self.block.raw(),0,0,0];
        k::ct_band(&mut state,0,unit(strut,Rounding::Ceil).raw(),false,0.,self.width).unwrap();
        let line='probe:loop {
            let segments=match exclusions{
                Some(bands)=>bands(LayoutUnit::from_raw(state[0]),LayoutUnit::from_raw(state[3]))
                    .into_iter().map(|(a,b)|(a.to_f64(),b.to_f64()-a.to_f64())).collect::<Vec<_>>(),
                None=>vec![(0.,self.width)]
            };
            for (left,available) in segments{
                let (line,fits)=self.line(left,available,None,0,None);
                if exclusions.is_none(){state[1]=line.height.raw();}
                match k::ct_band(&mut state,1,line.height.raw(),fits,available,self.width).unwrap(){
                    0=>continue 'probe,
                    1=>continue,
                    2=>break 'probe line,
                    _=>unreachable!()
                }
            }
            let result=k::ct_band(&mut state,2,0,false,0.,self.width).unwrap();
            self.block=LayoutUnit::from_raw(state[0]);
            if result==3{return Err(Refusal("exclusions that never end"));}
        };
        self.start=self.text.utf16.unit(line.bytes.end);
        self.block=LayoutUnit::from_raw(state[0]);
