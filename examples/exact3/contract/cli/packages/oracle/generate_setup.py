"""Private oracle slices that receive completed file and source selections."""
from pathlib import Path
import shutil
def prepare(src,work,oracle):
    views=(src/'package_views.rs').read_text()
    deps=views[views.index('    let json: Value =',views.index('fn dependencies(')):views.index('\n}',views.index('fn dependencies('))]
    tag=views[views.index('        let json: Value =',views.index('fn standard_with(')):views.index('\n            .then(',views.index('fn standard_with('))]
    merge=views[views.index('            match out.get(&view.tag)'):views.index('\n        }\n    }\n    Ok(out)',views.index('            match out.get(&view.tag)'))]
    impl=(src/'declaration/implementation.rs').read_text()
    match=impl[impl.index('        let Some(subpath)'):impl.index('        let file = root.join(target)')]
    owner=impl[impl.index('        .map(|key| format!'):impl.index('\n}',impl.index('        .map(|key| format!'))]
    with (work/'generated_ref.rs').open('w') as f:
        f.write('''
fn dependencies(text:&str)->Vec<String>{'''+deps+'''
}
fn standard(text:&str,tag:&str)->bool{(|| -> Option<bool>{'''+tag+''' .then_some(true)
})().unwrap_or(false)}
struct Row{tag:String,package:String,displayed:bool}
struct DeclarationError{id:&'static str,message:String}
fn merged(tag:&str,old:Option<&str>,name:&str)->Result<&'static str,DeclarationError>{
    let mut out=std::collections::BTreeMap::new();
    if let Some(pkg)=old{out.insert(tag.to_owned(),Row{tag:tag.to_owned(),package:pkg.to_owned(),displayed:false});}
    let view=Row{tag:tag.to_owned(),package:name.to_owned(),displayed:true};
'''+merge+'''
    Ok(if out[tag].displayed{"insert"}else{"keep"})
}
pub(super) fn selected_owner(name:&str,key:Option<&str>)->Result<String,String>{key
'''+owner+'''
}
pub(super) fn candidate(key:&str,path:&str)->Result<Option<String>,String>{
    let exports=&json!({(key):path});
    for key in super::object(exports).keys(){
'''+match+'''
        let _=subpath;
        return Ok(Some(target.to_owned()));
    }
    Ok(None)
}
''')
    schema=(src/'declaration/schema.rs').read_text()
    expr=schema.split('module.request = ',1)[1].split(';',1)[0]
    with (work/'generated_ref.rs').open('a') as f:
        f.write('pub(super) fn request(slice:&str,digest:&str)->String{'+expr+'}\n')
    shutil.copyfile(src/'declaration/permissions.rs',work/'permissions_ref.rs')
    shutil.copyfile(src/'declaration/json.rs',work/'json.rs')
    for file in ['grammar.rs','faults.rs','typed_generate.rs','boundaries.rs','capture_generate.rs','generate.rs']:
        if oracle!=work: shutil.copyfile(oracle/file,work/file)
    shutil.copyfile(oracle/'adapter/types.rs',work/'generated_shapes.rs')
    shutil.copyfile(oracle/'adapter/trace.rs',work/'pkg_trace.rs')
    body=(work/'readers.rs').read_text().replace('mod shapes;','#[path="shapes.rs"] mod shape_cases;').replace('shapes::cases()', 'shape_cases::cases()')
    body=body.replace('fn main() {','fn original_main() {')
    body=body.replace("    pub fn shape_input", """
    pub fn ref_fields(m:&Map<String,Value>,s:Span)->Result<Vec<Field>,String>{fields(m,s)}
    pub fn ref_ty(t:&str,s:Span)->Result<TypeExpr,String>{type_expr(t,s)}
    pub fn ref_bare(t:&str)->(&str,bool){bare(t)}
    pub fn ref_names(e:&Value,i:&Value)->Vec<Value>{shape_names(e,i)}
    pub fn ref_bytes(t:&Value,i:&Value)->bool{carries_bytes(t,i,&mut Vec::new())}
    pub fn shape_input""")
    env=(work/'files_driver.rs').read_text()
    env=env[env.index('mod resolve {'):env.index('fn main()')].replace('mod resolve {','mod resolve {pub(crate) use super::views::export;')
    body=body.replace('mod resolve { pub(crate) use super::views::export; }',env)
    (work/'generate_main.rs').write_text(body+'''
extern crate self as cli_k;
mod pkg_trace;
#[path="abi/shapes.rs"] mod shapes;
#[path="abi/placed.rs"] mod placed_k;
#[path="abi/providers.rs"] mod provider_k;
#[path="abi/permissions.rs"] mod cycle_k;
#[path="abi/reader.rs"] mod reader_k;
#[path="abi/json_types.rs"] mod json_k;
#[path="abi/files.rs"] mod file_k;
#[path="json.rs"] mod json_reference;
#[path="permissions_ref.rs"] mod permission_reference;
mod typed_generate;
#[path="abi/typed.rs"] mod typed;
mod generated_shapes;
mod boundaries;
mod capture_generate;
mod generate;
fn main(){generate::run()}
''')
    args=(work/'readers.args').read_text().replace('readers.rs\n-o\nreaders\n','generate_main.rs\n-o\ngenerate\n')
    args+='--extern\n'+(work/'files.args').read_text().splitlines()[-1]+'\n'
    (work/'generate.args').write_text(args)

