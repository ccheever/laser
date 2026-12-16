"""Replace selected bodies only in the isolated workspace. Tests stay intact."""
from pathlib import Path
import os, shutil, re, hashlib

def edit(src,name,body):
    at=src.index('fn '+name+'(')
    first=src.index('{',at)+1
    last=src.index('\n}',first)
    return src[:first]+'\n'+body+src[last:]

def wrap(src, name, op, values, args, call, setup='', plain=False):
    at=src.index('fn '+name+'(')
    first=src.index('{',at)+1
    last=src.index('\n}',first)
    if capture:
        body=src[first:last]
        if name=='inspector_sites': setup='let original=json.clone();'; args='&original'
        setup=setup.replace('let mut scratch=vec![0; capacity];','')
        result='Ok(answer.clone())' if plain else 'answer'
        new=f'''{setup}
        let answer=(||{{{body}
        }})();
        crate::mutation::observe("{op}",&[{values}],&[{args}],&{result});
        answer'''
    else:
        new=setup+'\n    '+call+('.unwrap()' if plain else '')
    return edit(src,name,new)

def host(src):
    flags='''let flags=[crate::window_mode::enabled(plan),crate::mode::retained(plan),
        crate::leaf_updates::enabled(plan),!plan.component_uses.is_empty(),census.session_selection,
        reply_cause,census.sites.iter().any(|site|site.get("tuple").is_some()),
        crate::resource::sources::keyed(plan),visit,census.uses_omitted_style_reader(),
        census.paint.as_ref().is_some_and(|paint|paint.install_ranges),census.editable_button_layout]
        .into_iter().enumerate().fold(0u32,|v,(i,b)|v|((b as u32)<<i));'''
    if not capture:
        flags=flags.replace('census.sites.iter().any(|site|site.get("tuple").is_some())','false')
        flags+="""
        let mut keys=Vec::new();
        let mut ends=Vec::new();
        for object in census.sites.iter().filter_map(serde_json::Value::as_object){
            for key in object.keys(){
                keys.extend_from_slice(key.as_bytes());
                ends.push(keys.len().try_into().unwrap());
            }
        }"""
    src=wrap(src,'host_runtime','host_emit','flags','',
        'k::write(32768,|dst| k::web_mutation_site_host(flags,&keys,&ends,dst))', flags)
    for name,op,arg,spec,plain in [
        ('host_reply','reply','template','1,0,reply_cause as u8',False),
        ('reply_recovery','reply','template','0,reply_source as u8,reply_cause as u8',False),
        ('omitted_style_runtime','omitted','base','',False),
        ('checkpoint','checkpoint','template','late as u8,kind',False),
        ('request_template','request_template','source','writes as u8,scheduled as u8',True),
        ('inspector_sites','inspector','&json','',True)]:
        setup='let kind=instances.map_or(0u8,|s|1+s.keeps() as u8);' if name=='checkpoint' else ''
        params=','.join(f'({a}) as u32' for a in spec.split(',') if a)
        args=(spec+',') if spec else ''
        data=arg.strip('&')
        src=wrap(src,name,op,params,arg,
            f'k::write({data}.len()+512,|dst| k::web_mutation_{op}({data}.as_bytes(),{args}dst))',setup,plain)
    setup='''let a=plan.fetches.first().map(|f|plan.str(plan.sources[f.source.0 as usize].name));
    let b=plan.resources.first().map(|r|plan.str(r.name));
    let c=plan.mutations.first().map(|m|plan.str(plan.slots[m.slot.0 as usize].name));
    let mask=(a.is_some() as u8)|((b.is_some() as u8)<<1)|((c.is_some() as u8)<<2);
    let (a,b,c)=(a.unwrap_or(""),b.unwrap_or(""),c.unwrap_or(""));'''
    if capture:
        i=src.index('    let source = plan',src.index('fn local_request_rows'))
        j=src.index('\n}',i)
        src=src[:i]+setup+'\nlet answer: Checked<()>=(||{'+src[i:j]+'''})();
        super::observe("local_rows",&[mask as u32],&[a,b,c],&Ok(answer.clone().err().unwrap_or_default()));
        answer'''+src[j:]
    else:
        src=edit(src,'local_request_rows','''
        let view=mutation_view::view(plan);
        let code=mutation_view::code(plan);
        let fetches:Vec<_>=plan.fetches.iter().map(|f|f.source.0).collect();
        let sources:Vec<_>=plan.sources.iter().map(|s|s.name.0).collect();
        let mutations:Vec<_>=plan.mutations.iter().map(|m|m.slot.0).collect();
        let slots:Vec<_>=plan.slots.iter().map(|s|s.name.0).collect();
        let err=k::write(128,|dst| k::web_mutation_first_request(&fetches,&sources,&code.resources,
            &mutations,&slots,&view.strs,&view.text,dst))?;
        if err.is_empty(){Ok(())}else{Err(err)}''')
        src=src.replace('fn mutation_sends(plan: &Plan)', 'fn mutation_sends(plan: &Plan, writes:&[k::WebMutationWrite])')
        src=edit(src,'mutation_sends',Path('oracle/adapter/actions.rs').read_text())
    at=src.index('    if DELIVERY_MARKERS')
    draw=src.index('    let source = crate::drawing::turn',at)
    pick=src.index('    let source = if local {',draw)
    end=src.index('\n}',pick)
    if capture:
        src=src[:at]+'''    let validation:Checked<String>=(||{'''+src[at:draw]+'''
        Ok(String::new())})();
        super::observe("delivery",&[],&[source],&validation);
        validation?;'''+src[draw:pick]+'''
        let answer:Checked<String>=(||{let source=source.clone();'''+src[pick:end]+'''})();
        super::observe("transaction",&[local as u32],&[&source],&answer);
        answer'''+src[end:]
    else:
        src=src[:at]+Path('oracle/adapter/wire.rs').read_text()+src[end:]
    return src

