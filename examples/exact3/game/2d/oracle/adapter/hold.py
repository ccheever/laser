def patch(s):
    def sub(a,b,t):
        nonlocal s
        i=s.index(a)
        s=s[:i]+t+'\n'+s[s.index(b,i):]
    sub('        [\n            u32::from_le_bytes(color),','    fn find_held(','''
        let w=crate::g2::g2_hud_words(kind,u32::from_le_bytes(color),layer as u16 as u32).unwrap();
        [w as u32,(w>>32) as u32]
    }
''')
    sub('        if let Some(pos) = self.find_held(scope, owner, slot) {','    fn base_part(','''
        let pos=self.find_held(scope,owner,slot);
        match crate::g2::g2_hold(pos.is_some(),parts,clip.is_some()).unwrap(){
            0=>{},
            1=>{self.held.remove(pos.unwrap());},
            2=>{let held=&mut self.held[pos.unwrap()];held.parts=parts;held.clip=clip;},
            3=>self.held.push(HeldSlot{scope,owner:owner.clone(),slot,parts,clip}),
            _=>unreachable!(),
        }
    }
''')
    sub('        match slot {','    fn drain_forgotten_views(','''
        crate::g2::g2_hud_base(slot.into()).unwrap()
    }
''')
    sub('            let mut i = 0;','    #[allow(clippy::too_many_arguments)]','''
            let mut i=0usize;
            loop{
                let same=self.held.get(i).is_some_and(|h|h.scope==Some(scope));
                let next=crate::g2::g2_forget_step(i.try_into().unwrap(),self.held.len().try_into().unwrap(),same).unwrap();
                if next==0 {break;}
                if next>>32!=0 {
                    let removed=self.held.swap_remove(i);
                    Self::remove_parts(out,&removed.owner,Self::base_part(removed.slot),0,removed.parts);
                    self.release_clip(out,removed.clip);
                }
                i=next as u32 as usize;
            }
        }
    }
''')
    sub('                    let mut formatted = String::with_capacity','                    self.sync_glyphs(','''
                    let indices:Vec<_>=glyphs.iter().map(|g|u32::from(g.0)).collect();
                    let mut bytes=vec![0;indices.len()];
                    assert!(crate::g2::g2_hud_number(&indices,&mut bytes).unwrap());
                    let formatted=String::from_utf8(bytes).unwrap();
''')
    return s
