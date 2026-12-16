"""Replace function bodies only. Keep test modules and Rust signatures intact."""
def body(code, name, replacement):
    index=code.index('fn '+name)
    start=code.index('{',index)
    indent=code[code.rfind("\n",0,index)+1:index]
    end=code.index("\n"+" "*(len(indent)-len(indent.lstrip()))+"}",start)
    return code[:start+1]+'\n'+replacement+code[end:]


def publication(code):
    from pathlib import Path
    code=keyed(accounting(code))
    code=body(code,'header_flags', '''
    let declaration=site.declaration;
    let appearance=row.layout.map_or(0, |l| l.appearance as u32);
    let flags=fields_bindings::ce_header_flags(SELECT,appearance,declaration,true).unwrap();
    if flags==0 { return 0; }
    let section=fields_section(plan,declaration);
    fields_bindings::ce_header_flags(SELECT,appearance,declaration,section).unwrap()''')
    code=body(code,'editor_flags', '''
    let tag=row.properties.owned(StringProperty::SemanticTag).unwrap().unwrap_or_default();
    fields_bindings::ce_editor_flags(tag.as_bytes(),row.layout.map_or(0, |l| l.appearance as u32),cfg!(exact_host_appkit)).unwrap()''')
    code=body(code,'sort_removals', '''
    let mut order=Order(Vec::new());
    exact_scene::each_side(&mut order);
    let (mut tables,mut keys):(Vec<_>,Vec<_>)=removals.iter().map(|r|(r.table,r.key)).unzip();
    fields_sort(&order.0,&mut tables,&mut keys,1048576);
    for ((r,t),k) in removals.iter_mut().zip(tables).zip(keys) {
        *r=exact_scene::Removal::new(k,t);
    }''')
    code+='\n'+Path('oracle/adapter/sort.rs').read_text()
    split='''
    use exact_core::scene_delta::columns::Value;
    let held=row.properties.carried();
    let split=match held.as_ref().and_then(|s|s.get(PropId::NavigationSplit as u16)) {
        Some(Value::Str(s))=>s.try_string().unwrap(), _=>String::new()
    };
'''
    code=body(code,'is_split_placeholder',split+'''
    fields_bindings::ce_is_split_placeholder(split.as_bytes()).unwrap()''')
    code=body(code,'navigates',split+'''
    fields_bindings::ce_navigates(row.properties.string(StringProperty::NavigationKey).is_some(),
        row.properties.string(StringProperty::NavigationBack).is_some(),split.as_bytes()).unwrap()''')
    return code


def carried(code):
    from . import reader
    from pathlib import Path
    for fragment in Path('oracle/adapter/native.rs').read_text().split('// @')[1:]:
        name,replacement=fragment.rstrip().split('\n',1)
        code=body(code,name+'(',replacement)
    code=reader.install(code,body)
    code=columns(code)
    code=body(code,'button_policy', '''
    use exact_core::scene_delta::columns::Value;
    use exact_core_plan::vocab::PropId;
    let set=properties.carried();
    let style=match set.as_ref().and_then(|s|s.get(PropId::ButtonStyle as u16)) {
        Some(Value::Str(s))=>Some(s.try_string().unwrap()),_=>None
    };
    fields_bindings::ce_button_policy(style.is_some(),style.as_deref().unwrap_or("").as_bytes(),
        properties.flag(PropId::Disabled as u16).unwrap_or(false)).unwrap()''')
    code=body(code,'markdown_text',Path('oracle/adapter/markdown.rs').read_text())
    for name,field,var in [('image_is_lazy','Loading','props'),('markdown(','Markup','properties')]:
        code=body(code,name,'''
    use exact_core::scene_delta::columns::Value;
    let set='''+var+'''.carried();
    let s=match set.as_ref().and_then(|s|s.get(exact_schema::PropId::'''+field+''' as u16)) {
        Some(Value::Str(s))=>s.try_string().unwrap_or_default(), _=>String::new()
    };
    fields_bindings::ce_'''+name.rstrip('(')+'''(s.as_bytes()).unwrap()''')
    code=body(code,'image_edges', '''
    use exact_core::scene_delta::columns::Value;
    let held=row.properties.carried();
    let s=match held.as_ref().and_then(|set|set.get(exact_schema::PropId::SafeAreaExtend as u16)) {
        Some(Value::Str(s))=>s.try_string()?, _=>String::new()
    };
    Ok(fields_bindings::ce_image_edges(row.layout.is_some_and(|l|l.direction==exact_core_plan::Direction::Rtl),s.as_bytes()).unwrap())''')
    code=body(code,'progress_valued_state', '''
    use exact_core::scene_delta::columns::Value;
    let value=props.owned(exact_core::scene_delta::StringProperty::Value)?;
    let held=props.carried();
    let max=match held.as_ref().and_then(|set|set.get(exact_schema::PropId::Max as u16)) {
        Some(Value::Str(s))=>s.try_string().unwrap_or_default(), _=>String::new()
    };
    let n=fields_bindings::ce_progress_valued_state(value.is_some(),value.as_deref().unwrap_or("").as_bytes(),max.as_bytes()).unwrap();
    Ok(u32::try_from(n).ok())''')
    return code+'\n#[cfg(exact_native)]\n'+Path('oracle/adapter/zero.rs').read_text()


