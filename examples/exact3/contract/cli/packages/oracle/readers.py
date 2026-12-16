"""Private reference functions and observations at the schema/module boundary."""
import json,re,shutil
from group_runner import run, work, rust, oracle, evidence

def answers(files,mode):
    src=rust/'contract/cli/src'
    (work/'declaration').mkdir(exist_ok=True)
    shutil.copyfile(src/'declaration/json.rs',work/'declaration/json.rs')
    shutil.copyfile(oracle/'placed.rs',work/'placed.rs')
    dec=(src/'declaration.rs').read_text()
    (work/"object_ref.rs").write_text(dec[dec.index("fn object("):])
    head=dec[dec.index('use contract_syntax'):dec.index('mod files;')]
    (work/'declaration_ref.rs').write_text(head+'#[path="json.rs"] mod json;\nuse self::json::{is_json,json_holds};\n'+dec[dec.index('fn shapes('):])
    groups=(src/'declaration/implementation.rs').read_text()
    (work/'groups_ref.rs').write_text(groups[groups.index('pub(crate) fn group_members('):]+'\n'+dec[dec.index('fn object('):])
    (work/'providers_ref.rs').write_text(groups[groups.index('fn package_manifest('):groups.index('/// The declared names')])
    shutil.copyfile(oracle/'shapes.rs',work/'shapes.rs')
    shutil.copyfile(oracle/'providers.rs',work/'providers.rs')
    views=(src/'package_views.rs').read_text()
    resolve=(src/'resolve.rs').read_text()
    export=resolve[resolve.index('pub(crate) fn export<'):resolve.index('#[cfg(test)]',resolve.index('pub(crate) fn export<'))]
    selection=dec[dec.index('    let declared = json["name"]'):dec.index('    let shapes = shapes(')]
    (work/'identity.rs').write_text('''fn identity(json:&Value,selected:Option<&str>,origin:Origin)->Result<String,String>{
        let kind=json["kind"].as_str().unwrap_or_default();
        let refuse=|s:String|s;
    '''+selection+'Ok(String::new())}')

    (work/'views_ref.rs').write_text(export+views[views.index('use contract_syntax'):views.index('/// Local views')]+'''pub fn extension(s:&str)->String{extension_of(s)}''')
    shutil.copyfile(src/'declaration/schema.rs',work/'schema_ref.rs')
    shutil.copyfile(oracle/'readers.rs',work/'readers.rs')
    args=(work/'args').read_text().replace('answers.rs\n-o\nanswers\n','readers.rs\n-o\nreaders\n')
    messages=[json.loads(line) for line in (work/'cargo.log').read_text().rstrip('\n').split('\n') if line.startswith('{')]
    serde=next(p for m in messages if m.get('target',{}).get('name')=='serde_json' and 'raw_value' in m['features']
               for p in m['filenames'] if p.endswith('.rlib'))
    args=re.sub(r'(?m)^serde_json=.*','serde_json='+serde,args)
    for dep in ['serde','contract_syntax','exact_module_schema','exact_plan','exact_kernel_style','contract_lower']:
        path=next(p for p in files if re.fullmatch('lib'+dep+r'(-[a-f0-9]+)?\.rlib',p.name))
        args+='--extern\n'+dep+'='+str(path)+'\n'
    (work/'readers.args').write_text(args)
    run(2,'compile_readers',['rustc','@readers.args'])
    log=run(2,'readers',['./readers'])
    if mode!='harvest': assert log==(oracle/'readers.tsv').read_text()
    evidence['rungs']['2'][-1]['vectors']=len(log.rstrip('\n').split('\n'))

    log=run(2,'placed',['./readers','placed'])
    if mode!='harvest': assert log==(oracle/'placed.tsv').read_text()
    evidence['rungs']['2'][-1]['vectors']=len(log.rstrip('\n').split('\n'))

    log=run(2,'providers',['./readers','providers'])
    if mode!='harvest': assert log==(oracle/'providers.tsv').read_text()
    evidence['rungs']['2'][-1]['vectors']=len(log.rstrip('\n').split('\n'))

    log=run(2,'shapes',['./readers','shapes'])
    if mode!='harvest': assert log==(oracle/'shapes.tsv').read_text()
    evidence['rungs']['2'][-1]['vectors']=len(log.rstrip('\n').split('\n'))

def replay(literal):
    from shapes import shape_tests
    shape_tests(literal)
    code=(oracle/'providers_test.in').read_text()
    for i,case in enumerate((oracle/'providers.tsv').read_text().rstrip('\n').split('\n')):
        op,a,b,status,value=json.loads(case)
        payload=(bytes([status]) if op!=2 else b'')+value.encode()
        code+=f'\npub fn test_cli_provider_{op}_{i}() -> bool:\n\tfacets fuel\n'
        code+=f'\treturn cli_provider_matches(op: {op}, a: {literal(a)}, b: {literal(b)}, expected: {literal(payload)})\n'
    (work/'providers_test.lsrk').write_text(code)

    code='from "placed.lsrk" import cli_placed\n'
    for i,case in enumerate((oracle/'placed.tsv').read_text().rstrip('\n').split('\n')):
        kind,prop,body,result=json.loads(case)
        code+=f'\npub fn test_cli_placed_{i}() -> bool:\n\treturn cli_placed(kind: {kind}, property: {prop}, body: {literal(bytes(body))})== {result}\n'
    (work/'placed_test.lsrk').write_text(code)
    code=(oracle/'reader_test.in').read_text()
    for i,case in enumerate((oracle/'readers.tsv').read_text().rstrip('\n').split('\n')):
        op,src,arg,status,value=json.loads(case)
        payload=bytes([status])+value.encode()
        if op in (2,4):
            payload=bytes([status])+b''.join(len(s.encode()).to_bytes(4,'little')+s.encode() for s in json.loads(value))
        code+=f'\npub fn test_cli_reader_{op}_{i}() -> bool:\n\tfacets fuel\n'
        code+=f'\treturn cli_reader_matches(op: {op}, src: {literal(src)}, arg: {literal(arg)}, expected: {literal(payload)})\n'
    (work/'reader_test.lsrk').write_text(code)
