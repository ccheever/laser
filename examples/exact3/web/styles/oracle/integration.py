"""Install forwarding functions in a disposable copy. Test sources stay untouched."""
from pathlib import Path as P
import shutil, os, re, subprocess, sys, json, hashlib
from collections import Counter

def replace(s, name, replacement=''):
    m=re.search(r'(?m)^(?:pub(?:\(crate\))? )?(?:const )?fn '+name+r'\b',s)
    assert m, name
    return s[:m.start()]+replacement+s[s.index('\n}',m.end())+2:]

def prepare(work,run):
    root=P(os.environ['RUST_TREE'])
    tree=work/'reference'
    web=tree/'web'
    if not tree.exists():
        shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    for name in ['lib.rs','styles.rs','option_color.rs','keyframes.rs']:
        shutil.copy2(root/'web/src'/name,web/'src'/name)
    (tree/'target').mkdir(exist_ok=True)
    ffi=work/'libwebstyles_k.rlib'
    run('rustc','--edition=2021','-O','--crate-name','webstyles_k','--crate-type=rlib',
        work/'webstyles.rs','-L',work,'-lstatic=webstyles','-o',ffi)
    original=(root/'web/build.rs').read_text()
    (web/'build.rs').write_text(original.replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}", env!("STYLE_LIB"));
    println!("cargo:rerun-if-changed={}/libwebstyles_k.rlib", env!("STYLE_LIB"));'''))
    with (web/'src/lib.rs').open('a') as f:
        f.write('\nextern crate webstyles_k;\n')
    shutil.copyfile('oracle/adapter/option_color.rs',web/'src/option_color.rs')
    shutil.copyfile('oracle/adapter/keyframes.rs',web/'src/keyframes.rs')
    path=web/'src/styles.rs'
    s=path.read_text()
    for name in ['html_css','quoted_css']:
        s=replace(s,name)
    s+='\n'+P('oracle/adapter/escape.rs').read_text()
    path.write_text(install_styles(s))
    return tree

def install_styles(s):
    s=re.sub(r'(?m)^use (cssparser|exact_kernel_style::style::env)::.*\n','',s)
    def cut(s,a,b):
        i=s.index(a)
        return s[:i]+s[s.index(b,i):]
    for name in ['pattern_length','part','local_insets','unsupported','motion_style_declaration','declaration','bits_text']:
        s=replace(s,name)
    s=cut(s,'/// Collected from cold','/// Root percentages')
    s=cut(s,'const UNUSED:', '/// The CSS name')
    s=cut(s,'/// Every printed row with its CSS property','pub(crate) fn value(')
    s=s.replace('pub(crate) fn value(', 'fn dependency_css(')
    s=cut(s,'    if !style.mask.has(id)','    if let Some((relative, value))')
    for start,end in [('(Printer::Keyword,','(Printer::Color, RowValue::ColorValue'),('(Printer::Number,','(Printer::Length,'),('(Printer::Bits,','(Printer::Text, RowValue::BackdropFilter'),('(Printer::Text, RowValue::CornerShape','(Printer::FontStack,')]:
        s=cut(s,start,end)
    s=cut(s,'/// Keyword bits as the row', 'pub(crate) fn font_faces')
    s=cut(s,'#[derive(Default)]\nstruct LengthReads','pub(crate) fn control_paint')
    for name in ['font_faces','stack','paired_value','root_value']:
        s=replace(s,name)
    def splice(a,b,new):
        nonlocal s
        i=s.index(a)
        s=s[:i]+new+s[s.index(b,i):]
    splice('            if clip.url().is_some()', '            clip.css()', '''            let why=web_string(64, |dst| k::web_styles_clip(clip.url().is_some(),dst).unwrap());
            if !why.is_empty() {return Err(why)}
''')
    splice('            for shadow in v.shadows()', '            v.css()', '''            let mut tags=Vec::new();
            let mut coords=Vec::new();
            for shadow in v.shadows() {
                coords.extend([shadow.offset.x,shadow.offset.y,shadow.blur,shadow.spread].map(f32::to_bits));
                tags.push(color_tag(shadow.color))
            }
            let why=web_string(64, |dst| k::web_styles_shadows(&tags,&coords,dst).unwrap());
            if !why.is_empty() {return Err(why)}
''')
    s=s.replace('format!("style {} value projection", id.name())','style_error(id,0,"")')
    s=s.replace('format!("relative style {} projection", id.name())','style_error(id,1,"")')
    s=s.replace('format!("style {} stack {handle} projection", id.name())','style_error(id,3,&handle.to_string())')
    splice('        let target = format!','        Ok(())','''        let state = match selector { ":hover"=>1,":focus-visible"=>2,":active"=>3,"::placeholder"=>4,_=>unreachable!() };
        let world = plan.facts.worlds.admits(plan, &plan.node(exact_plan::NodesId(site as u32)));
        rule.push_str(&web_string(256, |dst| k::web_styles_control(site as u32,state,b.id.into(),world,value.as_str().unwrap_or("").as_bytes(),css.text.as_bytes(),dst).unwrap()));
