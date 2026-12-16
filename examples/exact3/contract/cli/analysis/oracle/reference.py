"""Project the pinned Rust expressions into numeric, location and byte fixtures."""
from pathlib import Path
import json
import re
import shutil
from group_runner import work, oracle, rust, run, evidence


def sources():
    src=rust/'contract/cli/src'
    term=(src/'termination.rs').read_text()
    strings=re.findall(r'"([^"\n]*(?:Cannot place termination warnings|The mapped compile failed|the app changed while locating termination warnings)[^"\n]*)"',term)
    assert len(strings)==4
    base=re.search(r'let source = ("app.contract");',term)[1]
    text='''fn original_text(code: u32, kind: &str, name: &str) -> String {
    let source = '''+base+''';
    let error = name;
    match code {
        0 => source.into(),
''' + ''.join(f'        {i} => format!("{s}"),\n' for i,s in enumerate(strings,1))+'''
        _ => unreachable!(),
    }
}
'''
    lower=(src/'lowered.rs').read_text()
    loop=lower[lower.index('for (sp, info) in holes'):lower.index('                res\n',lower.index('for (sp, info) in holes'))]
    text+='''fn original_holes(holes: Vec<(Point, u32)>) -> std::collections::BTreeMap<(u32,u32,u32,u32),u32> {
    let mut out = std::collections::BTreeMap::new();
    '''+loop+'''
    out
}
'''
    retry=term[term.index('let termination = |warning:'):].split(';',1)[0]
    text+='fn original_id(warning: &CompileError) -> bool {\n'+retry+';\n termination(warning)\n}\n'
    lib=(src/'lib.rs').read_text()
    first=lib[lib.index("fn first(mut all:"):].split('\n}',1)[0]+'\n}'
    text+=first.replace("fn first(","fn original_first(").replace("CompileError","u32")
    (work/'original.rs').write_text(text)
    shutil.copyfile(oracle/'providers.rs',work/'providers.rs')


def vectors():
    sources()
    args=(work/'harvest.args').read_text().splitlines()[4:]
    run(2,'compile_providers',['rustc','--edition=2024','providers.rs',*args])
    rows=run(2,'providers',['./providers'])
    evidence['rungs']['2'][-1]['cases']=len(rows.splitlines())
    for module in ('holes','entries','ranking','reply'):
        data=''.join(line for line in rows.splitlines(True) if line.startswith(module+'\t'))
        assert data and data==(oracle/module/'fixtures.tsv').read_text(),module
        with (work/(module+'_test.lsrk')).open('a') as stream:
            for i,line in enumerate(data.splitlines()):
                values=json.loads(line.split('\t',1)[1])
                stream.write('\npub fn test_cli_'+module+'_rust_'+str(i)+'() -> bool:\n')
                stream.write(generate(module,values))


def literal(text):
    return 'b"'+''.join(r'\x%02x'%byte for byte in text)+'"'


def generate(module,v):
    lines=[]
    if module=='entries':
        code,kind,detail,expected=v
        lines=['var buffer: FixedArray[u8,256]=fixed_new()',
               f'let expected={literal(expected)}',
               f'if cli_entry_text(code: {code},kind: {literal(kind)},detail: {literal(detail)},edit dst: buffer.as_mut_slice().take_mut(expected.len))!=as_i64(expected.len): return false',
               'return buffer.as_slice().eq_at(0,expected)']
    elif module=='ranking':
        id,msg,r=v
        lines=['var ends: FixedArray[u32,2]=fixed_new()','var buffer: FixedArray[u8,1]=fixed_new()',
               f'ends[0]={len(id)}',f'ends[1]={len(id)+len(msg)}',
               f'return cli_advice_ranks(data: {literal(id+msg)},ends: ends.as_slice(),edit ranks: buffer.as_mut_slice())==1 and buffer[0]=={r}']
    elif module=='reply':
        count,first,n=v
        lines=['var buffer: FixedArray[u32,4]=fixed_new()',
               f'return cli_collection_reply(first: {first},required: 0,tag: 2,errors: {count},mapped: false,directory: false,edit result: buffer.as_mut_slice())==1 and buffer[1]=={n}']
    else:
        keys,expected=v
        for j,name in enumerate('slce'):
            lines.append(f'var {name}: FixedArray[u32,{len(keys)}]=fixed_new()')
            for i,row in enumerate(keys):
                lines.append(f'{name}[{i}]={row[j]}')
        lines.append(f'var ids: FixedArray[u32,{len(keys)}]=fixed_new()')
        lines.append(f'if cli_hole_index(sources: s.as_slice(),lines: l.as_slice(),columns: c.as_slice(),ends: e.as_slice(),edit order: ids.as_mut_slice())!={len(expected)}: return false')
        lines.append('return '+' and '.join(f'ids[{j}]=={value}' for j,value in enumerate(expected)))
    return ''.join('\t'+line+'\n' for line in lines)


def generate_native(count=1000000):
    sources()
    args=(work/'harvest.args').read_text().splitlines()[4:]
    run(2,'compile_generated',['rustc','--edition=2024','-O','--cfg','generated','providers.rs',
        '--extern','cli_k=libcli_k.rlib','-Lnative=.',*args,'-o','varied'])
    output=run(2,'varied',['./varied',str(count)])
    counts=json.loads(output.strip())
    assert all(n==count for n in counts.values()) and len(counts)==8
    evidence['rungs']['2'][-1].update(counts=counts,seed=153)
