    fn clip(&self,group:&str,sheet:&Sheet,hz:u32)->Result<Clip,String>{
        let frames=sheet.frames.iter().flat_map(|f|[f.duration,f.cell]).collect::<Vec<_>>();
        let hit=sheet.hitbox.iter().flatten().flatten().map(|v|*v as u32).collect::<Vec<_>>();
        let lift=sheet.lift.iter().flatten().map(|v|*v as u32).collect::<Vec<_>>();
        let (mut state,mut ticks,mut dst)=([0;6],vec![],vec![]);
        loop{
            match ab_bridge::ab_tag_clip(group.as_bytes(),self.name.as_bytes(),&frames,&hit,&lift,
                self.from as u32,self.to as u32,self.direction as u32,hz,&mut state,&mut ticks,&mut dst).unwrap(){
                0=>return Ok(exact_game_core::data::decode(&dst).expect("validated K tag")),
                254=>ticks.resize(state[0]as usize*3,0),
                253=>dst.resize(state[5]as usize,0),
                1=>{
                    let index=state[2]as usize;
                    let rounded=state[3]as u64|((state[4]as u64)<<32);
                    return Err(format!("tag {} frame {index} ({}): boundary at tick {rounded} must follow {} and fit in the clip",
                        self.name,sheet.frames[index].name,state[1]));
                }
                2=>{
                    let name=["frame","cell","hitbox-x","hitbox-y","hitbox-width","hitbox-height","lift"][state[3]as usize];
                    return Err(format!("tag {} frame {}: {name} {} is not exactly representable",self.name,state[2],state[4]as i32));
                }
                _=>unreachable!(),
            }
        }
    }
}