def gates(src):
    for keyed,name in enumerate(['resource_gate','keyed_gate']):
        setup=('let stand_in="";' if keyed else '')+'''
        let g=gates.first().map_or("",String::as_str);
        let m=gates.get(1).map_or("",String::as_str);'''
        src=wrap(src,name,'gate',str(keyed)+',gates.len() as u32','g,m,stand_in',
          f'k::write(128+g.len()+m.len()+stand_in.len(),|dst|k::web_mutation_gate({keyed},gates.len() as u32,g.as_bytes(),m.as_bytes(),stand_in.as_bytes(),dst))',setup,True)
    src=wrap(src,'guard_gates','guard_gates','cycle as u32,keyed as u32,pages as u32','&original',
        'k::write(runtime.len()+256,|dst|k::web_mutation_guard_gates(runtime.as_bytes(),cycle,keyed as u8,pages,dst))',
        'let cycle=can_cycle_gates(plan) as u8;let pages=(!plan.resource_pages.is_empty()) as u8;'+('let original=runtime.clone();' if capture else ''))
    if not capture:
        src=edit(src,'guarded','    arithmetic(plan,root)')
        src=edit(src,'arithmetic','    mutation_walk(plan,root,0,0)')
        src=edit(src,'can_cycle_gates','    mutation_walk(plan,None,1,0)')
        src=edit(src,'unread_router','    mutation_walk(plan,None,2,router.0)')
        src+='\n'+Path('oracle/adapter/roots.rs').read_text()
    return src

def main(src):
    src=wrap(src,'route_turn','route_turn','visit as u32,local as u32,keyed as u32','&original',
        'k::write(runtime.len()+256,|dst|k::web_mutation_route_turn(runtime.as_bytes(),visit as u8,local as u8,keyed,dst))',
        'let keyed=crate::resource::sources::keyed(plan) as u8;'+('let original=runtime.clone();' if capture else ''))
    i=src.index('    let body = if plan.str(f.body)')
    j=src.index('\n}',i)
    if capture:
        src=src[:i]+'''    let result:Checked<String>=(||{'''+src[i:j]+'''})();
    let mut fields=vec![plan.str(f.method),plan.str(f.url)];
    fields.extend(params.iter().copied());
    observe("request",&[(!plan.str(f.body).is_empty()) as u32],&fields,&result);
    result'''+src[j:]
    else:
        src=src[:i]+'''    let mut names=String::new();
    let ends:Vec<u32>=params.iter().map(|p|{names.push_str(p);names.len().try_into().unwrap()}).collect();
    let longest=params.iter().map(|s|s.len()).max().unwrap_or(0).max(plan.str(f.url).len()).max(plan.str(f.method).len());
    let mut scratch=vec![0; (6*longest+2).min(u32::MAX as usize)];
    k::write(256+names.len()+ends.len()*64,|dst|k::web_mutation_request(plan.str(f.method).as_bytes(),
        plan.str(f.url).as_bytes(),names.as_bytes(),&ends,(!plan.str(f.body).is_empty()) as u8,&mut scratch,dst))'''+src[j:]
    if capture: return src+'\n'+Path('oracle/observe.rs').read_text()
    return script(src)

