def services(replace,src):
    replace(50,52,'''
        let lookup=cl_elements_tag(tag.as_bytes()).unwrap();
        let t=if lookup==ABSENT{native::tag(tag)}else{tags::tag(tag)}
            .ok_or_else(||unknown_tag(tag,*span))?;''')
    replace(104,105,'''
        let cover_kind=cl_elements_cover(tag.as_bytes(),self.nav_place.primary_scroll(attrs),grouped::covers_viewport(&self.root.view)).unwrap();
        let cover=cover_kind!=0;''')
    replace(115,115,'if cover_kind==2 {')
    replace(141,144,'''
        if cl_elements_omitted(a.name.as_bytes(),a.written,attrs.iter().any(|o|o.name==a.name),opt(shadow_part)).unwrap(){''')
    replace(178,191,'''
        let class_len=expanded.as_ref().map_or(0,Vec::len)+sheet.len();
        let mut order_ids=vec![0;class_len+attrs.len()];
        let length=cl_elements_expand(word(sheet.len()),word(class_len-sheet.len()),expanded.is_some(),&attr_ids(attrs),&mut order_ids).unwrap();
        let pool=sheet.iter().chain(expanded.iter().flatten()).chain(attrs.iter()).collect::<Vec<_>>();
        let expanded_rows=order_ids[..length as usize].iter().map(|&i|pool[i as usize].clone()).collect::<Vec<_>>();
        let expanded=expanded_rows.as_slice();''')
    # The services are Rust dependencies outside the assigned file. The
    # schedule and first refusal come from the K job order.
    def schedule(phase,start,last):
        calls=[s.strip().removesuffix(';') for s in src[start-1:last]]
        arms='\n'.join(f'{i}=>{line},' for i,line in enumerate(calls,[1,11,14,20,22][phase]))
        replace(start,last,'''
            let mut jobs=[0;10];
            let count=cl_elements_checks('''+str(phase)+''',&mut jobs).unwrap();
            for job in &jobs[..count as usize]{
                match *job {
                '''+arms+'''
                _=>unreachable!()
                }
            }''')
    schedule(0,217,226)
    replace(248,255,'''
        let leftovers=expanded.iter().map(|a|u8::from(native::leftover(tag,a))).collect::<Vec<_>>();
        let mut kept=vec![0;expanded.len()];
        let result=cl_elements_recover(&attr_ids(expanded),&leftovers,word(class_len),&mut kept).unwrap();
        (Some(kept[..result as u32 as usize].iter().map(|&i|expanded[i as usize].clone()).collect()),(result>>32) as usize)''')
    replace(259,260,'')
    replace(261,261,src[260].replace('crate::images::check_tag(tag, expanded)?;', '''
        let mut jobs=[0;3];
        let count=cl_elements_checks(1,&mut jobs).unwrap();
        for job in &jobs[..count as usize]{
            match job {
                11=>self.check_svg(tag,parent_tag,expanded)?,
                12=>shorthands::check_text_box(tag,parent_tag,expanded)?,
                13=>crate::images::check_tag(tag,expanded)?,
                _=>unreachable!()
            }
        }'''))
    schedule(2,340,345)
    schedule(3,411,412)
    schedule(4,892,893)
    replace(703,718,'''
        let multicol=flex.and_then(|f|tags::multicol_on_flex(f,a).err());
        let toggle=crate::handlers::unheard_toggle(tag,expanded,a);
        match cl_elements_dispatch(attr_id(a),multicol.is_some(),native::leftover(tag,a),refused.contains(&a.name.as_str()),
            dataset::paint_part(&a.name),dataset::word(&a.name).is_some(),toggle.is_some()).unwrap(){
            1=>{self.errors.push(multicol.unwrap());continue}
            2=>continue,
            3=>{self.errors.push(toggle.unwrap());continue}
            0=>(),_=>unreachable!()
        }''')
    replace(839,839,'''
        let after=cl_elements_after(t.node_type as u32,opt(button.as_ref().map(|b|b.native)),routes::split_placeholder(expanded).is_some(),
            bindings.iter().any(|b|b.kind==BindingKind::Style && b.id==StyleId::Appearance as u16)).unwrap();
        if after&1!=0 {''')
    replace(846,850,'if after&2!=0 {')
    replace(858,858,'if after&4!=0 {')
    replace(1237,1248,'''
         .and_modify(|known|{
             let equal=known.as_ref().is_some_and(|s|s.font==style.font && s.layout==style.layout && s.native==style.native);
             let axis=known.as_ref().and_then(|s|s.parent_horizontal_flex);
             match cl_elements_style(known.is_some(),equal,opt(axis),opt(style.parent_horizontal_flex)).unwrap(){
                0=>*known=None,1=>(),2=>known.as_mut().unwrap().parent_horizontal_flex=None,_=>unreachable!()
             }
         })''')
    replace(1207,1207,'let style=warnings::TextStyle{')
    replace(1262,1265,'''
        let look=cl_elements_look(state.as_bytes()).unwrap();
        let named=match look{1=>"hover",2=>"focus-visible",_=>unreachable!()};''')
    replace(1307,1310,'let state=look as u8;')
    def original(start,last):
        return ''.join(src[start-1:last])
    node=original(1374,1382).replace('let id = self.b.node(', 'id=Some(self.b.node(').replace(');','));')
    site=original(1402,1432).replace('                button,','                button.take(),').replace('                look_sites,','                std::mem::take(&mut look_sites),')
    site=site.replace('                omitted_readers\n','                std::mem::take(&mut omitted_readers)\n').replace('                look_omissions\n','                std::mem::take(&mut look_omissions)\n')
    site=site.replace('look_omissions.extend(omitted_readers);','look_omissions.append(&mut omitted_readers);')
    choices=original(1433,1441).replace('in row_choices','in std::mem::take(&mut row_choices)').replace('((id.0 as u64) << 32) | row as u64','cl_elements_site_key(id.0,row.into()).unwrap()')
    replace(1374,1442,'''
        let mut jobs=[0;6];
        let count=cl_elements_publish(!look_rows.is_empty(),self.sites.is_some(),self.authored_choices.is_some(),&mut jobs).unwrap();
        let mut id=None;
        let mut button=button;
        for &job in &jobs[..count as usize]{
            if job==1{'''+node+'''continue}
            let id=id.unwrap();
            if job==2 {self.b.set_looks(id,&look_rows);continue}
            let sites=self.sites.as_mut().unwrap();
            let origins=origins.as_deref().unwrap();
            match job{
                3=>{let authored=self.authored_choices.as_ref().unwrap();
                '''+original(1388,1398).replace('origins.as_deref().expect("site origins")','origins')+'''
                }
                4=>sites.record_bindings(id,self.b.plan(),attrs,&bindings,origins),
                5=>{'''+site+'''}
                6=>{'''+choices+'''}
                _=>unreachable!()
            }
        }
        let id=id.unwrap();''')
