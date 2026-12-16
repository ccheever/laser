"""Project typed host resources to fixed-width wires."""
def patch(src):
    def replace(name,a,b,body):
        path=src/(name+'.rs')
        s=path.read_text()
        i=s.index(a)
        path.write_text(s[:i]+body+'\n'+s[s.index(b,i):])
    replace('lib','cfg!(debug_assertions) && (faults','\n}', 'crate::g2::g2_fault(cfg!(debug_assertions), faults, fault as u32).unwrap()')
    replace('lib','let cutout = CUTOUT','r.shader_part(1','let cutout=crate::g2::g2_cutout(CUTOUT,&self.atlas.rgba).unwrap();')
    replace('particles','Self {\n            hz: 60','\n    }','''
        let mut a=[0;3];
        assert!(crate::g2::g2_defaults(&mut a).unwrap());
        Self{hz:a[0],slots:a[1],ring_entries:a[2]}''')
    replace('particles','self.look.effect ==','    }','''
        let words=|g:&Generation| [g.effect.0,g.since.0 as u32,(g.since.0>>32) as u32,
            g.phase as u32,g.burst as u32,g.seed.is_some() as u32,g.seed.unwrap_or_default()];
        crate::g2::g2_generation(&words(&self.look),&words(look)).unwrap()''')
    replace('particles','self.history\n','    }','''
        crate::g2::g2_entries(self.history.is_some() as u32,
            self.history.as_ref().map_or(0,|r|u32::try_from(r.capacity()).expect("ring capacity exceeds u32")),self.blocked as u32).unwrap()''')
    replace('particles','let (mut remaining, mut rings','for held in &mut scope.rows {','let mut credit=[self.budget,self.ring_budget,1];')
    replace('particles','fits &= slots','for held in &mut scope.rows[at..end]','let fits=crate::g2::g2_admit(&mut credit,slots,entries).unwrap();')
    replace('particle_report','let time = Time','out.each_many','''
        let time=Time{ tick:Tick(crate::g2::g2_display_tick(tick.0,phase.to_bits()).unwrap()),
            phase:crate::g2::g2_display_phase(tick.0,phase.to_bits()).unwrap() as u8 };''')
    replace('layers','let inside = |at: u32','    }\n\n    fn report','''
        let mut a=[0;6];
        let flips=flip[0] as u32 | (flip[1] as u32)<<1;
        if crate::g2::g2_layer_region(layer,count,size[0],size[1],x,y,w,h,of(filter) as u32,flips,&mut a).unwrap()!=0{
            refusal::layer(layer,count,size[0],size[1]);
        }
        Some(([a[0],a[1],a[2],a[3]].map(f32::from_bits),a[4].to_le_bytes(),a[5]))''')
    replace('layers','let Some(l) = l.filter','    }\n}', '''
        let Some(l)=l else{return held;};
        crate::g2::g2_layer_sample(word1,u32::from_le_bytes(held),l.size[0],l.size[1],&l.pixels).unwrap().to_le_bytes()''')
    replace('layers','if count == 0 || count > MAX_LAYERS','let pixels = vec!', '''
        let bytes=crate::g2::g2_layer_bytes(count,size[0],size[1]).unwrap();
        if bytes==0 {refusal::layers(count,MAX_LAYERS,size[0],size[1]);}
        let bytes=usize::try_from(bytes).unwrap();''')
    replace('pixel','let camera = view.camera_translation();','\n}\n\nimpl Kind2d','''
        Self::emit(view,out,false);
    }
    #[cfg(debug_assertions)]
    fn write_view_z(view: &ViewMath, out: &mut [u8]) {
        Self::emit(view,out,true);
    }
    fn emit(view: &ViewMath, out: &mut [u8], seed:bool) {
        let c=view.camera_translation();
        assert!(crate::g2::g2_pixel_view(c.x.to_bits(),c.y.to_bits(),c.z.to_bits(),view.snapping(),seed,out).unwrap());
    }''')
    from . import pixel
    pixel.patch(src)
    replace('numbers','let scale = number.size','let glyph = font::builtin_glyph','''
        #[cfg(debug_assertions)]
        let metrics=state.debug.number_metrics;
        #[cfg(not(debug_assertions))]
        let metrics=false;''')
    replace('numbers','let (gw, gh)','let style =','')
    replace('numbers','let part = PART_NUMBER_BASE','state.put_glyph','''
        let mut info=[0;7];
        assert_eq!(crate::g2::g2_digit(number.size.to_bits(),glyph.advance.to_bits(),glyph_idx.into(),
            col,u32::try_from(glyphs.len()).expect("glyph count exceeds u32"),state.fault(Fault2d::GlyphsFromLeft) as u32,metrics as u32,&mut info).unwrap(),0);
        let part=info[0];
        let [_,gw,gh,u0,u1,x,y]=info.map(f32::from_bits);
        let at=Vec2::new(x,y);''')
    from pathlib import Path
    replace('numbers','impl Number {','#[derive(Default)]',Path(__file__).with_name('number.rs').read_text())
    replace('numbers','while let Some(old) = out.remove','\n    }\n}', '''
        let mut action=crate::g2::g2_number_drop(idx,0).unwrap();
        while action!=0 {
            idx=action as u32;
            let old=out.remove(owner,idx);
            let id=old.as_ref().and_then(|r|r.payload);
            let reply=match (old.is_some(),id.is_some()){(false,_)=>1,(true,false)=>2,_=>3};
            action=crate::g2::g2_number_drop(idx,reply).unwrap();
            if action>>32!=0 {
                let id=id.unwrap();
                self.cache.remove(id);
                out.free_payload(id);
            }
        }''')
    replace('numbers','if !shared {','        #[cfg(not(exact_baked_shaders))]', '''
        let plan=crate::g2::g2_number_register(shared).unwrap();
        if plan>>8!=0 {r.texture(plan>>8,FONT_ATLAS_SIZE,font::font_atlas_rgba());}
        r.shader_part(plan&255,&[shared as u32]);
''')
    replace('numbers','let Some(number) = number else','let glyphs = font::format_number','''
        let w=number.map(Number::words).unwrap_or_default();
        match crate::g2::g2_number_plan(number.is_some(),w[2],w[9],w[3]).unwrap(){
            0=>{self.remove_from(out,owner,0);continue;},
            204=>refusal::alpha("Number colour"),
            212=>refusal::number(f32::from_bits(w[2])),
            1=>{},
            _=>unreachable!()
        }
        let number=number.unwrap();''')
    replace('sync','let faults = self.faults();','    }\n\n    pub(crate) fn parallax_bits','''
        let (mode,w)=match order{Order::Y=>(0,y.to_bits()),Order::Key(k)=>(1,k as u32)};
        let flags=if cfg!(debug_assertions){self.faults()}else{0};
        let key=crate::g2::g2_sync_order(blend as u32,layer as u16 as u32,mode,w,flags).unwrap();
        if key==u64::MAX{refusal::order_y(y);}
        key''')
    replace('sync','let same = !rewrite','if !same','''
        let old=existing.and_then(|r|r.payload).and_then(|id|cache.get(id));
        let (key,prior)=existing.map_or((0,[0;2]),|r|(r.sort,r.words));
        let same=crate::g2::g2_reuse(rewrite,key,style.sort,prior[0],words[0],prior[1],words[1],
            old.map(|b|&b[..]).unwrap_or_default(),&bytes).unwrap();''')
    replace('sync','self.slots\n            .iter()\n            .flat_map','    }\n}', '''
        crate::g2::g2_cache_hash(0,self.rows.as_flattened()).unwrap()''')
    from pathlib import Path
    replace('sync','    pub(crate) slots: Vec<(PayloadId, [u8; PAYLOAD])>,','\n}',"""
    pub(crate) slots: Vec<(PayloadId, ())>,
    rows: Vec<[u8; PAYLOAD]>,""")
    replace('sync','self.slots.capacity() + self.indexed.capacity()', '\n    }','self.rows.capacity() + self.indexed.capacity()')
    replace('sync','impl GlyphCache {','    #[cfg(debug_assertions)]\n    pub(crate) fn allocated',Path(__file__).with_name('cache.rs').read_text()+'impl GlyphCache {')
    replace('late','// Freed holes','\n    }\n    fn sync(&self, pictures',Path(__file__).with_name('wait.rs').read_text())
    replace('late','if !self.shelf.ready() {','    #[cfg(debug_assertions)]\n    fn seed_scan',Path(__file__).with_name('drain.rs').read_text())
    late=src/'late.rs'
    late.write_text(late.read_text().replace('data::OrderedMap, ','').replace('OrderedMap<Scope, OrderedMap<PayloadId, PicturePayload>>','Vec<(Scope,Vec<(PayloadId, PicturePayload)>)>'))
    replace('late','self.layers\n            .as_ref()', '    }',"""
        let p=self.layers.as_ref().and_then(|l|l.pending());
        match crate::g2::g2_picture_service(p.is_some(),1).unwrap() {
            2=>p.unwrap().seed_scan(),
            4=>{p.unwrap(); unreachable!()},
            _=>unreachable!(),
        }
    """)
    replace('late','if let Some(layers) = &self.layers', '    /// Counts pending',"""
        let p=self.layers.as_ref().and_then(|l|l.pending());
        if crate::g2::g2_picture_service(p.is_some(),0).unwrap()==1 {
            p.unwrap().sync(self.layers.as_ref().unwrap().as_ref(),out);
        }
    }
    """)
    replace('late','self.layers\n            .as_ref()', '    }',"""
        let p=self.layers.as_ref().and_then(|l|l.pending());
        match crate::g2::g2_picture_service(p.is_some(),2).unwrap() {
            3=>p.unwrap().work(),
            _=>panic!("install pictures before counting pending work"),
        }
    """)
    particles=src/'particles.rs'
    text=particles.read_text()
    text=text.replace('fresh || previous[at] != bytes','crate::g2::g2_particle_write(fresh,&previous[at],&bytes).unwrap()')
    text=text.replace('fresh || part != &held.bytes[at * 48..at * 48 + 48]','crate::g2::g2_particle_write(fresh,&held.bytes[at*48..at*48+48],part).unwrap()')
    text=text.replace('let bytes = checked(look.payload(&held.owner, ring));','let bytes=particle_bytes(&look,&held.owner,ring);')
    particles.write_text(text+'\n'+Path(__file__).with_name('generation.rs').read_text())
    replace('particles','let end = checked(look.deadline','let ring = held.history','''
        scope.deadline=Some(Tick(crate::g2::g2_particle_deadline(scope.deadline.map_or(0,|d|d.0),
            &generation_words(&look,None),effect.longest).unwrap()));''')
    replace('particles','if fresh\n                    || record.is_none_or','out.set(','''
        let (old_key,old)=record.map_or((0,[0;2]),|r|(r.sort,r.words));
        if crate::g2::g2_particle_update(fresh,record.is_some(),look.order_y,old_key,sort,
            old[0],words[0],old[1],words[1]).unwrap(){''')
    replace('particle_report','let pivot = if REGIONS','if let Some(place) = placed','''
        let framed=REGIONS && matches!(self.table.rows()[held.look.effect.0 as usize].0.definition,Definition::Framed(..));
        let mut style=[0;3];
        match crate::g2::g2_frame_style(framed,held.look.effect.0,particle.frame as u32,
            u32::from_le_bytes(particle.colour),self.payloads.as_flattened(),&mut style).unwrap(){
            1=>continue,
            2=>{},
            _=>panic!("invalid retained frame"),
        }
        let pivot=[f32::from_bits(style[0]),f32::from_bits(style[1])];
        particle.colour=style[2].to_le_bytes();''')
    replace('particle_report','held.payload.is_none() && held.part == PART',' {',
            'crate::g2::g2_report_reject(held.payload.is_some(),held.part).unwrap()')
    replace('particle_report','if posed.record.words[1] & 15 != KIND','pixel::place_one',"""
            let action=crate::g2::g2_report_route(posed.record.words[1],self.other.pixel_art(),scope.is_some()).unwrap();
            if action==0 {return;}
            if action!=3 {
                let place=if action==2 {
            """)
    replace('particle_report','let at = scope.rows.partition_point','let effect = particle_effect',
            Path(__file__).with_name('report_seek.rs').read_text())
    report=src/'particle_report.rs'
    body=report.read_text().replace('use exact_game_core::math::{atan2, sin_cos};','')
    report.write_text(body[:body.index('    let speed = (particle.velocity')] + '''
        let p=[particle.position.x,particle.position.y,particle.velocity.x,particle.velocity.y,
            particle.spin,particle.stretch,particle.size,pivot[0],pivot[1]];
        let mut points=[0;10];
        assert!(crate::g2::g2_particle_quad(&p.map(f32::to_bits),&mut points).unwrap());
        crate::report::project(points,|p|view.project(Vec3::new(p.x,p.y,particle.position.z)),layer,particle.colour)
    }
''')
