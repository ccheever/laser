"""Stage an instrumented reference or a runtime adapter, never edit RUST_TREE."""
import os, shutil, re, subprocess
from pathlib import Path
from collections import Counter
from results import environment,runner,totals,clean
from live import instrument,observed,restore_bodies

def install(src, capture):
    path=src/'shapes.rs'
    s=path.read_text()
    at=s.index('    pub fn declare(')
    end=s.index('    pub fn declare_named(',at)
    body=s[at:end]
    signature=body[:body.index('{')+1]
    if capture:
        replacement=signature+'''
        let n=self.bodies.len() as u32;
        let name=self.stock_declare(params,body);
        crate::observe::record(1,&[n],&[params,body],&format!("{name}\\n{}",self.bodies.last().unwrap()));
        name
    }
'''+body.replace('fn declare(', 'fn stock_declare(')
    else:
        replacement=signature+'''
        let data=crate::shapes_bridge::emit(1,&[self.bodies.len() as u32],&[params,body]);
        let (name,decl)=data.split_once('\\n').unwrap();
        self.bodies.push(decl.into());
        name.into()
    }
'''
    path.write_text(s[:at]+replacement+s[end:])

def prepare(work, capture, run, generated=False):
    tree=work/("stock-tree" if capture else "workspace")
    rust=Path(os.environ['RUST_TREE'])
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    web=tree/'web'
    shutil.copytree(rust/'web/src',web/'src',dirs_exist_ok=True)
    lib=web/'src/lib.rs'
    if capture:
        shutil.copy('oracle/observe.rs',web/'src')
        lib.write_text(lib.read_text()+'\nmod observe;\n')
    else:
        plan=Path('../shared/adapter/plan_view.rs').resolve()
        lib.write_text(lib.read_text()+f'\n#[path="{plan}"] mod shape_plan;\n')
        joined=work/'together'
        # Bindings joins an older PlanBytes declaration. Compile the
        # plan crate's current shared records as a separate K module so
        # neither definition has to be patched or copied into the other.
        projection=work/'plan-projection'
        projection.mkdir(exist_ok=True)
        for name in ('records.lsrk','values.lsrk'):
            shutil.copy(Path('../../plan/shared')/name,projection)
        shutil.copy('row/project.lsrk',projection)
        run(os.environ['LASER'],'build',projection/'project.lsrk','--release','--lean',
            '--static-lib',projection/'libproject.a','--emit-abi',projection)
        calls=Path('row/call.rs').read_text().replace('pub fn project(', '#[track_caller]\npub fn project(')
        calls=calls.replace('return out;', 'super::completed(71); return out;')
        values='mod projection { mod k {include!(env!("PROJECT"));}\n'+calls+'}\npub use projection::project;\n'
        bridge=joined/'adapter.rs'
        bridge.write_text(instrument(Path('oracle/adapter/bridge.rs').read_text())+values+
                          Path('oracle/adapter/style.rs').read_text()+Path('oracle/adapter/url.rs').read_text())
        run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','shapes_bridge',
            '-L','native='+str(joined),'-l','static=together','-L','native='+str(projection),'-l','static=project',
            bridge,'-o',work/'libshapes_bridge.rlib',env=dict(os.environ,BINDINGS=str(joined/'webjoined.rs'),
                                                           PROJECT=str(projection/'project.rs')))
        from markdown import library
        library(work,run)
        lib.write_text(lib.read_text()+'\nextern crate shapes_bridge; extern crate shapes_markdown;\n')
    if generated:
        from combined import library_unit
        unit,_=library_unit(work,run)
        code=Path('oracle/adapter/bridge.rs').read_text()+Path('oracle/adapter/url.rs').read_text()+"""
pub fn validate_test(b:&[u8],out:&mut [u8])->i64{
    k::web_shapes_emit(1,&[0],&[0,0,b.len() as u32],b,out).unwrap()
}
"""
        (work/'probe.rs').write_text(code)
        run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','shapes_bridge',
            '-L','native='+str(unit),'-l','static=together',work/'probe.rs','-o',
            work/'libshapes_bridge.rlib',env=dict(os.environ,BINDINGS=str(unit/'webjoined.rs')))
        from markdown import library
        library(work,run)
        lib.write_text(lib.read_text()+'\n#[cfg(test)] extern crate shapes_bridge; #[cfg(test)] extern crate shapes_markdown;\n')
    # A stock control and the adapter can reuse one Cargo target. Give
    # their build scripts different paths so a cached stock script cannot
    # omit the adapter's link search path in another workspace.
    shutil.copyfile(rust/'web/build.rs',web/'build.rs')
    manifest=(rust/'web/Cargo.toml').read_text()
    assert manifest.count('[package]')==1
    (web/'Cargo.toml').write_text(manifest.replace('[package]','[package]\nbuild = "build-shapes.rs"',1))
    build=web/'build-shapes.rs'
    build.write_text((rust/'web/build.rs').read_text().replace('fn main() {','''fn main() {
    println!("cargo:rerun-if-env-changed=TMPDIR");
    let dir=std::env::var("TMPDIR").unwrap();
    println!("cargo:rustc-link-search={}",dir);
    println!("cargo:rerun-if-changed={}/libshapes_bridge.rlib",dir);
    println!("cargo:rerun-if-changed={}/libshapes_markdown.rlib",dir);'''))
    install(web/'src',capture)
    arms(web/"src",capture)
    from patch import factories,markup,rows,shapes,views,bindings
    factories(web/"src",capture)
    markup(web/"src",capture)
    rows(web/"src",capture)
    shapes(web/"src",capture)
    views(web/"src",capture)
    bindings(web/"src",capture)
    if not capture:
        from live import track_reads
        track_reads(web/'src')
    if generated:
        with (web/'src/markup.rs').open('a') as f:
            f.write('\n#[cfg(test)] mod generated { use super::record_region_link;\n')
            for name in ['adapter/pieces.rs','adapter/content.rs','plan-cases.rs','generated.rs']:
                f.write((Path('oracle')/name).read_text().replace('exact_markdown::','crate::shapes_markdown::')+'\n')
            shapes=(rust/'web/src/shapes.rs').read_text()
            h=shapes.index('fn hooks(')
            f.write(shapes[h:shapes.index('\n}',h)+2]+'\n'+stock_kept(shapes))
            raw=(rust/'web/src/markup-row.rs').read_text()
            path=raw[raw.index('fn path('):raw.index('// A forwarded list')]
            path=path.replace('plan: &Plan, code: Code','input: Vec<Instruction>').replace('ops(plan, code)','input.into_iter()')
            f.write(Path('oracle/generate-path.rs').read_text().replace('// PATH',path))
            f.write('}\n')
    if capture:
        with (web/'src/view-arms.rs').open('a') as f: f.write(Path('oracle/arm_cases.rs').read_text())
        with (web/"src/markup-row.rs").open("a") as f: f.write(Path("oracle/row_cases.rs").read_text())
    path=web/"src/shapes.rs"
    path.write_text(path.read_text().replace("    bodies: Vec<String>,","    pub(crate) bodies: Vec<String>,"))
    return tree

