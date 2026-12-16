from pathlib import Path

local=Path('themes/oracle')

def prepare(c,stock):
    if c.stage is c.report["rung2"]:
        import shared
        shared.verify()

def instrument(c,dst,example):
    for name in ('astryx','tailwind','shadcn'):
        path=dst/'import'/(name+'.rs')
        s=path.read_text()
        if name in ("shadcn","tailwind"): s+=sheet_scan(s,name=="tailwind");s+=context(s,name=="tailwind");s+=fate_helper(s,name=="tailwind")
        if name=='shadcn':
            s=shade_helpers(s);s+=typed(s)
            axes=s[s.index('    let axes = if themes.is_empty()'):s.index('    mapped += other_kinds(')]
            s+='pub(crate) fn packed_axis(themes:&[String])->Vec<(String,Vec<String>)>{\n'+axes+'axes\n}\n'
            literal=s[s.index("fn literal(value:"):s.index("/// The name a variable becomes:")]
            literal=literal.replace("fn literal(value: &str)", "pub(crate) fn literal_scan(value: &str, mut call: impl FnMut(&str)->Option<String>)")
            s+=literal.replace("super::colour_literal(", "call(")
            s+='\npub(crate) fn hsl(value:&str)->Option<String>{'+s[s.index('let v = value.split_whitespace()'):s.index('        super::colour_literal(&format!')]+'Some(format!("hsl({v})"))}\n'
            s=s.replace('fn segments(', 'pub(crate) fn segments(')
        else:
            s=s.replace('enum Kind {','pub(crate) enum Kind {').replace('fn kind(', 'pub(crate) fn kind(')
        if name=='astryx':
            s+=package(s)
            s=s.replace("mapped -= super::landing::settle(", "crate::samples::after(mapped,&tokens,&sources,&unmapped);mapped -= super::landing::settle(")
            s=s.replace("kinds::unfolded(tokens, &[], design, vocab);","kinds::unfolded(tokens, &[], design, vocab);crate::samples::reasons(&why);")
            s=s.replace("let why = kinds::unfolded(tokens,", "crate::samples::before(tokens,unmapped);let why = kinds::unfolded(tokens,")
        if name=='tailwind':
            s+=cascade(s);s+=written(s);s=s.replace("struct Other {","pub(crate) struct Other {")
            side=s[s.index("let side = if !rules.is_empty()"):s.index("let variant = ats.iter()")]
            s+='\npub(crate) fn probe_rules(selectors:&[String],has:bool)->Result<bool,String>{let rules=vec![0u8;has as usize];'+side+'side}\n'
            s+='\npub(crate) fn probe(selectors:&[String])->Result<bool,String>{let rules:[u8;0]=[];'+side+'side}\n'
        if name=='astryx':
            s+='\npub(crate) fn local_name(var:&str,prefix:&str)->String{\n'+s[s.index('let rest = var\n            .strip_prefix("--astryx-theme-")'):s.index('let report = |why:',s.index('for (var, value) in &local'))]+'name\n}\n'
        for fun in ("targets","looks_like_length","block_of","custom_variant","resets"):
            s=s.replace("fn "+fun+"(", "pub(crate) fn "+fun+"(")
        if name in ('astryx','shadcn'):
            s=s.replace('fn offers(', 'pub(crate) fn offers(')
            s=s.replace('    out.extend(named);','    drop(named);').replace('    out.extend(split);','    drop(split);')
        c.write(path,s)
    f=dst/'import/mod.rs'
    c.write(f,f.read_text().replace('mod kinds;','pub(crate) mod kinds;').replace('mod engine;','pub(crate) mod engine;').replace('mod landing;', 'pub(crate) mod landing;'))
    f=dst/'import/landing.rs'
    c.write(f,f.read_text().replace('pub(super) fn landing(', 'pub(crate) fn landing(').replace('pub(super) fn settle(', 'pub(crate) fn settle('))
    f=dst/'import/kinds.rs'
    c.write(f,f.read_text().replace('pub(super) fn vars_in(', 'pub(crate) fn vars_in(').replace('pub(super) const SIDED','pub(crate) const SIDED').replace('pub(super) fn bare(', 'pub(crate) fn bare('))
    c.write(dst/'twire.rs',packet())
    c.write(dst/'xwire.rs',Path('check/oracle/design.rs').read_text().replace("Tape(vec![0;48])","Tape(vec![0;96])")+Path('exchange/oracle/packet.rs').read_text())
    return example.replace("mod samples {","mod xwire;mod twire;mod samples {")

def packet():
    return Path("check/oracle/design.rs").read_text()+(local/"packet.rs").read_text()

