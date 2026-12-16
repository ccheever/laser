from pathlib import Path
import os,shutil
work=Path(os.environ['TMPDIR'])
rust=Path(os.environ.get('RUST_TREE','.'))
tree=work/'reference'
def version_reference():
    body=(rust/'web/src/bindings.rs').read_text()
    tail=body.index('    let mut values: Vec<_> = values.into_iter().collect();',body.index('fn version_inputs('))
    return 'fn version_reference(values: BTreeSet<String>, router: bool) -> Result<VersionInputs, String> {\n'+body[tail:body.index('\n}',tail)+2]
def exclusion_reference():
    body=(rust/'web/src/bindings.rs').read_text()
    a=body.index('    let mut excluded = BTreeMap')
    b=body.index('    for (name, codes)',a)
    c=body.index('        for input in &resources',b)
    d=body.index('    Ok(deps)',c)
    return '''fn exclusion_reference(item:&str, resources:Vec<String>, mut deps:VersionInputs, visits:Vec<(&str,Vec<String>)>)->(VersionInputs,bool){
    let changed=std::cell::Cell::new(false);
'''+body[a:b]+'    for (name,active) in visits {\n'+body[c:d].replace('plan.facts.visit_resource_inputs','changed')+'    (deps,changed.get())\n}\n'
def writer_reference():
    body=(rust/'web/src/binding-stops.rs').read_text()
    a=body.index('        let delivered:')
    b=body.index('        let mut sources =',a)
    return '''#[cfg(test)]
fn writer_reference(plan:&Plan)->Vec<u64> {
'''+body[a:b].replace('return Self::default();','return Vec::new();')+'''
    let mut out=Vec::new();
    for (id,writers) in stores {
        out.extend([id.0 as u64,delivered.contains(&id) as u64,writers.len() as u64]);
        out.extend(writers);
    }
    out
}
'''+Path('oracle/adapter/writers.rs').read_text()+Path('oracle/writers.rs').read_text()
def member_reference():
    source=(rust/'web/src/binding-members.rs').read_text()
    a=source.index('    let frame = |body:')
    b=source.index('    for (id, region)',a)
    c=source.index('        let fallback =',b)
    d=source.index('                let key = crate::resource::key_expr(',c)
    e=source.index('                let body = a.map_or_else',d)
    f=source.index('        rows.push(format!("...{value}"));',e)
    return '''fn member_reference(kind:exact_plan::RegionKind,id:u32,joined:bool,indexed:bool,omit:bool,
        subject:String,v:String,x:Option<String>,key:String,arms:&[Option<String>])->String{
    use exact_plan::RegionKind;
'''+source[a:b]+source[c:d].replace('membership.omit_empty','omit').replace('region.kind','kind')+source[e:f]+'''    format!("...{value}")
}
'''+Path('oracle/membership.rs').read_text()
def style_reference():
    body=(rust/'web/src/binding-styles.rs').read_text()
    a=body.index('            let ink = format!(')
    b=body.index('            *link_ink',a)
    attr=body.split('attrs.push(')[1].split(');')[0]
    mismatch=body.split('return Err(format!("SVG pattern ')[1].split('"));')[0]
    literal=body.split('        let literal = ')[1].split(';')[0]
    tail=body[body.index('        if declares_defaults {'):]
    paint=tail.split('            if census.paint.is_some() && ')[1].split(' {')[0]
    return '''fn style_reference(op:u32,value:&str,name:&str,color:&str)->String {
    use crate::resource::quote;
    let length=value;
    let inherit=name;
    match op {
        0=>quote(value),
        1=>{
'''+body[a:b]+'''            ink
        },
        2=>'''+attr+''',
        _=>if color==value { String::new() }else{format!("SVG pattern '''+mismatch+'''")},
    }
}
// Observe the deltas using the pinned string and paint predicates.
fn parts_reference(flags:u32,css:&str)->u32{
    let literal='''+literal+''';
    let omitted_color=flags&16!=0;
    let eligible=flags&32!=0;
    let mut writes=if literal{1}else{2};
    if flags&1!=0 {writes|=4;}
    if flags&2!=0 && flags&4!=0 {writes|=8;if !literal{writes|=16;}}
    if literal && flags&8!=0 && '''+paint.replace('crate::paint_edit::eligible(b)','eligible')+''' {writes|=32;}
    writes
}
'''+Path('oracle/parts.rs').read_text()
def prepare():
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    src='web/src/bindings.rs'
    update(tree/src,(rust/src).read_text()+'\n#[cfg(test)]\n#[path="bindings_probe.rs"]\nmod bindings_probe;\n')
    update(tree/'web/src/bindings_probe.rs',Path('oracle/harvest.rs').read_text())
    src=tree/'web/src'
    adapter=Path('oracle/adapter/constants.rs').read_text()+'\n'+Path('oracle/adapter/plan.rs').read_text()
    oracle=version_reference()+"\n"+member_reference()+style_reference()
    oracle+='\n'+exclusion_reference()+Path('oracle/adapter/exclusions.rs').read_text()+Path('oracle/exclusions.rs').read_text()
    update(src/'bindings_versions.rs',oracle+'\n'+Path('oracle/versions.rs').read_text())
    update(src/'bindings_queries.rs','include!("bindings_versions.rs");\n'+'mod adapter_constants {\n'+adapter+'\n}\n'+Path('oracle/queries.rs').read_text()+'\n'+Path('oracle/adapter/plan.rs').read_text()+'\n'+Path('oracle/constants.rs').read_text()+'\n'+Path('oracle/stack.rs').read_text()+'\n'+Path('oracle/generated.rs').read_text()+'\n'+Path('oracle/adapter/rows.rs').read_text()+'\n'+Path('oracle/rows.rs').read_text()+'\n'+Path('oracle/style.rs').read_text()+'\n'+Path('oracle/adapter/selection.rs').read_text()+'\n'+Path('oracle/selection.rs').read_text())
    update(src/'bindings_window.txt',(rust/'web/src/binding_length_tests.rs').read_text().split('r#"')[1].split('"#')[0])
    update(src/'binding-stops.rs',(rust/'web/src/binding-stops.rs').read_text()+'\n'+Path('oracle/proof.rs').read_text()+Path('oracle/symbols.rs').read_text()+writer_reference())
    for file,extra in [('binding-constants.rs','pub(super) fn probe_pure(f: Stdlib)->bool { pure(f) }'),('binding-members.rs','pub(super) fn probe_guard(p: &Plan,c: Code)->bool { simple_guard(p,c) }')]:
        if file=="binding-members.rs": extra+="\n"+Path("oracle/visits.rs").read_text()+Path("oracle/adapter/observe.rs").read_text()+Path("oracle/observe.rs").read_text()
        update(src/file,(rust/'web/src'/file).read_text()+'\n'+extra+'\n')
def update(path,text):
    if not path.exists() or path.read_text()!=text: path.write_text(text)
if __name__=='__main__':
    prepare()