def suites(work, capture, run, full=False,generated=False, fault=False):
    tree=prepare(work,capture,run,generated)
    env=environment()
    name='stock' if capture else ('adapter' if full else 'focused')
    if fault:
        assert not (capture or full)
        name='bypass'
        restore_bodies(tree)
    if capture:
        trace=work/'trace.tsv'
        trace.write_text('')
        env['WEB_SHAPES_TRACE']=str(trace)
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','--manifest-path',str(tree/'Cargo.toml'),'-p','exact-static-web']
    jobs=[['--lib','--','shapes::tests::','component_factories::tests::'],['--test','root-markup','--test','row-markup']]
    if capture: jobs[0].append('shapes_extra_')
    if full: jobs=[[],['-p','exact-web-routes-check']]
    results={}
    for i,job in enumerate(jobs):
        args=runner()+(cmd[:-2] if full and i else cmd)+job
        log=work/f'{name}{i}.log'
        if not capture:
            calls=work/f'{name}{i}.calls'
            calls.write_bytes(b'')
            env['WEB_SHAPES_COMPLETED']=str(calls)
        print(' '.join(args),flush=True)
        with log.open('w') as f:
            rc=subprocess.run(args,env=env,stdout=f,stderr=subprocess.STDOUT).returncode
        data=log.read_text()
        counts=totals(data)
        results[str(i)]=dict(counts,exit=rc,cmd=clean(' '.join(args)))
        if not capture:
            results[str(i)]['runtime']=observed(calls)
        print(results[str(i)],flush=True)
        if rc or not counts.get('passed'):
            print(data[-2200:],flush=True)
    return results