def columns(code):
    from pathlib import Path
    code+=Path('oracle/adapter/columns.rs').read_text()
    code=body(code,'carried(','''
        let Some(set)=self.properties(node).and_then(|props| props.carried()) else {
            return Vec::new();
        };
        fields_carried(set.as_ref())''')
    code=body(code,'video_props(','''
    use exact_core::scene_delta::{columns::Value,StringProperty};
    use exact_core_plan::vocab::PropId;
    let set=properties.carried()?;
    let tag=properties.owned(StringProperty::SemanticTag).ok().flatten().unwrap_or_default();
    let src=match set.get(PropId::Src as u16) {
        Some(Value::Str(s)) => s.try_string().ok()?, _ => String::new(),
    };
    let word=video_columns(set.as_ref());
    let flags=u32::try_from(fields_bindings::ce_video_props(true,tag.as_bytes(),src.as_bytes(),word).unwrap()).ok()?;
    Some(VideoRow{flags,src})''')
    code=body(code,'native_view_payload(','''
    use exact_core::scene_delta::columns::Value;
    use exact_core_plan::vocab::PropId;
    let set=properties.carried()?;
    let read=|id| match set.get(id) {Some(Value::Str(s))=>s.try_string().ok(),_=>None};
    let tag=read(PropId::NativeViewModuleName as u16)?;
    let props=read(PropId::NativeViewProps as u16);
    let bytes=props.as_deref().unwrap_or("").as_bytes();
    let mut dst=vec![0;tag.len()+3+bytes.len()];
    let n=fields_bindings::ce_native_view_payload(tag.as_bytes(),bytes,props.is_some(),&mut dst).unwrap();
    if n==0 {return None}
    dst.truncate(usize::try_from(n).unwrap());
    Some(String::from_utf8(dst).unwrap())''')
    code=body(code,'parse_keyboard_event(','''
    use exact_plan::Value;
    let mut row=[0;5];
    if fields_bindings::ce_parse_keyboard_event(payload.as_bytes(),&mut row).unwrap()!=0 {return None}
    let word=|i:usize| &payload[row[i] as usize..(row[i]+row[i+1]) as usize];
    let flag=|mask:u32| Value::Bool(row[4]&mask!=0);
    let record=Value::record(vec![Value::str(word(0)),flag(1),flag(2),flag(4),flag(8),
        Value::str(word(2)),flag(16),flag(32)]);
    Some((word(0).to_owned(),record))''')
    code=body(code,'range_bounds_from_props(','''
    use exact_core::scene_delta::columns::Value;
    use exact_core_plan::vocab::PropId;
    let mut texts=[String::new(),String::new(),String::new()];
    let mut bits=[0;3];
    let mut kinds=0;
    let held=properties.carried();
    for (i,id) in [PropId::Min,PropId::Max,PropId::Step].into_iter().enumerate() {
        let kind=match held.as_ref().and_then(|s|s.get(id as u16)) {
            Some(Value::Int(n))=>{bits[i]=*n as u64;2}
            Some(Value::Float(b))=>{bits[i]=*b;3}
            Some(Value::Str(s))=>{texts[i]=s.try_string().unwrap_or_default();0}
            _=>1
        };
        kinds|=kind<<(i*2);
    }
    let mut out=[0;3];
    let [a,b,c]=bits;
    assert_eq!(fields_bindings::ce_range_bounds_from_props(texts[0].as_bytes(),
        texts[1].as_bytes(),texts[2].as_bytes(),kinds|fields_zero::range(),a,b,c,&mut out).unwrap(),0);
    let [lo,hi,step]=out.map(f64::from_bits);
    (lo,hi,(step!=0.0).then_some(step))''')
    code=body(code,'sanitize_range_value(','''
    f64::from_bits(fields_bindings::ce_sanitize_range_value(min.to_bits(),max.to_bits(),
        step.unwrap_or(0.0).to_bits(),value.to_bits()).unwrap())''')
    code=body(code,'shortcut_prop(','''
    use exact_core::scene_delta::columns::Value;
    use exact_core_plan::vocab::PropId;
    let set=properties.carried()?;
    let Value::Str(s)=set.get(PropId::AccessibilityKeyShortcuts as u16)? else {return None};
    let word=s.try_string().ok()?;
    fields_bindings::ce_shortcut_prop(word.as_bytes()).unwrap().then_some(word)''')
    return code


