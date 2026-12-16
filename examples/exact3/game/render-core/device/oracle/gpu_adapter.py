"""Translate K device storage, allocation plans and uploads to command arguments."""
from pathlib import Path

def install(s):
    def change(a,b):
        nonlocal s
        assert s.count(a)==1,(a,s.count(a))
        s=s.replace(a,b)
    def splice(a,b,c):
        nonlocal s
        i=s.index(a)
        s=s[:i]+c+s[s.index(b,i):]
    change('use exact_game_core::data::{KeyMap, OrderedMap, PackKey};','')
    splice('#[rustfmt::skip] impl PackKey for TargetKey','/// A texture a schedule named',
           Path(__file__).with_name('present.rs').read_text()+'\n')
    change('targets: KeyMap<TargetKey, Target>', 'targets: ResourceIndex<crate::rc_native::RcPresentation>')
    change('attachments: KeyMap<[u32; 2], Attachments>','attachments: Sizes')
    change('targets: KeyMap::new(),','targets: ResourceIndex::default(),')
    change('attachments: KeyMap::new(),','attachments: Sizes::default(),')
    change('depth: Option<Attachment>,','depth: crate::rc_native::RcDepthPair,')
    change('Attachments { users, depth: None }','Attachments { users, depth: Default::default() }')
    splice('        let known = self.targets.get(key);','    /// Destroys what was made','''        let key=key.key();
        let known=self.targets.get(key);
        let size=known.map_or([0,0],|t|[t.width,t.height]);
        let plan=k::rc_gpu_target(known.is_some(),known.is_some_and(|t|t.texture==identity(texture)),
            size[0],size[1],pixels[0],pixels[1]).unwrap();
        if plan==0{return typed(known.unwrap().view)}
        let old=self.targets.remove(key);
        if let Some(t)=&old{w.destroy(Kind::TextureView,typed::<TextureView>(t.view));}
        let view=self.full_view(w,texture);
        let target=k::rc_present_store(identity(texture),identity(view),pixels[0],pixels[1]).unwrap();
        assert!(self.targets.put(key,target).is_none());
        if plan==2{
            self.add_size(pixels,false);
            if old.is_some(){self.release_size(w,size,None);}
        }
        view
    }

''')
    splice('        let old = self.targets.remove(Gpu::key','    fn add_size(','''        let old=self.targets.remove(Gpu::key(target).0.key())?;
        let pixels=[old.width,old.height];
        w.destroy(Kind::TextureView,typed::<TextureView>(old.view));
        self.release_size(w,pixels,None);
        Some(pixels)
    }

''')
    splice('        if let Some((texture, view)) = row.depth.filter','        if unused {','''        if release_depth {
            let pair=k::rc_present_depth(&mut row.depth,0,0,true).unwrap();
            if pair.view!=0 {
                w.destroy(Kind::TextureView,typed::<TextureView>(pair.view));
                w.destroy(Kind::Texture,typed::<Texture>(pair.texture));
            }
        }
''')
    change('self.attachments.get(pixels).and_then(|size| size.depth)','self.attachments.get(pixels).and_then(Attachments::loan)')
    splice('        self.attachments\n            .get_mut(pixels)','        view\n    }','''        let row=self.attachments.get_mut(pixels).expect("a retained attachment size");
        let previous=k::rc_present_depth(&mut row.depth,identity(texture),identity(view),false).unwrap();
        assert_eq!(previous.view,0);
''')
    change('let index = registered.textures.len() + write.array as usize;', '''let index=k::rc_present_array(registered.textures.len() as u64,write.array as u64,
            self.made[write.slot as usize].textures.len() as u64).unwrap() as usize;''')
    change('!MIPS || levels == 1','k::rc_present_levels(MIPS,levels).unwrap()==1')
    change('let levels = if MIPS { image.levels } else { 1 };','let levels=k::rc_present_levels(MIPS,image.levels).unwrap();')
    change('let [mut width, mut height] = image.size;', 'let [width,height]=image.size;')
    splice('        for mip in 0..levels {','        (texture, view)\n    }','''        let mut cursor=crate::rc_native::RcImageLevel{width,height,pitch:0,offset:bytes.offset,length:bytes.length,level:0};
        for index in 0..levels{
            let row=k::rc_present_level(&mut cursor,MIPS).unwrap();
            assert_eq!(cursor.level,index+1);
            let region=Rect{x:0,y:0,width:row.width,height:row.height};
            bytes.offset=row.offset;
            bytes.length=row.length;
            w.push(if row.level==0{Command::WriteTexture(texture,region,bytes,row.pitch,0)}
                else{Command::WriteTextureMip(texture,region,bytes,row.pitch,0,row.level)});
        }
''')
    change('let count = 1 + extra + self.textures.len() + self.samplers.len();','''let count=k::rc_prepare_bindings(self.textures.len() as u64,self.samplers.len() as u64,extra as u64).unwrap() as usize;
        assert_ne!(count,0);''')
    splice('        let want = (','        let pose = if regrown {','''        let plan=k::rc_prepare_pose(base.capacity.0,base.capacity.1,mirror::capacity(entities),
            mirror::capacity(instances),old.is_some(),poses::POSE_BYTES as u64).unwrap();
        let want=(plan.entities,plan.instances);
        let pose_bytes=plan.bytes;
        assert_ne!(pose_bytes,0);
        let regrown=plan.replace;
''')
    splice('                let (buffer, capacity) = match have {','                w.upload(buffer, 0, mirror);','''                let plan=k::rc_prepare_mirror(have.map_or(0,|v|v.1),wants[b],mirror::capacity(wants[b]),stride,b==2,
                    self.fault(RenderFault::RetainedMirrorTails),self.fault(RenderFault::FrameWhole),
                    self.fault(RenderFault::PayloadNotUploaded)).unwrap();
                assert_ne!(plan.capacity,0);
                if plan.actions&2!=0{w.destroy(Kind::Buffer,have.unwrap().0);}
                let buffer=if plan.actions&1!=0{
                    let buffer=self.buffer(w,plan.bytes,BufferUsage::STORAGE);
                    self.made[i].buffers[b]=Some((buffer,plan.capacity));
                    grown=true;
                    buffer
                }else{have.unwrap().0};
                bindings[b]=(buffer,plan.bytes);
                if plan.actions&4!=0{mirror.truncate(wants[b]);}
                if plan.actions&8!=0{mirror.mark_all();}
                if plan.actions&16!=0{mirror.drain(|_,_|{});}
''')
    change('if grown || regrown {','''let actions=k::rc_prepare_groups(grown,regrown,self.made[i].groups.is_some(),self.made[i].extra.is_some()).unwrap();
            if actions&1!=0 {''')
    change('if let Some((core, own)) = self.made[i].groups.take() {','''if actions&2!=0{
                    let (core,own)=self.made[i].groups.take().unwrap();''')
    assert s.count('self.made[i].extra.is_none()')==2
    s=s.replace('self.made[i].extra.is_none()','actions&4!=0')
    change('if format == IndexFormat::Uint16 && m.stride() == 4 {','''let widen=k::rc_prepare_widen(format==IndexFormat::Uint16,m.stride() as u32,g.elements).unwrap();
                    if widen!=0 {''')
    change('let size = u64::from(g.elements) * 4;', 'let size=widen-1;')
    change('if let Some(key) = key.filter(|_| !self.fault(RenderFault::TextForKeys)) {','''if k::rc_prepare_keyed(key.is_some(),self.fault(RenderFault::TextForKeys)).unwrap(){
            let key=key.unwrap();''')
    return s