def harvest(work):
    lines=(work/'trace.tsv').read_text().splitlines()
    keys=Counter()
    rows=set()
    for line in lines:
        case,vec=line.split('\t',1)
        keys[case]+=1
        rows.add(vec)
    print('observed',len(lines),'distinct',len(rows),flush=True)
    return ''.join(s+'\n' for s in sorted(rows)),keys
def arms(src,capture):
    path=src/'view-arms.rs'
    s=path.read_text()
    at=s.index('pub(super) fn emit(')
    sig=s[at:s.index(' {',at)+2]
    body=Path('oracle/adapter/arms.rs').read_text()
    if capture:
        prefix=s[:at]+s[at:].replace('fn emit(', 'fn stock_emit(',1)
        prefix=prefix.replace('fn stock_emit(', 'fn stock_emit(events:&std::cell::RefCell<String>,')
        for tag,expr in [('R','crate::regions::route_test(plan, id)'),('T','unused_tab(plan, scope, RegionsId(id as u32))'),('G','crate::regions::data_split::tab_panel_active_expr(')]:
            prefix=prefix.replace(expr,'{events.borrow_mut().push(\''+tag+'\'); '+expr+('' if tag=='G' else '}'))
        prefix=prefix.replace(') {\n                    format!("(({gate}',')} {\n                    format!("(({gate}')
        keycase="b'K'=>(),"
        call="""let requests=std::cell::RefCell::new(String::from("N"));
        let result=stock_emit(&requests,plan,census,scope,id,kind,subject,|s|{
          requests.borrow_mut().push('K');
          let v=key(s);
          failed=v.is_err();
          key_value=match &v {Ok(t)|Err(t)=>t.clone()};
          v
        },item,index,arms,lazy);
        let events=requests.into_inner();
        if !failed {crate::observe::record(11,&request,&[],&events);}"""
        end="""let answer=match &result {
          Err(reason)=>format!("E{reason}"),
          Ok(expr)=>{
            let tag=if code==3 && lazy.is_some(){'W'}
                else if code==1 && census.route_selectors.contains_key(&(subject.to_owned(),format!("j{start}"))){'S'}
                else{'N'};
            let defs=&census.view_functions.bodies[start..];
            let mut out=format!("{tag}{}",defs.len());
            if tag=='S'{out.push_str(&format!("j{start}\\n"));}
            for text in defs {out.push_str(&format!("{:010}{text}",text.len()));}
            out.push_str(expr);
            out
          }
        };
        crate::observe::record(10,&args,&fields,&answer);
        result"""
    else:
        prefix=s[:s.index('// A sibling push')]
        call="""let events=crate::shapes_bridge::emit(11,&request,&[]);
        let mut callback=Some(key);"""
        keycase="""b'K'=>match callback.take().unwrap()(&scope.with(Some(item.into()),index.map(str::to_owned),false).in_region(visit.0)){
            Ok(v)=>key_value=v,
            Err(reason)=>{failed=true; key_value=reason; break;}
        },"""
        end="""let data=crate::shapes_bridge::emit(10,&args,&fields);
        let mut rest=data.get(2..).unwrap_or_default();
        match data.as_bytes()[0] {
            b'E'=>return Err(data[1..].into()),
            b'S'=>{let (name,next)=rest.split_once('\\n').unwrap(); rest=next;
                census.route_selectors.insert((subject.to_owned(),name.to_owned()),route.unwrap().to_owned());},
            b'W'=>census.list_windows.include_lazy(lazy.unwrap()),
            b'N'=>(),
            _=>unreachable!()
        }
        for _ in 0..data.as_bytes()[1]-b'0' {
            let (body,next)=crate::shapes_bridge::frame(rest);
            census.view_functions.bodies.push(body.to_owned());
            rest=next;
        }
        Ok(rest.into())"""
    path.write_text(prefix+'\n'+sig+'\n'+body.replace('// OBSERVE',call).replace('// KEY',keycase).replace('// RESULT',end)+'}\n')

