    pub(super) fn bind_cells(&mut self,bytes:&[u8])->Result<(),String>{
        let mut names=Vec::new();
        let mut offsets=vec![0];
        for f in &self.frames{names.extend(f.name.as_bytes());offsets.push(names.len()as u32);}
        let mut slots=Vec::new();
        let mut cells=vec![0;self.frames.len()];
        let mut state=[0];
        loop{
            match ab_bridge::ab_bind_cells(bytes,&names,&offsets,&mut slots,&mut cells,&mut state).unwrap(){
                0=>break,
                1=>return Err(sprite_reason(27,"",&[0;14])),
                2=>{
                    let mut detail=[0;14];
                    detail[3]=state[0];
                    return Err(sprite_reason(28,&self.frames[state[0]as usize].name,&detail));
                }
                254=>slots.resize(state[0]as usize,0),
                _=>unreachable!(),
            }
        }
        for (f,cell) in self.frames.iter_mut().zip(cells){f.cell=cell;}
        Ok(())
    }
