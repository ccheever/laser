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
                code @ (1|2)=>{
                    let frame=&sheet.frames[state[2]as usize].name;
                    return Err(render(|dst|ab_bridge::ab_tag_error(self.name.as_bytes(),frame.as_bytes(),code,&state,dst).unwrap()));
                }
                _=>unreachable!(),
            }
        }
    }
}