def edges(work,run):
    rust=Path(os.environ['RUST_TREE'])/'web/src'
    for file in ['edges.rs','observe.rs']:
        shutil.copy(Path('oracle')/file,work)
    shutil.copy(rust/'view-arms.rs',work)
    arms(work,True)
    # Simulate an existing declaration prefix without allocating four
    # billion strings. Rust still formats every declaration and selector.
    view=work/'view.rs'
    view.write_text(view.read_text().replace('    retained: bool,','    retained: bool, base: usize,')
                    .replace('self.bodies.len()', 'self.base+self.bodies.len()'))
    edge=work/'view-arms.rs'
    edge.write_text(edge.read_text().replace('let start=census.view_functions.bodies.len();',
        'let base=census.view_functions.base; let start=base+census.view_functions.bodies.len();')
        .replace('bodies[start..]', 'bodies[start-base..]'))
    code=(rust/'component_factories.rs').read_text()
    body=code[code.index('match printer {'):code.index(';\n    Ok(Some(expr))')]
    (work/'style.rs').write_text(body)
    i=code.index('if scope.component_def.is_none()')
    j=code.index('    let ops =',i)
    gate=code[i:j].replace('StyleId::from_bit(u32::from(b.id))','style').replace('crate::bindings::styles::numeric(b)','numeric')
    (work/'gate.rs').write_text('{'+gate+'Ok(Some(()))}')
    i=code.index('let reads_numeric_prop =')
    j=code.index('    let value = lower(',i)
    (work/'reads.rs').write_text('{'+code[i:j]+'Ok(Some(()))}')
    i=code.index('let has_props = def.props.len')
    j=code.index('    let carrier_region',i)
    k=code.index('def_scope.instances =')
    l=code.index(';',k)
    flags=code[i:j]+code[k:l].split(' = ',1)[1]
    (work/'flags.rs').write_text('{'+flags.replace('scope.instances ||','let instances=scope.instances ||')+';(has_props,has_actions,has_slot,instances)}')
    i=code.index('fn def_has_slot(')
    (work/'has.rs').write_text(code[i:code.index('\n}',i)+2])
    i=code.index('if has_props {',code.index('let mut call_args'))
    j=code.index('                if scope.flat {',i)
    schedule=code[i:j]
    from patch import section
    schedule=section(schedule,'let mut args =','for (i, arg_id)',lambda _:'')
    schedule=section(schedule,'let expr: Code','if has_actions {',lambda _:"log.push('P');}}\n")
    schedule=section(schedule,'let mut actions','if let Some(uf)',lambda _:'')
    schedule=section(schedule,'actions.push(','if has_slot {',lambda _:"log.push('A');}}}\n")
    schedule=section(schedule,'let slot_expr = match','Some(slot_arm)',lambda _:'match uf.and_then(|f|f.slot_arm) {')
    schedule=schedule[:schedule.index('let slot_body =')]+"log.push('S');if scope.flat{log.push('E');}},None=>()}}"
    (work/'schedule.rs').write_text('{'+schedule+'}')
    i=code.index('for (ci, arg_id)')
    curry=code[i:code.index('let expr: Code',i)]+"log.push('C');} "
    i=code.index('if let Some((_caller_def')
    curry+=code[i:code.index('let mut passed',i)].replace('plan.component_action_prop(ua.target)','forwarded')+"}else{log.push('T');}"
    (work/'ordered.rs').write_text('{'+curry+'}')
    shutil.copy('oracle/def-cases.rs',work)
    slot=code[code.index('if has_slot {\n        let slot_expr'):code.index('\n}',code.index('let slot_expr'))]
    (work/'slot.rs').write_text('{'+slot+'}')
    curry=code[code.index('let remaining ='):code.index('let mut curried_vals')]
    curry+=code[code.index('let mut inner ='):code.index('\n}',code.index('let mut inner ='))]
    (work/'curry.rs').write_text('{'+curry+'}')
    passed=code[code.index('let mut passed ='):code.index('        } else {',code.index('let mut passed ='))]
    (work/'forward.rs').write_text('{'+curry.replace('let mut inner = call_body;', 'let mut inner = {'+passed+'};')+'}')
    run('rustc','--edition=2021','-O',work/'edges.rs','-o',work/'edges')
    trace=work/'extra.tsv'
    trace.write_text('')
    run(work/'edges',env=dict(os.environ,WEB_SHAPES_TRACE=str(trace)))
    return ''.join(s+'\n' for s in sorted(set(line.split('\t',1)[1] for line in trace.read_text().splitlines())))

