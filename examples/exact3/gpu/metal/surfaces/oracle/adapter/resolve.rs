        let staged=created.get(&texture.index).copied();
        let live=match self.resources.get(&(Kind::Texture as u32,texture.index)) {
            Some(Object::Texture(t))=>Some(t),
            _=>None,
        };
        let object=live.map(|t|gm_surface_slots::GmObject {
            kind:Kind::Texture as u32,index:texture.index,native:t.metadata.native,data:t.metadata.descriptor,
        }).unwrap_or_default();
        let desc=match gm_surface_slots::gm_surfaces_texture(Kind::Texture as u32,texture.index,staged.is_some(),&object).unwrap() {
            1=>staged.unwrap(),
            2=>&live.unwrap().desc,
            3=>return Err("present texture lookup needs storage".into()),
            _=>return Err("unknown present texture; fix: create it before presenting".into()),
        };
