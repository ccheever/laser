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
        for (i,line) in scenario.lines.iter().enumerate(){
            let pos=i+1;
            let mut bound=true;
            let mut action=None;
            let mut id=0;
            let mut coords=[0.;2];
            let mut count=0;
            let tag=match line{
                Line::Step(step)=>{
                    action=step.action();
                    if let Some((p,a))=action{bound=start.players.iter().any(|v|v.player==p && v.has(a));}
                    if let Step::Pointer{view,point,..}=step{id=*view;coords=*point;}
                    if let Step::Wait{at_most,..}=step{count=*at_most;}
                    step_tag(step)
                }
                Line::Expect(Expect::Look(look))=>{id=look.view;15}
                _=>continue
            };
            let spec=self.view_index(id).map(|j|&self.specs[j]);
            let [w,h]=spec.map_or([0.;2],|v|v.size());
            let point=scenario_k::sc_point(spec.is_some(),coords[0].to_bits(),coords[1].to_bits(),w.to_bits(),h.to_bits()).unwrap();
            let code=scenario_k::sc_validate(tag,bound,spec.is_some(),point,count,false,false).unwrap();
            match code{
                0=>{}
                4=>{let (p,a)=action.unwrap();out.push(run_text!(4,pos,p.0,a));}
                5|6=>out.push(run_text!(code,pos,id)),
                7=>out.push(run_text!(7,pos,coords[0],coords[1],id)),
                8=>out.push(run_text!(8,pos)),
                _=>unreachable!()
            }
        }
        (out,valid)
