"""Keep original tests, signatures, cfgs and host types in a disposable mirror."""
from pathlib import Path

def replace(s, before, after, count=1):
    assert s.count(before)==count,(before,s.count(before))
    return s.replace(before,after)

def body(s, name, text):
    at=s.index('fn '+name+'(')
    brace=s.index('{',at)
    indent=s[s.rfind('\n',0,at)+1:at]
    indent=indent[:len(indent)-len(indent.lstrip())]
    end=s.index('\n'+indent+'}',brace)
    return s[:brace+1]+'\n'+text+s[end:]

def install(out,work):
    src=out/'src'
    lib=src/'lib.rs'
    with lib.open('a') as f:
        f.write(f'\n#[path="{work}/abi/ao.rs"] mod k;\n')
    path=src/'clock.rs'
    s=path.read_text()
    for name in ('bracket_wall','boot_clock'):
        i=s.index('fn '+name+'(')
        s=s[:i]+s[s.index('\n}',i)+2:]
    i=s.index('fn wall_time(')
    s=s[:i]+Path('oracle/adapter/time.rs').read_text()+s[s.index('fn open_location('):]
    s=replace(s,'format!("unknown location {url}: {error:?}; open exact3:///")','crate::diagnostic(5,0,url,&format!("{error:?}"))')
    with lib.open('a') as f:
        f.write(Path('oracle/adapter/diagnostic.rs').read_text())
    s=replace(s,'if engine.is_open() {','if ao_open(1,engine.is_open(),false).unwrap()==0 {',2)
    s=replace(s,'if launch.time.is_none() {','if ao_open(1,false,launch.time.is_some()).unwrap() & 1 != 0 {',2)
    i=s.index('pub(super) fn open_clocked(')
    prefix=s[:i]
    s=s[i:]
    s=replace(s,'ao_open(1,false','ao_open(2,false')
    s=replace(s,'ao_open(1,engine.is_open(),false).unwrap()==0','ao_open(mode,engine.is_open(),false).unwrap() & 2 == 0')
    s=replace(s,'    facts: impl FnOnce','    mode: u32,\n    facts: impl FnOnce')
    s=replace(s,'        |launch, offset, elapsed|','        2,\n        |launch, offset, elapsed|')
    s=replace(s,'        |_, _, _| Ok(())','        3,\n        |_, _, _| Ok(())')
    s=prefix+s
    s=replace(s,'zero.elapsed().as_secs_f64() * 1_000.','ao_wall(zero.elapsed().as_secs_f64(),0.).unwrap()')
    s=replace(s,'live + elapsed()','ao_live(live,elapsed()).unwrap()')
    s=replace(s,'offset + at','ao_live(offset,at).unwrap()')
    s=replace(s,'launch.clock.unwrap_or(0.) + elapsed','ao_live(launch.clock.unwrap_or(0.),elapsed).unwrap()')
    s=replace(s,'launch.clock.unwrap_or(0.)','ao_offset(launch.clock.is_some(),launch.clock.unwrap_or(f64::NAN)).unwrap()',2)
    s=replace(s,'    )??;', '''    ).and_then(|x|x);
    let opened=match ao_lend(false,opened.is_ok()).unwrap() {
        0=>return Err(opened.unwrap_err()),1=>opened.unwrap(),_=>unreachable!()
    };''')
    i=s.index('    assert_eq!(\n        engine.live_clock(')
    s=s[:i]+'''    let verdict=engine.live_clock(Box::new(move || ao_live(live,elapsed()).unwrap()));
    match ao_lend(true,verdict==Verdict::Accepted).unwrap() {
        2=>Ok((opened,Some(offset))),
        3=>panic!("live clock refused: {verdict:?}"),
        _=>unreachable!()
    }
}
'''
    path.write_text(s+'\nuse crate::k::*;\n'+Path('oracle/adapter/clock.rs').read_text())
    product(src)
    attempt(src)
    from . import view
    view.install(src,work)