def package(s):
    start=s[s.index('let refuse = |m: String|'):s.index('let mut unmapped = Vec::new();')]
    names=s[s.index('let mut names: Vec'):s.index('        let report = |why:')]
    local=s[s.index('    let local = doc'):s.index('        let rest = var\n            .strip_prefix("--astryx-theme-")')]
    return '''
pub(crate) fn package(json:&str,prefix:&str,out:&mut Vec<u8>)->Result<(),Vec<Diagnostic>>{
    out.extend(0u32.to_le_bytes());
'''+start+names+'''
        crate::samples::side_row(out,0,var,&shown,l.as_deref(),d.as_deref(),None,prefix);
    }
'''+local+'''
        let side=|m:&serde_json::Map<String,Value>|m.get(var).and_then(Value::as_str).map(str::to_string);
        let prev=match (side(light),side(dark)){
            (Some(l),Some(d)) if l!=d=>Some(format!("{l} | {d}")),
            (Some(v),_)|(_,Some(v))=>Some(v),_=>None,
        };
        crate::samples::side_row(out,1,var,&shown,value.as_str(),None,prev.as_deref(),prefix);
    }
    Ok(())
}
'''

def bypass(c,src,group):
    path=src/'import'
    lib=src/'lib.rs'
    c.write(lib,lib.read_text()+'\nmod twire;\n')
    c.write(src/'twire.rs',packet())
    a=group/'oracle/adapter'
    f=path/'mod.rs'
    c.write(f,f.read_text()+'\nmod theme_css;\n'+(a/'common.rs').read_text())
    c.write(path/'astryx.rs',(a/'astryx.rs').read_text())
    c.write(path/'theme_css.rs',(a/'css.rs').read_text())
    c.write(path/'shadcn.rs',(a/'shadcn.rs').read_text())
    c.write(path/'tailwind.rs',(a/'tailwind.rs').read_text())
    return ['import/astryx.rs','import/shadcn.rs','import/tailwind.rs']

def context(s,tail):
    label='let label = block.context.join(" ");'
    squash=s[s.index('let squash = |p: &str|'):s.index('    };',s.index('let squash = |p: &str|'))+6]
    args='pub(crate) fn context(block:&super::Block,custom_dark:Option<String>)->Vec<u8>{\n'+squash+'\n'+label+'''
    let mut b=vec![];
    let put=|b:&mut Vec<u8>,tag:u32|{b.extend(tag.to_le_bytes());b.extend((label.len() as u32).to_le_bytes());b.extend(label.as_bytes())};
'''
    if tail:
        code=s[s.index('let at_theme ='):s.index('            for (name, value) in block.decls')]
        why=s[s.index('let why = format!(\n                        "inside'):].split(';',1)[0]+';'
        code+='''
            if nested{put(&mut b,4);'''+why+'''b.extend(why.as_bytes());return b}
            put(&mut b,2);
            let mask=(options.contains(&"default") as u32)+2*(options.contains(&"inline") as u32);
            b.extend(mask.to_le_bytes());return b
        }
'''
        code+=s[s.index('let dark_media = |p: &str|'):s.index('let mut theme: Vec<Entry>')]
        code+=s[s.index('let rules: Vec'):s.index('let selectors = engine::nested')]
        code+=s[s.index('let variant = ats.iter()'):s.index('        for (name, value) in block.decls',s.index('let variant = ats.iter()'))]
        code+=s[s.index('if let (true, Some(def))'):s.index('                report(',s.index('if let (true, Some(def))'))]
        code+='put(&mut b,1);b.extend(why.as_bytes());return b}\nlet dark_media=variant||ats.iter().any(|p|dark_media(p));\n'
    else:
        code=s[s.index('if block.context.iter().any('):s.index('let rules: Vec')].replace('continue;','return 0u32.to_le_bytes().to_vec();')
        code+=s[s.index('let rules: Vec'):s.index(label)].replace('let selectors = engine::nested(&rules);','')
    return args+code.replace("first_theme.get_or_insert(seq);","")+'''
    if let Some(cond)=other{put(&mut b,1);b.extend(format!("inside `{cond}`, which no theme block is").as_bytes());return b}
    put(&mut b,3);b.extend((dark_media as u32).to_le_bytes());
    for rule in rules{let i=block.context.iter().position(|p|std::ptr::eq(p,rule)).unwrap();b.extend((i as u32).to_le_bytes())}
    b
}
'''