def prepare(work,reference,run):
    global capture
    capture=reference
    rust=Path(os.environ['RUST_TREE'])
    tree=work/'workspace'
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    web=tree/'web'
    build=(rust/'web/build.rs').read_text()
    lib=(rust/'web/src/lib.rs').read_text()
    if not capture:
        observed,n=re.subn(r'(?m)^(    let st = unsafe \{ laser_web_mutation_(\w+)\(.*)$',
            r'    if super::bypass("\2") { return Err(LaserError::ContractViolation); }\n\1\n    super::trace("\2");',(work/'webmutation.rs').read_text())
        assert n==len(Path('oracle/abi.txt').read_text().splitlines())
        bindings=work/'observed.rs'
        bindings.write_text(observed)
        os.environ['BINDINGS']=str(bindings)
        run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','mutation_bridge',
            '-L','native='+str(work),'-l','static=webmutation','oracle/adapter/bridge.rs','-o',work/'libmutation_bridge.rlib')
        lib+='\nextern crate mutation_bridge;\n'
        build=build.replace('fn main() {','''fn main() {
        println!("cargo:rustc-link-search={}",env!("TMPDIR"));
        println!("cargo:rerun-if-changed={}/libmutation_bridge.rlib",env!("TMPDIR"));''')
    # Use a distinct path so a cached stock build script cannot stand in
    # for the one that names the generated bridge. Restore it for capture.
    manifest=(rust/'web/Cargo.toml').read_text()
    script='mutation_link_'+hashlib.sha256(os.fsencode(work)).hexdigest()[:12]+'.rs'
    if not capture:
        manifest=manifest.replace('[package]',f'[package]\nbuild = "{script}"',1)
    (web/'Cargo.toml').write_text(manifest)
    (web/('build.rs' if capture else script)).write_text(build)
    (web/'src/lib.rs').write_text(lib)
    for file,patch in [('mutation',main),('mutation_gates',gates),('mutation_host',host)]:
        file='web/src/'+file+'.rs'
        result=patch((rust/file).read_text())
        if not capture: result+='\nuse crate::mutation_bridge as k;\n'
        if not capture and patch in (host,gates):
            view=Path('../shared/adapter/plan_view.rs').resolve()
            result+=f'\n#[path = "{view}"] mod mutation_view;\n'
        (tree/file).write_text(result)
    return tree