def product(src):
    p=src/'lib.rs'
    s=p.read_text()
    s=replace(s,'{collection_partition, NativeDirectory}', 'NativeDirectory')
    s=body(s,'create_links',"""
    let spec=k::ao_bind(clock.into(),cfg!(feature="timer")).unwrap();
    let mut links=OriginRegistry::core();
    links.open_at_creation=spec&16!=0;
    Product::selected(links,ClockEntries::from_bits((spec&7) as u8),spec&8!=0).into_raw()""")
    s=body(s,'start_with_registry',"""
    launch(None,envelope,path,session,platform,viewport,silent,wake,product,
        #[cfg(feature="startup-probe")] probe)""")
    i=s.index('/// Refuse, before the lease')
    s=s[:i]+s[s.index('/// Select requests with account',i):]
    for method,action in [('lists',5),('seek',6),('requests',0),('account_requests',1)]:
        s=replace(s,'(*links.cast::<Product>()).links.select_'+method+'();',
                  f'register(&mut (*links.cast::<Product>()).links,{action});')
    i=s.index('        #[cfg(not(feature = "projected-order"))]',s.index('fn selected('))
    j=s.index('        Self {',i)
    s=s[:i]+'''        let mask=k::ao_product(cfg!(feature="projected-order"),cfg!(feature="notebook-write-stamps")).unwrap();
        let read:fn(&[u8],Admission)->Result<CollectionPlan,exact_plan::collection::Error>=match mask&255 {
            0=>CollectionPlan::decode_flat,
            #[cfg(feature="projected-order")]
            1=>CollectionPlan::decode,
            _=>unreachable!(),
        };
        let product_links=ProductLinks{
            collection:match (mask>>8)&255 {
                0=>CollectionLinks::FLAT,
                #[cfg(feature="projected-order")]
                8=>CollectionLinks::FLAT.with_projected_order(),
                #[cfg(feature="notebook-write-stamps")]
                40=>CollectionLinks::NOTEBOOK,
                _=>unreachable!(),
            },
            writer:match mask>>16 {
                0=>None,
                #[cfg(feature="projected-order")]
                1=>ProjectedOrigin::LINKS,
                _=>unreachable!(),
            },
        };
'''+s[j:]
    s=replace(s,'let projected = plan.projected_order().is_some();','let projected = k::ao_product(plan.projected_order().is_some(),false).unwrap() & 65536 != 0;')
    s=body(s,'exact_origin_links_projected',"""
    let p=&mut *links.cast::<Product>();
    let mask=k::ao_product(true,false).unwrap();
    p.read=match mask&255 {0=>CollectionPlan::decode_flat,1=>CollectionPlan::decode,_=>unreachable!()};
    p.product_links=ProductLinks{
        collection: match (mask>>8)&255 {
            0=>CollectionLinks::FLAT,8=>CollectionLinks::FLAT.with_projected_order(),
            _=>unreachable!(),
        },
        writer: if mask>>16==1 {ProjectedOrigin::LINKS}else{None},
    };""")
    for suffix,flag,tag in [('', 'false',2),('_projected','true',3)]:
        decoder='decode_flat' if tag==2 else 'decode'
        s=body(s,'exact_origin_links_account'+suffix,f'''
    let p=&mut *links.cast::<Product>();
    p.read=match k::ao_account({flag}).unwrap() {{
        {tag}=>|bytes,admission|CollectionPlan::decode_account(bytes,admission,CollectionPlan::{decoder}).map(|(plan,_)|plan),
        _=>unreachable!(),
    }};''')
    s=replace(s,'assert_eq!(status, 0,','assert!(k::ao_draw(status).unwrap(),')
    i=s.index('    let mut collecting =')
    j=s.index('\n}',i)
    s=s[:i]+"""
    let result=match k::ao_style(0,true).unwrap() {
        1=>Collecting::from_styled_dynamic(selection,session,platform,viewport,origin),
        _=>unreachable!(),
    };
    let mut engine=match k::ao_style(1,result.is_ok()).unwrap() {
        2=>result.unwrap(),4=>return Err(result.err().unwrap()),_=>unreachable!(),
    };
    engine.set_row_pairs(row_pairs);
    match k::ao_style(2,true).unwrap() {
        3=>Ok(OriginEngine(engine)),_=>unreachable!(),
    }"""+s[j:]
    p.write_text(s+'\n'+Path('oracle/adapter/product.rs').read_text()+Path('oracle/adapter/collection.rs').read_text())
    p=src/'collection.rs'
    s=p.read_text()
    # Materialize the one Rust const from K. All other decisions run live.
    import re
    tag=re.search(r'^const AO_PROJECTED: u32=(\d+)$',Path('collection.lsrk').read_text(),re.M).group(1)
    s=replace(s,'= CollectionLinks::FLAT.with_projected_order();',
        '= match '+tag+' { 8 => CollectionLinks::FLAT.with_projected_order(), _=>panic!("invalid table") };')
    s=body(s,'projected',"""
    launch(Some(selection),envelope,path,session,platform,viewport,silent,wake,registry,
        #[cfg(feature="startup-probe")] probe)""")
    p.write_text(s)

