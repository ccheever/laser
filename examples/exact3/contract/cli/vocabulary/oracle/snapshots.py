"""Rebuild immutable K tables offline for comparison or a deliberate pin update."""
import ast,hashlib,json,re,struct

grammar=r'''
pub fn roster() -> serde_json::Value {
    let standard=Stdlib::ALL.iter().map(|f| (f.name(),f.params().join("\t"),
        f.returns(),f.defaults().len().to_string())).collect::<Vec<_>>();
    let intrinsic=functions().into_iter().filter(|f|f.signature.is_none()).map(|f|f.name).collect::<Vec<_>>();
    let table=rows().into_iter().map(|(_,r)|(r.call,r.rule,r.example)).collect::<Vec<_>>();
    serde_json::json!({"CLI_V_STDLIB":standard,"CLI_V_INTRINSICS":intrinsic,"CLI_V_ROWS":table})
}
'''

def harvest(root,work,rust,run):
    h=work/'sections/cli/src'
    source=rust/'contract/cli/src'
    (h/'grammar.rs').write_text((source/'functions.rs').read_text()+'\n'+grammar)
    (h/'vocab.rs').write_text((source/'vocab.rs').read_text()+'\n'+(root/'oracle/snapshots.rs').read_text())
    (h/'vocab/recipes.rs').write_text((source/'vocab/recipes.rs').read_text()+'''
pub(super) fn alias_pairs()-> &'static [(&'static str,&'static str)] { ALIASES }
''')
    (h/'vocab/card.rs').write_text((source/'vocab/card.rs').read_text()+'\n'+(root/'oracle/sections.rs').read_text()+'''
pub(super) fn intro()-> &'static str {section("intro")}
pub(super) fn help_tail()-> &'static str {&HELP[HELP.find("Ops      ").unwrap()..]}
''')
    (h/'snapshots.rs').write_text('''mod vocab;
mod grammar;
fn main() {
    println!("{}",serde_json::json!([vocab::documentation(),grammar::roster()]));
}
''')
    run(2,'rustc','--edition=2021','-Cpanic=abort','-O','sections/cli/src/snapshots.rs',
        '-Adead_code','@commands.args','-o','snapshots')
    data,roster=json.loads(run(2,'./snapshots'))
    data.update(roster)
    sections=data.pop('sections')
    data['CLI_V_RULES']=sections[0]
    for name,index,width in [('OVERRIDES',1,2),('TAG_LINES',3,3),('HOW',7,4)]:
        fields=sections[index].split('\0')[:-1]
        data['CLI_V_'+name]=[fields[i:i+width] for i in range(0,len(fields),width)]
    order=sorted(range(len(data['CLI_V_STDLIB'])),key=lambda i:data['CLI_V_STDLIB'][i][0].lower())
    data['CLI_V_SORTED']=bytes(4*i for i in order)
    return data

def words(xs):
    return b''.join(struct.pack('<I',x) for x in xs)

def fields(rows):
    return [s.encode() for row in rows for s in ([row] if isinstance(row,str) else row)]

def pack(rows):
    parts=fields(rows)
    offsets=[4*(len(parts)+1)]
    for field in parts:offsets.append(offsets[-1]+len(field))
    return words(offsets)+b''.join(parts)