def stock_kept(s):
    kept=s[s.index('const KEPT:'):s.index('pub(crate) const SCOPE')]+s[s.index('const REGION:'):s.rindex('fn selected(')]
    kept=kept.replace('plan: &Plan','selected:bool, flat:bool').replace('selected(plan)','selected').replace('plan.facts.flat_view.get()','flat')
    return kept

def boundaries(work,run):
    rust=Path(os.environ['RUST_TREE'])/'web/src'
    def function(s,name):
        i=s.index('fn '+name+'(')
        return s[i:s.index('\n}',i)+2]+'\n'
    source=(rust/'markup.rs').read_text()
    (work/'picker.rs').write_text(function(source,'fixed_text')+function(source,'text_binding'))
    s=(rust/'shapes.rs').read_text()
    i=s.index('let params = (0..handler.args.len)')
    formatter=s.index('format!(\n',s.index('self.function(',i))
    (work/'action.rs').write_text('{'+s[i:s.index('self.function(',i)]+s[formatter:s.index(',\n        )',formatter)]+'}')
    (work/'env.rs').write_text(function(s,'environment')+function(s,'inputs'))
    i=s.index('let value = if site.stringify')
    (work/'site.rs').write_text('{'+s[i:s.index('let read =',i)]+'format!("{count}return {value}")}')
    kept=stock_kept(s)
    (work/'hooks.rs').write_text(function(s,'hooks')+kept+Path('oracle/keep-cases.rs').read_text())
    (work/'replace.rs').write_text('pub(crate) '+function((rust/'events.rs').read_text(),'replace_once'))
    i=s.index('for rows in siblings.values_mut()')
    (work/'runs.rs').write_text('{'+s[i:s.index('\n        out\n',i)]+'}')
    shutil.copy('oracle/boundaries.rs',work)
    run('rustc','--edition=2021','-O',work/'boundaries.rs','-o',work/'boundaries')
    trace=work/'boundary.tsv'
    trace.write_text('')
    run(work/'boundaries',env=dict(os.environ,WEB_SHAPES_TRACE=str(trace)))
    return ''.join(s+'\n' for s in sorted(set(line.split('\t',1)[1] for line in trace.read_text().splitlines())))