def script(src):
    src=src.replace('    let (mut reply_source, app_mutations) = host::mutation_sends(plan)?;',
        '''    let mutation_slots:Vec<_>=plan.mutations.iter().map(|m|k::WebMutationWrite{
        slot:m.slot.0,queued:(m.mode==exact_plan::MutationMode::Queue) as u8,
        follows:m.then.is_some() as u8}).collect();
    let (mut reply_source, app_mutations) = host::mutation_sends(plan,&mutation_slots)?;''')
    start=src.index('    let deferred_local =')
    end=src.index('    let mutation_slots:',start)
    src=src[:start]+'''    let deferred_local=census.split_regions && !cold && no_requests;
    let facts=[
        cold,!plan.fetches.is_empty(),!plan.resources.is_empty(),!plan.mutations.is_empty(),
        census.split_regions,crate::tx_opt::no_delivery_routed(plan,development,cold),
        crate::list_window::enabled(plan),!plan.timers.is_empty(),development,
        crate::window_mode::enabled(plan),plan.axes.len()==1,crate::projection::nodes::controlled(plan),
        plan.facts.local_style_turn(),crate::mode::retained(plan),crate::commands::enabled(plan),
        plan.router.is_some(),crate::routes::enabled(plan),plan.router.is_some_and(|router|unread_router(plan,router)),
        crate::commands::selected(plan).scheme,crate::commands::browser(plan),plan_hover,
        crate::routes::stateful(plan)||crate::resource::sources::platforms(plan)
    ].map(u8::from);
    let local=k::checked(k::web_mutation_local(&facts).unwrap())?==1;
    if census.split_regions && local {local_request_rows(plan)?;}
'''+src[end:]
    start=src.index('        if reached != slots(continuation)')
    end=src.index('    }\n    let emitted_start',start)
    src=src[:start]+"""        k::checked(k::web_mutation_layout(&reached,&slots(continuation)).unwrap())?;
"""+src[end:]
    start=src.index('    if visit {\n        plan.facts.visit_restored_slots')
    end=src.index('    if let Some(cold)',start)
    src=src[:start]+"""    let skip:Vec<u32>=excluded.iter().map(|i|(*i).try_into().unwrap()).collect();
    if visit {
        let mut restored=vec![0;reached.len()];
        let n=k::checked(k::web_mutation_restore(&reached,&skip,&mut restored).unwrap())?;
        restored.truncate(n);
        plan.facts.visit_restored_slots.replace(restored);
    }
"""+src[end:]
    src=src.replace('census.record(format!("slot {id}"), "script");',
        'census.record(k::write(15,|dst|k::web_mutation_label(*id,dst))?, "script");')
    start=src.index('        let declaration = format!("let s')
    end=src.index('    }\n    let initializers',start)
    src=src[:start]+Path("oracle/adapter/slots.rs").read_text()+src[end:]
    start=src.index('    let values = (0..reached.len())')
    end=src.index('    if crate::resource::sources::extended(plan)',start)
    src=src[:start]+"""    js.push_str(&k::write(64+reached.len()*16,|dst|k::web_mutation_slots(&reached,&mutation_slots,mutation_slots.len().try_into().unwrap(),dst))?);
"""+src[end:]
    start=src.index('        let template = host::request_template(')
    end=src.index('        let template = crate::admission::auth::reply_fields',start)
    src=src[:start]+"""        let template=k::write(16384,|dst|k::web_mutation_schedule(
            crate::resource::sources::read_only(plan) as u8,development as u8,routed as u8,
            crate::admission::auth::declared(plan) as u8,&mutation_slots,dst))?;
"""+src[end:]
    src=src.replace("        let template = crate::resource::request_mount(&template, plan)?;", """
        let resources:Vec<_>=plan.resources.iter().map(|r|{
            crate::resource::sources::platform(plan,r) as u8
            | ((crate::world::resource(plan,r) as u8)<<1)
            | ((crate::app_data::esm::resource(plan,r) as u8)<<2)
        }).collect();
        let template=k::write(template.len()+64,|dst|k::web_mutation_mount(template.as_bytes(),
            plan.mutations.len().try_into().unwrap(),&resources,dst))?;""")
    start=src.index('    let startup = routed')
    end=src.index('    page.startup_boundary',start)
    src=src[:start]+'''    let startup=k::web_mutation_startup(routed as u8,page.initial_read as u8,
        crate::resource::sources::platforms(plan) as u8,shell.nodes.len() as u32,
        shell.regions.len() as u32,shell.arms.len() as u32,
        shell.bindings.iter().filter(|b|!crate::projection::props::hatch(b)).count() as u32).unwrap();
'''+src[end:]
    start=src.index('    if plan.facts.tx_split {',src.index('    let head_length = head.len()'))
    end=src.index('    crate::admission::auth::runtime',start)
    src=src[:start]+Path('oracle/adapter/assemble.rs').read_text()+src[end:]
    start=src.index('        let targets = serde_json::json!([')
    end=src.index('        let css_names:',start)
    src=src[:start]+Path('oracle/adapter/tables.rs').read_text()+src[end:]
    start=src.index('        let css_names:')
    end=src.index('        js.push_str(if routed {',start)
    src=src[:start]+Path('oracle/adapter/schema.rs').read_text()+src[end:]
    src+='\n'+Path('oracle/adapter/census.rs').read_text()
    start=src.index('    let has_guards =')
    end=src.index('    let window_pins',start)
    src=src[:start]+"""    let runtime=k::write(runtime.len()+128,|dst|k::web_mutation_route_hooks(runtime.as_bytes(),
        routed as u8,(!plan.route_guards.is_empty()) as u8, plan.route_hold_slot().is_some() as u8,
        (!plan.route_splits.is_empty()) as u8,dst))?;
"""+src[end:]
    start=src.index('        runtime.replace(",capabilities=')
    end=src.index('    };',start)
    src=src[:start]+"""        k::write(runtime.len()+512,|dst|k::web_mutation_release(runtime.as_bytes(),dst))?
"""+src[end:]
    return src
