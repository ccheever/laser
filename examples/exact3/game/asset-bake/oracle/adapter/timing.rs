    fn clip(&self, group:&str, sheet:&Sheet, hz:u32)->Result<Clip,String>{
        let frames=sheet.frames.iter().flat_map(|f|[f.duration,f.cell]).collect::<Vec<_>>();
        let mut ticks=Vec::new();
        let mut state=[0;5];
        loop{
            match ab_bridge::ab_tag_ticks(&frames,self.from as u32,self.to as u32,self.direction as u32,hz,&mut ticks,&mut state).unwrap(){
                0=>break,
                254=>ticks.resize(state[0] as usize*3,0),
                1=>{
                    let index=state[2]as usize;
                    let rounded=state[3]as u64|((state[4]as u64)<<32);
                    return Err(format!("tag {} frame {index} ({}): boundary at tick {rounded} must follow {} and fit in the clip",
                        self.name,sheet.frames[index].name,state[1]));
                }
                _=>unreachable!(),
            }
        }
        let stops=|i:usize|ticks.chunks_exact(3).map(|r|Key::step(r[0],r[i]as i32)).collect();
        let mut draft=Clip::build(&format!("{group}/{}",self.name),state[1])
            .channel("frame",Kind::Frame,stops(1)).channel("cell",Kind::Frame,stops(2));
        let numbers=|name:&str,values:&dyn Fn(usize)->i32|->Result<Vec<Key>,String>{
            let input=(0..sheet.frames.len()).map(|i|values(i)as u32).collect::<Vec<_>>();
            let mut scalar=vec![0;state[0]as usize];
            let index=ab_bridge::ab_numbers(&ticks,&input,&mut scalar).unwrap();
            if index!=u32::MAX{
                return Err(format!("tag {} frame {index}: {name} {} is not exactly representable",self.name,input[index as usize]as i32));
            }
            Ok(ticks.chunks_exact(3).zip(scalar).map(|(r,x)|Key::step(r[0],f32::from_bits(x))).collect())
        };
