        let scene = native_tables::uikit_scene(host, self.style_column);
        move |key| {
            let mut action=0;
            let mut catalogue=None;
            loop {
                let fact=match catalogue {
                    None=>0,
                    Some(Lower::Paint(id)) if id==crate::vocab::StyleId::Filter as u16=>2,
                    Some(Lower::Style(prop)) if prop.scroll_spacing()=>3,
                    Some(Lower::Paint(id)) if id==crate::vocab::StyleId::CaretColor as u16=>4,
                    Some(_)=>1,
                };
                action=adm::cp_admission_lookup(key.as_bytes(),host as u32,SELECT,self.property_mask,
                    scene,self.data.is_some_and(|d|d.paginated),self.style_column==Some(StyleColumn::Terminal),action,fact).unwrap();
                let reply=match action {
                    0=>return None,
                    1=>{catalogue=support::lookup_for(key,scene,host);continue},
                    2=>return catalogue,
                    3=>return Some(Lower::Metadata),
                    4=>terminal::lookup(key),
                    5=>lists::lookup(key),
                    6=>theme::lookup_extra::<SELECT>(self,key),
                    7=>return support::unread_key::<SELECT>(self.property_mask,key).then_some(Lower::Metadata),
                    _=>unreachable!()
                };
                if reply.is_some() {return reply}
            }
        }
