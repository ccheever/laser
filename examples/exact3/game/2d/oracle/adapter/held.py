def patch(src):
    p=src/'particles.rs'
    s=p.read_text()
    def sub(a,b,t):
        nonlocal s
        i=s.index(a)
        s=s[:i]+t+'\n'+s[s.index(b,i):]
    sub('        if !self.same_generation(&look)','        self.look = look;\n        if look.order_y','''
        let previous=c.previous_tick();
        let action=crate::g2::g2_history(self.same_generation(&look),HISTORY,self.history.is_some(),
            restart.is_some(),previous.is_some(),self.look.density.to_bits(),look.density.to_bits()).unwrap();
        if action&1!=0{
            self.remove(out);
            self.history=None;
            self.blocked=false;
            self.first=c.tick();
        }
        if action&2!=0 {self.blocked=true;}
        if action&4!=0{
            self.history.as_mut().unwrap().restore(match restart.unwrap(){
                exact_game_core::Restart::Restore(t)=>Some(t),
                exact_game_core::Restart::AnotherHistory=>None,
            });
        }
        if action&8!=0{
            let mut ring=checked(table.ring(look.effect));
            ring.sample_density(self.first,checked(self.look.density_word()));
            self.history=Some(ring);
        }
        if action&16!=0 {self.history.as_mut().unwrap().sample_density(previous.unwrap(),checked(self.look.density_word()));}
        if action&32!=0 {self.history.as_mut().unwrap().sample_density(c.tick(),checked(look.density_word()));}''')
    sub('        if FILES && !self.pending_frames','        self.other.sync(sprites, c, out);','''
        let query=crate::g2::g2_arrival_query(FILES,!self.pending_frames.is_empty(),sprites.fault(Fault2d::ArrivalAsleep)).unwrap();
        let ready=query && sprites.shelf_ready();
        let plan=crate::g2::g2_arrival_plan(query,ready,c.arrival(),
            ready && !c.arrival() && sprites.arrival_seed(1),
            query && !ready && sprites.arrival_seed(2)).unwrap();
        if plan&1!=0 {self.pending(sprites,out);}
        if plan&2!=0 {sprites.wait_for_shelf(out);}
        if plan&4==0 {return;}''')
    sub('                let layer = i16::try_from(look.layer)','                let record = out.record','''
                let mut w=[0;3];
                if !crate::g2::g2_particle_row(look.layer as u32,self.effects.expect("effects allocated").index(),
                    look.effect.0,effect.effect.additive,look.order_y,&mut w).unwrap(){
                    refusal::particle("FX12",effect.name,"layer","use a layer in -32768..32767");
                }
                let blend=[Blend::Opaque,Blend::Alpha,Blend::Add][w[2] as usize];
                let order=if look.order_y {Order::Y} else {Order::Key(look.key)};
                let sort=sprites.sort_key(blend,look.layer as i16,order,held.y);
                let words=[w[0],w[1]];''')
    p.write_text(s)