def shade_helpers(s):
    axis=s[s.index('let mut themes: Vec'):s.index('    let named = engine::name')]
    helpers='''
pub(crate) fn axis(decls:Vec<Decl>,design:&Design)->Result<Vec<String>,Vec<Diagnostic>>{
'''+axis+'''
    Ok(themes)
}
pub(crate) fn other(decls:&[Decl])->Vec<Option<&'static str>>{
    let kinds=Kinds::of(decls);
    decls.iter().map(|(_,var,value,_)|kinds.other_kind(var,value)).collect()
}
'''
    return s+helpers

def fate_helper(s,tail):
    report=s[s.index('let report = |unmapped:'):s.index('    };',s.index('let report = |unmapped:'))+6]
    start=s.index('    let mut mapped = 0;',s.index('engine::assemble('))
    stop=s.index('    let mut tokens = tokens;',start) if tail else s.index('    let axes = if themes.is_empty()',start)
    groups=s[s.index("    // Each colour's declarations mapped,"):s.index("    // What would not hold where it lands:")]
    return '''
pub(crate) fn fates(decls:Vec<Decl>,named:engine::Names,fates:Vec<Fate>)->(usize,Vec<(usize,&'static str)>,Vec<(String,Vec<Unmapped>)>,Vec<Unmapped>){
    let mut unmapped=vec![];
    let mut others:Vec<(usize,&'static str)>=vec![];
    let mut sources:Vec<(String,Vec<Unmapped>)>=vec![];
    let names=&named.names;
'''+report+'\n'+s[start:stop]+groups+'''
    (mapped,others,sources,unmapped)
}
'''

def typed(s):
    a=s.index("fn other_kinds(")
    b=s.index("\n}",a)+2
    t=s[a:b].replace("fn other_kinds(","pub(crate) fn exercise(named:&engine::Names,")
    t=t.replace("let mut made:",'''let mut rows=vec![];
    let mut picks=vec![];
    let mut made:''')
    t=t.replace("        if sided {",'''        crate::samples::picked(&mut picks,&mut rows,&all,kind,&values,sided,token_of);
        if sided {''')
    t=t.replace("    let radius = names",'''    let data=crate::samples::draft_rows(decls,named,themes,&picks,&rows,&tokens[start..],unmapped);
    let first=tokens.len();
    let radius = names''')
    t=t.replace("    let why = kinds::unfolded(tokens, axes, design, vocab);",'''    let accepted=rows.iter().enumerate().filter(|(_,r)|r.3.is_none()).map(|(i,_)|i).collect::<Vec<_>>();
    let vars=accepted.iter().map(|&i|decls[rows[i].0[0]].1.clone()).collect::<Vec<_>>();
    let extra=derived.iter().map(|(a,b,_)|(a.clone(),b.clone())).collect::<Vec<_>>();
    crate::samples::radius_rows(prefix,&tokens[..first],&vars,&extra,&tokens[first..]);
    let why = kinds::unfolded(tokens, axes, design, vocab);
    let review=crate::twire::review(data,tokens,start,&accepted,&extra,&why);
    let offset=unmapped.len();
    let before=tokens.clone();''')
    return '\n'+t.replace('    mapped\n}', '''    crate::samples::review_rows(&review,mapped,&before,tokens,sources,&unmapped[offset..]);
    mapped
}
''')

def cascade(s):
    report=s[s.index('let report = |unmapped:'):s.index('    };',s.index('let report = |unmapped:'))+6]
    slots=s[s.index('    let mut slots: Vec'):s.index('    for (k, why) in &gone')]
    plan=s[s.index('    let inline: HashSet'):s.index('    let (tokens, fates) = engine::assemble')]
    return '''
pub(crate) fn order(entries:&[crate::twire::Entry],first_theme:Option<usize>){
    let mut theme=vec![];let mut own=vec![];
    let mut unmapped=vec![];
    let prefix="a";
    for (seq,label,n,v,flags,_,_) in entries{
        let e=Entry{seq:*seq,block:label.clone(),name:n.clone(),value:v.clone(),
            dark:flags&4!=0,default:flags&1!=0,inline:flags&2!=0};
        if flags&8!=0{theme.push(e)}else{own.push(e)}
    }
'''+report+'\n'+slots+'''
    let index=|k:usize|theme[k].block.parse::<usize>().unwrap();
    let removed=gone.into_iter().map(|(k,v)|(index(k),v)).collect::<Vec<_>>();
    let kept=keys.iter().map(|(_,k)|index(*k)).collect::<Vec<_>>();
'''+plan+'''
    let typed=others.iter().map(|o|o.block.parse::<usize>().unwrap()).collect::<Vec<_>>();
    crate::samples::ordered(entries,first_theme.unwrap_or(0),&kept,&removed,&shadowed,&typed,&redefined,&unmapped,&decls,&keyset);
}
'''