def accounting(code):
    code=body(code,'extent(t:', '''
    struct Sizes<'a>(&'a exact_scene::Sides, Vec<u32>, Vec<u32>);
    impl exact_scene::Visit for Sizes<'_> {
        fn side<R: exact_scene::Side>(&mut self) {
            for (_,text) in R::of(self.0).values() {
                self.1.push(core::mem::size_of::<(u64,R,String)>() as u32);
                self.2.push(text.len().try_into().unwrap());
            }
        }
    }
    let mut rows=Sizes(&t.sides,vec![],vec![]);
    exact_scene::each_side(&mut rows);
    let children:Vec<u32>=t.items.iter().map(|item|item.children.len().try_into().unwrap()).collect();
    let mut totals=[0;2];
    assert_eq!(fields_bindings::ce_extent(true,core::mem::size_of::<Item>() as u32,
        &children,&rows.1,&rows.2,&mut totals).unwrap(),0);
    (totals[0],totals[1])''')
    code=body(code,'extent(_:', '''
    let mut totals=[0;2];
    assert_eq!(fields_bindings::ce_extent(false,0,&[],&[],&[],&mut totals).unwrap(),0);
    (totals[0],totals[1])''')
    return body(code,'fault(', '''
    use exact_core::CoreFault::*;
    let (tag,reason)=match e {
        DivByZero=>(0,0),CycleDetected=>(1,0),InvalidPhase=>(2,0),
        StepBudgetExceeded=>(3,0),DepthBudgetExceeded=>(4,0),InvalidOpcode=>(5,0),
        UnsupportedOpcode=>(6,0),TypeMismatch=>(7,0),StackUnderflow=>(8,0),
        OutOfBounds=>(9,0),AllocationRefused=>(10,0),ResourceExhausted=>(11,0),
        InvalidPlan=>(12,0),MalformedRecord=>(13,0),MalformedStyle=>(14,0),
        IntegerOverflow=>(15,0),StaleSlot=>(16,0),StaleBase=>(17,0),
        BudgetExceeded=>(18,0),StaleScope=>(19,0),
        LayoutRefused(key)=>{
            use exact_core::layout_seam::LayoutRefusalKey::*;
            (20,match key {
                GridTrackLimit=>0,WritingMode=>1,PositionedBlockAlignment=>2,
                UnlinkedFlex=>3,UnlinkedGrid=>4,UnlinkedInline=>5,
                UnlinkedColumns=>6,UnlinkedSolver=>7,Space=>8,Fragmentation=>9,
                Length=>10,Leaf=>11,Node=>12,FontRange=>13,
            })
        }
    };
    let mut dst=[0;96];
    let n=fields_bindings::ce_fault(tag,reason,&mut dst).unwrap();
    assert!(n>0);
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()''')


def keyed(code):
    from pathlib import Path
    start=code.index("    pub backs:",code.index("struct Keyed {"))
    code=code[:start]+"""    pub backs: fields_index::Ids,
    pub nodes: fields_index::Nodes,
    pub by_key: fields_index::Buckets,"""+code[code.index("\n}",start):]
    code+="\n"+Path("oracle/adapter/index.rs").read_text()
    code=body(code,'repeated_site(','''
        let mut cache=[0;2];
        #[cfg(exact_host_appkit)]
        let slot=self.repeated.borrow().get(&declared.0).copied();
        #[cfg(not(exact_host_appkit))]
        let slot:Option<Option<(Kind,Site)>>=None;
        if let Some(hit)=slot {
            cache=[1,(u64::from(declared.0)<<32)|u64::from(hit.is_some())];
        }
        let lookup=|cache:&mut [u64],supplied,handle| fields_bindings::ce_repeated_site(
            SELECT,cfg!(exact_host_appkit),declared.0,supplied,handle,cache).unwrap();
        let found=lookup(&mut cache,false,0);
        if found>=0 {return slot.unwrap()}
        assert_eq!(found,-1);
        #[cfg(test)]
        self.repeated_reads.set(self.repeated_reads.get()+1);
        let value=self.fields_declared(declared);
        let stored=lookup(&mut cache,true,u32::from(value.is_some()));
        assert!(stored>=0);
        #[cfg(exact_host_appkit)]
        if cache[0]!=0 {self.repeated.borrow_mut().insert(declared.0,value);}
        value''')
    code=body(code,'holds(','''
        let keyed=fields_bindings::ce_keyed_holds(&self.nodes.words,node).unwrap();
        fields_bindings::ce_fields_keyed_present(node,keyed,self.backs.contains(&node)).unwrap()''')
    code=body(code,'walked_with_key(','''
        self.fields_apply(host.node,true,host.row.properties.string(
            StringProperty::NavigationBack).is_some(),key,host.outlet);''')
    code=body(code,'put(','''
        self.fields_apply(node,false,false,keyed.map(|p|p.0),keyed.map(|p|p.1));''')
    return code+'\n'+Path('oracle/adapter/plan.rs').read_text()