''')
    splice('                if b.id == StyleId::Appearance','                if let Some((selector, property))','''                if b.id == StyleId::Appearance as u16 {
                    let ty = super::props::literal(plan,site,exact_kernel_style::PropId::Type);
                    let value = crate::expr::constant(plan,b.expr,&Default::default());
                    let rule = web_string(256, |dst| k::web_styles_control(site as u32,5,b.id.into(),false,value.as_ref().and_then(|v| v.as_str()).unwrap_or("").as_bytes(),ty.as_deref().unwrap_or("").as_bytes(),dst).unwrap());
                    if !rule.is_empty() { census.control_paint.entry(site).or_default().push_str(&rule); }
                }
''')
    splice('        if id == StyleId::Mode','super::nodes::keep_style','        let keep = ')
    splice('        ) {\n            continue;\n        }\n        let key = format!("style','        let key = format!("style','''        );
        let dest = k::web_styles_node(id as u32,keep,census.pointer.style(site,id),
            node.node_type==exact_kernel_style::NodeType::SvgPattern,
            split_dyn.is_some_and(|s| s.contains(&id)),census.literal_window.is_some()).unwrap();
        if dest == 0 { continue; }
''')
    splice('        if part(id).is_some()', '            census.record(key, "markup");','        if dest==1 {\n')
    splice('        if split_dyn.is_some_and','        census.record(key, "markup");','''        match dest {
            2 => css.push_str(&declaration),
            3 => dyn_css.push_str(&declaration),
            4|5 => gaps[dest as usize-4] = declaration,
            _ => unreachable!(),
        }
''')
    splice('    match (\n        row.strip_prefix','    (css, dyn_css)','''    css.push_str(&web_string(128, |dst| k::web_styles_gaps(row.as_bytes(),column.as_bytes(),dst).unwrap()));
''')
    return s+'\n'+P('oracle/adapter/styles.rs').read_text()

def suite(work,stage,tree,label,package,args):
    env=dict(os.environ,STYLE_LIB=str(work),EXACT_STYLES_CASES=str(work/'cases.json'),
             NODE_OPTIONS='--require="'+str(P('../oracle/tempdir.cjs').resolve())+'"',
             CARGO_NET_OFFLINE='true')
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',package,*args]
    if sys.platform.startswith('linux'):
        cmd=[sys.executable,'-B',str(P('../oracle/offline.py').resolve()),*cmd]
    stage['commands'].append(' '.join(cmd).replace(str(P('..').resolve()),'$WEB').replace(sys.executable,'python3'))
    log=work/(label+'.log')
    with log.open('w') as stream:
        r=subprocess.run(cmd,cwd=tree,env=env,stdout=stream,stderr=subprocess.STDOUT)
    output=log.read_text()
    totals=Counter()
    for part in re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',output)[1:]:
        found=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',part)
        if found:
            totals.update(dict(zip(('passed','failed','ignored'),map(int,found[-1]))))
    stage[label]=dict(totals,exit=r.returncode)
    if r.returncode:
        dest=P('oracle/failures')/(label+'.txt')
        output=re.sub(r'(?m)^test [^\n]+ \.\.\. (?:ok|ignored[^\n]*)\n','',output)
        for directory,key in [(str(work),'$WORK'),(env['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR'),(env['LANE_ROOT'] if 'LANE_ROOT' in env else env['HOME'],'$LANE'),(env['HOME'],'$HOME')]:
            output=output.replace(directory,key).replace(str(P(directory).resolve()),key)
        dest.write_text('\n'.join(line.rstrip() for line in output.splitlines())+'\n')
        stage[label]['log']=str(dest)
    print(label,stage[label],flush=True)
    return r.returncode==0 and totals['passed']>0

def integrate(work,stage,run,scope=False):
    tree=prepare(work,run)
    return exercise(work,stage,tree,scope)

def exercise(work,stage,tree,scope):
    ok=suite(work,stage,tree,'styles-tests','exact-static-web',['--lib','styles_tests::','--','--include-ignored'])
    if ok:
        data=(work/'cases.json').read_bytes()
        rows=json.loads(data)
        digest=hashlib.sha256(data).hexdigest()
        match=digest==P('oracle/stock-cases.sha256').read_text().strip()
        stage['browser_fixture']=dict(sha256=digest,stock_match=match,
            cases=len(rows['cases']),seeds=len(rows['seeds']),unprinted=len(rows['unprinted']))
        ok=ok and match
    ok=suite(work,stage,tree,'scoped','exact-static-web',['--test','dimensions','--test','inherited_dials','--test','value_projections']) and ok
    def hashes(path):
        return sorted(re.findall(r'(?m)^  left: (\{.*\})$',path.read_text()))
    observed=hashes(work/'scoped.log')
    stage['stock_dimension_maps_equal']=len(observed)==2 and observed==hashes(P('oracle/failures/stock.txt'))
    if not scope:
        for package in ['exact-web-routes-check','exact-static-web']:
            ok=suite(work,stage,tree,package,package,[]) and ok
    return ok