def written(s):
    a=s.index("fn other_kinds(")
    t=s[a:s.index('\n}',a)+2]
    t=t.replace('fn other_kinds(','''pub(crate) fn exercise(data:Vec<u8>,items:&[crate::twire::Other],tests:&[String],''')
    t=t.replace("    let report = |",'''    let index=|o:&Other|others.iter().position(|x|std::ptr::eq(x,o)).unwrap();
    let actions=std::cell::RefCell::new(Vec::<crate::twire::Action>::new());
    let capture=std::cell::Cell::new(true);
    let report = |''')
    t=t.replace('        unmapped.push(Unmapped {','''        if capture.get(){actions.borrow_mut().push((vec![(index(o),0,Ok(String::new()))],Some(why.clone())))}
        unmapped.push(Unmapped {''')
    t=t.replace('    for (token, base) in owners {','''    crate::samples::substitute(&data,tests,token_of);
    for (token, base) in owners {''')
    t=t.replace('        if head.kind == "type" {','''        let mut request=vec![(index(head),if head.kind=="type"{2}else{1},value.clone())];
        if head.kind == "type" {''')
    old='                        carried.push(o);'
    for op,reply in [(4,'leading'),(3,'weight')]:
        t=t.replace(old,'''                        request.push((index(o),'''+str(op)+','+reply+'''.clone().unwrap()));
                        carried.push( o );''',1)
    t=t.replace("        match value {\n            Ok(value) => {",'''        actions.borrow_mut().push((request,None));
        capture.set(false);
        match value {
            Ok(value) => {''')
    t=t.replace('    }\n    let why = kinds::unfolded','''        capture.set(true);
    }
    capture.set(false);
    let actions=actions.take();
    let check=Memo::default();
    let mut expanded=vec![];
    for (keys,_) in &actions{
        for &(i,op,_) in keys{
            if op>=2{expanded.push(written_out(&others[i].value,&value_of,0,&check))}
        }
    }
    let (data,indices)=crate::samples::composed(data,items,&actions,&expanded,&tokens[start..],unmapped);
    let why = kinds::unfolded''')
    return '\n'+t.replace('    let mut mapped = 0;', '''    let review=crate::twire::review(data,tokens,start,&indices,&[],&why);
    let old=tokens.clone();
    let cut=unmapped.len();
    let mut mapped = 0;''').replace('    mapped\n}', '''    crate::samples::review_rows(&review,mapped,&old,tokens,sources,&unmapped[cut..]);
    mapped
}
''')+'''
pub(crate) fn test_other(name:&str,value:&str,token:&str,kind:&'static str)->Other{
    Other{name:name.into(),value:value.into(),token:token.into(),kind,block:"@theme".into()}
}
'''

def generated(c,stock,n):
    import shutil
    src=stock/'forma/src'
    target=c.work/'integrated'
    dst=target/'forma/examples/theme_inputs'
    if dst.exists():shutil.rmtree(dst)
    shutil.copytree(src,dst)
    c.write(dst/'main.rs',(src/'lib.rs').read_text()+'\n'+(local/'stress.rs').read_text())
    count=int(c.cargo(target,'run','-p','exact-forma','--example','theme_inputs','--',str(n),env={'FORMA_ABI':str(c.abi)}).strip())
    assert count==n
    c.stage['generated_themes']={'seed':7391,'cases':{k:count for k in ['astryx','shadcn','tailwind','tailwind_with']}}

def stress(c,stock):
    import runpy
    generated(c,stock,1_000_000)
    for test in ('cases','guards'):
        runpy.run_path(str(local/(test+'.py')))['compare'](c,stock)
    import handoff
    handoff.compare(c,stock)

def sheet_scan(s,tail):
    # Execute the unchanged Rust source loop to the first downstream
    # operation. Expose the state at that cut for the differential only.
    src=s[s.index("    let mut source = 0;"):]
    sig="pub(crate) fn sheet_scan(css:&str)->Result<"
    if tail:
        body=src[:src.index("    // The theme as Tailwind builds it:")]
        return sig+"""(usize,Option<usize>,Vec<Unmapped>,Vec<(String,String,u32)>),Vec<Diagnostic>>{
"""+body+"""
    let entries=theme.into_iter().map(|t|(t.name,t.block,8+(t.default as u32)+2*(t.inline as u32)))
        .chain(own.into_iter().map(|t|(t.name,t.block,4*t.dark as u32))).collect();
    Ok((source,first_theme,unmapped,entries))
}
"""
    body=src[:src.index("    // The themes the source names,")]
    return sig+"""(usize,Vec<Unmapped>,Vec<Decl>),Vec<Diagnostic>>{
"""+body+"""
    Ok((source,unmapped,decls))
}
"""
