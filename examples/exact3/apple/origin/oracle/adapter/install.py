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
    s=replace(s,'epoch.as_secs_f64() * 1_000. - elapsed','ao_wall(epoch.as_secs_f64(), elapsed).unwrap()')
    s=replace(s,'let seconds = libc','if !ao_local(epoch).unwrap() { return Err(unavailable()); }\n    let seconds = libc')
    s=replace(s,'local.assume_init().tm_gmtoff as f64 / 60.','ao_zone(local.assume_init().tm_gmtoff as i64).unwrap()')
    s=replace(s,'if engine.is_open() {','if ao_open(1,engine.is_open(),false).unwrap()==0 {',2)
    s=replace(s,'if launch.time.is_none() {','if ao_open(1,false,launch.time.is_some()).unwrap() & 1 != 0 {',2)
    s=replace(s,'live + elapsed()','ao_live(live,elapsed()).unwrap()')
    s=replace(s,'offset + at','ao_live(offset,at).unwrap()')
    s=replace(s,'launch.clock.unwrap_or(0.) + elapsed','ao_live(launch.clock.unwrap_or(0.),elapsed).unwrap()')
    path.write_text(s+'\nuse crate::k::*;\n'+Path('oracle/adapter/clock.rs').read_text())
    product(src)

def product(src):
    p=src/'lib.rs'
    s=p.read_text()
    start=s.index('    let Product {',s.index('fn start_with_registry'))
    end=s.index('    exact_origin_start::start_admitted(',start)
    s=s[:start]+'''    let (plan,product,partition)=admission(&envelope,&path,product,None)?;
    let plan=plan.unwrap();
    let row_pairs=product.links.row_pairs;
    let product_links=product.product_links;
'''+s[end:]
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
    for suffix,flag,tag in [('', 'false',2),('_projected','true',3)]:
        needle='fn exact_origin_links_account'+suffix+'(links: *mut c_void) {'
        s=replace(s,needle,needle+f'\n    assert_eq!(k::ao_account({flag}).unwrap(),{tag});')
    s=replace(s,'assert_eq!(status, 0,','assert!(k::ao_draw(status).unwrap(),')
    p.write_text(s+'\n'+Path('oracle/adapter/product.rs').read_text())
    p=src/'collection.rs'
    s=p.read_text()
    i=s.index('    let plan =')
    j=s.index('    exact_origin_start::start_reading',i)
    p.write_text(s[:i]+'''    let (_,product,partition)=admission(&envelope,&path,registry,Some(selection))?;
    let row_pairs=product.links.row_pairs;
'''+s[j:])