def generate(root,work,rust,run,report,write=False):
    data=harvest(root,work,rust,run)
    docs=rust/'contract/cli/src/vocab'
    for key,doc,marker in [('TAG_LINES','card',b'\n## tags'),('CONCEPTS','concepts',b'\n## ')]:
        raw=(docs/(doc+'.md')).read_bytes()
        pos=raw.index(marker)+len(marker)
        starts=[]
        for field in fields(data['CLI_V_'+key]):
            pos=raw.index(field,pos)
            starts.append(pos)
            pos+=len(field)
        data['CLI_V_'+key+'_ORIGINS']=words(starts)
    rules=(docs/'card.md').read_bytes().index(data['CLI_V_RULES'].encode())
    generated={}
    for name,value in data.items():
        if isinstance(value,list):
            generated[name+'_COUNT']=len(value)
            generated[name]=pack(value)
        else:generated[name]=value.encode() if isinstance(value,str) else value
    def replace(m):
        name=m[1]
        actual=ast.literal_eval(m[3])
        desired=generated.pop(name)
        if actual==desired:return m[0]
        if not write:
            i=next((i for i,(a,b) in enumerate(zip(actual,desired)) if a!=b),0) if isinstance(actual,bytes) else 0
            raise ValueError((name,i,str(actual[i:i+42] if isinstance(actual,bytes) else actual),
                              str(desired[i:i+42] if isinstance(desired,bytes) else desired)))
        encoded=repr(desired)
        if isinstance(desired,bytes):
            encoded='b"'+''.join('\\x%02x'%b for b in desired)+'"'
        return m[1]+m[2]+encoded
    result={}
    for name in ['roster','guides','carddata','views']:
        path=root/(name+'.lsrk')
        old=path.read_text()
        new=re.sub(r'(?m)(?<=^const )(\w+)(: (?:Slice\[u8\]|u32)=)(.*)$',replace,old)
        if name=='views':
            new=re.sub(r'start: [0-9]+, size: CLI_V_RULES.len',f'start: {rules}, size: CLI_V_RULES.len',new)
        if write and old!=new:path.write_text(new)
        else:assert old==new,name
        result[name]=hashlib.sha256(new.encode()).hexdigest()
    assert not generated,generated.keys()
    report['constant_tables']=result

def inventory(root,work,run,report):
    # Dependency rows are constant projections. Guard both the exact
    # declaration inventory and the key order used by the K indexes.
    run(2,'rustc','--edition=2021','-Cpanic=abort','-O',root/'oracle/declarations.rs',
        '@commands.args','-o','declarations')
    source=json.loads(run(2,'./declarations'))
    catalog=(root/'catalog.lsrk').read_text()
    checked={}
    for key in ('tags','attrs','rows','commands','context','transition','head',
                'compile','html','events','renamed','buttons'):
        label='CLI_V_'+('STYLES' if key=='rows' else key.upper())
        raw=ast.literal_eval(re.search('^const '+label+r': Slice\[u8\]=(.*)$',catalog,re.M)[1])
        start=int.from_bytes(raw[:4],'little')
        offsets=struct.unpack('<%dI'%(start//4),raw[:start])
        assert sorted(offsets)==list(offsets) and offsets[-1]==len(raw)
        names=[(r if isinstance(r,str) else r[0]).encode() for r in source[key]]
        stride,rem=divmod(len(offsets)-1,len(names))
        assert not rem and stride>0
        assert names==[raw[offsets[i]:offsets[i+1]] for i in range(0,len(offsets)-1,stride)],key
        checked[key]=len(names)
    assert f"const CLI_V_ATTRS_COUNT: u32={source['listed']}\n" in catalog
    digest=hashlib.sha256(json.dumps(source,sort_keys=True).encode()).hexdigest()
    assert digest==(root/'oracle/declarations.sha256').read_text().strip(),digest
    report['dependency_inventory']=dict(sha256=digest,keys=checked)

if __name__=='__main__':
    import argparse,os,subprocess
    from pathlib import Path
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--write',action='store_true',help='replace changed documentation constants after reviewing the source changes')
    args=parser.parse_args()
    root=Path(__file__).resolve().parents[1]
    rust=Path(os.environ['RUST_TREE']).resolve()
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'vocabulary'
    if not (work/'commands.args').exists():
        parser.error('run ./check.sh differential first to build the pinned dependencies')
    os.environ['TMPDIR']=str(work)
    def run(_, *cmd):
        return subprocess.check_output(cmd,cwd=work,text=True)
    report={}
    generate(root,work,rust,run,report,args.write)
    inventory(root,work,run,report)
    print(json.dumps(report,indent=2))