def measure(work):
    """Count actual calls in generated bindings only during the seeded workload."""
    import re
    main=(work/'generate_main.rs').read_text()
    keys=[]
    modules=re.findall(r'path="abi/(\w+)\.rs"',main)
    for module in modules:
        code=(work/f'abi/{module}.rs').read_text()
        def visit(m):
            name=m[1]
            if name in ('cli_package_query','cli_package_project'):
                ids=range(10) if name=='cli_package_query' else [0,1,4,5,7,8,9,10,11,12,13,14,15,16,17,18]
                arms=[]
                for op in ids:
                    arms.append(f'{op}=>{len(keys)}')
                    keys.append(f'{name}_{op}')
                index='match op {'+','.join(arms)+',_=>panic!("unmeasured operation")}'
            else:
                index=str(len(keys))
                keys.append(name)
            return m[0]+'\n    crate::calls::add('+index+');'
        code=re.sub(r'pub fn (cli_\w+)\([^{}]*?\{',visit,code)
        (work/f'stress_{module}.rs').write_text(code)
        main=main.replace('abi/'+module+'.rs','stress_'+module+'.rs')
    # A join can re-export public helpers. Aggregate identical names and
    # require the whole input-bearing API, including each opcode, to run.
    import json
    main=main.replace('fn main(){generate::run()}', '''
mod calls {
    use std::cell::RefCell;
    static NAMES:&[&str]=&'''+json.dumps(keys)+''';
    thread_local!{static COUNTS: RefCell<Vec<u64>>=RefCell::new(vec![0;NAMES.len()]);}
    pub fn add(key:usize){COUNTS.with_borrow_mut(|n|n[key]+=1);}
    pub fn reset(){COUNTS.with_borrow_mut(|n|n.fill(0));}
    pub fn report(){
        let mut totals=std::collections::BTreeMap::new();
        COUNTS.with_borrow(|counts|for (&name,&n) in NAMES.iter().zip(counts){
            *totals.entry(name).or_insert(0u64)+=n;
        });
        println!("{}",serde_json::to_string(&totals).unwrap());
    }
}
fn main(){
    generate::run();
    if std::env::args().nth(1).as_deref()!=Some("signature"){calls::report();}
}''')
    (work/'stress.rs').write_text(main.replace('mod generate;', '#[path="workload.rs"] mod generate;'))
    code=(work/'generate.rs').read_text().replace('let mut done = 0;', 'crate::calls::reset();let mut done = 0;')
    assert 'crate::calls::reset()' in code
    (work/'workload.rs').write_text(code)
    args=(work/'generate.args').read_text().replace('generate_main.rs\n','stress.rs\n')
    (work/'stress.args').write_text(args)