def attempt(src):
    p=src/'attempt.rs'
    s=p.read_text()
    s=s[:s.index('impl From<StartRefused>')]+s[s.index('/// # Safety'):]
    s=body(s,'signal','        drive_wake(self,false,false,||unreachable!())')
    s=body(s,'drop','        drive_wake(self,true,false,||unreachable!())')
    s=replace(s,'probe.notification();\n            wake.signal();','drive_wake(&wake,false,true,||probe.notification());')
    i=s.index('impl Attempt {')
    s=s[:i]+s[s.index('/// # Safety',i):]
    s=replace(s,'    phase: Phase,','    state: [u32;1],\n    phase: Phase,')
    s=replace(s,'    let phase = match result {','''    let mut state=[3];
    let initial=if result.is_ok(){0}else{2};
    let slot=ao_attempt(&mut state,initial).unwrap();
    let phase = match (slot,result) {''')
    s=replace(s,'Ok(starting) => Phase::Waiting(starting),','(0,Ok(starting)) => Phase::Waiting(starting),')
    s=replace(s,'Err(refused) => refused.into(),','(2,Err(refused))=>refused.into(),_=>unreachable!(),')
    s=replace(s,'        phase,','        state, phase,')
    i=s.index('    let path = PathBuf::from(CStr')
    j=s.index('            Box::new(PlatformStyledMeasure',i)
    s=s[:i]+"""    let path=host_path(path);
    let mut frame=[0;3];
    let read=match ao_begin(&mut frame,false).unwrap() {
        1=>std::fs::read(host_path(envelope_path)),
        _=>unreachable!(),
    };
    let result=match ao_begin(&mut frame,read.is_ok()).unwrap() {
        2=>exact_apple_origin_start(
            read.unwrap(),path,frame[1],
"""+s[j:]
    s=replace(s,'Duration::from_secs(2)','Duration::from_secs(frame[2])')
    s=replace(s,'Err(error) => Err(StartRefused {','3=>Err(StartRefused {')
    s=replace(s,'format!("{error}; embed origin.plan and rebuild")','crate::diagnostic(6,0,&read.unwrap_err().to_string(),"")')
    s=replace(s,'        }),\n    };\n    let mut state','        }),\n        _=>unreachable!(),\n    };\n    let mut state')
    s=body(s,'exact_origin_pump','    pump(&mut *raw,ready)')
    s=body(s,'exact_origin_deadline_ns','''    let deadline=(*raw).waiting().expect("read a waiting attempt's deadline").deadline();
    let d=deadline.checked_duration_since(Instant::now());
    let t=d.unwrap_or_default();
    ao_remaining(d.is_some(),t.as_secs(),t.subsec_nanos()).unwrap()''')
    s=body(s,'exact_origin_drop','''    let mut owner=Box::from_raw(raw);
    owner.dispose();''')
    p.write_text(s+'\nuse crate::k::*;\n'+Path('oracle/adapter/attempt.rs').read_text())
    p=src/'directory.rs'
    s=p.read_text()
    for method,expr in [
        ('open_next','self.acquire(path,None,None).map(Option::unwrap)'),
        ('open_next_when','self.acquire(path,None,Some(admit))'),
        ('open','self.acquire(path,Some(epoch),None).map(|v|v.unwrap().0)'),
        ('close','self.release(Some(handle),None)'),
        ('destroy','self.release(None,Some(path))')]:
        s=body(s,method,'        '+expr)
    p.write_text(s+'\n'+Path('oracle/adapter/directory.rs').read_text())
