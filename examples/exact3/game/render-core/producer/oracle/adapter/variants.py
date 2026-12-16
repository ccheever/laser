"""Only the typed public Pipeline and its resources stay with the host."""
def install(src):
    def change(file, original, replacement):
        p=src/(file+'.rs')
        s=p.read_text()
        assert s.count(original)==1,(file,original)
        p.write_text(s.replace(original,replacement))

    change('producer','pub variants: Vec<(u32, u32)>,',
        'pub variants: Vec<k::RcScenePair>,\n    pub scenes: k::RcSceneBook,')
    change('producer','size.map(|side| (side / 2).max(1))',
        'size.map(|side| k::rc_next_mip(side).unwrap())')
    change('producer/registrar','self.registered.variants.push((encoded.0, linear.0));',
        '''let r=&mut *self.registered;
        r.variants.resize(r.scenes.used as usize+1,Default::default());
        assert!(k::rc_scene_append(&mut r.scenes,&mut r.variants,encoded.0,linear.0).unwrap());''')
    change('post','let pair=registered.variants.iter().find(|(encoded,_)|*encoded==id);',
        '''let pair=u32::try_from(crate::rc_native::rc_scene_linear(
        registered.scenes,&registered.variants,id).unwrap()).ok();''')
    change('post','pair.map_or(0,|p|p.1),pair.is_some()', 'pair.unwrap_or_default(),pair.is_some()')
