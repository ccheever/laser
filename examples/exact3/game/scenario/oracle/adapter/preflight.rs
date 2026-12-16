        let start=scenario.start.as_ref().unwrap();
        let mut out=Vec::new();
        let mut valid=true;
        let ids=self.specs.iter().map(|s|s.data.id).collect::<Vec<_>>();
        for (index,(spec,view)) in self.specs.iter().zip(&self.views).enumerate(){
            let pixels=view.size_pixels();
            let facts=[spec.data.width,spec.data.height,spec.data.scale].into_iter().chain(spec.safe()).collect::<Vec<_>>();
            match scenario_k::sc_dimensions(&facts,pixels[0],pixels[1]).unwrap(){
                1=>{out.push(run_text!(1,spec.data.id));valid=false;}
                2=>{out.push(run_text!(2,spec.data.id,pixels[0],pixels[1]));valid=false;}
                0=>{}
                _=>unreachable!()
            }
            if scenario_k::sc_view_index(&ids[..index],spec.data.id).unwrap()!=u32::MAX{out.push(run_text!(3,spec.data.id));}
        }
        let players=start.players.iter().map(|p|p.player.0 as u32).collect::<Vec<_>>();
        for i in 0..scenario.lines.state[0]{
            let pos=i as usize+1;
            let (tag,[owner,view,x,y,count],action)=scenario.lines.preflight(i);
            let id=view as u32;
            let coords=[x as u32,y as u32].map(f32::from_bits);
            let mut first=0;
            let bound=if scenario_k::sc_action(tag).unwrap(){
                loop {
                    let index=scenario_k::sc_next_player(&players,owner as u32,first).unwrap();
                    let Some(p)=start.players.get(index as usize) else{break false};
                    if p.has(action){break true}
                    first=index+1;
                }
            }else{true};
            let spec=self.view_index(id).map(|j|&self.specs[j]);
            let [w,h]=spec.map_or([0.;2],|v|v.size());
            let point=scenario_k::sc_point(spec.is_some(),coords[0].to_bits(),coords[1].to_bits(),w.to_bits(),h.to_bits()).unwrap();
            let code=scenario_k::sc_validate(tag,bound,spec.is_some(),point,count,false,false).unwrap();
            match code{
                0=>{}
                4=>{out.push(run_text!(4,pos,owner,action));}
                5|6=>out.push(run_text!(code,pos,id)),
                7=>out.push(run_text!(7,pos,coords[0],coords[1],id)),
                8=>out.push(run_text!(8,pos)),
                _=>unreachable!()
            }
        }
        (out,valid)
