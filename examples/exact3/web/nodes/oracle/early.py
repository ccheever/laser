"""Observe plan inputs for two cases that stop before the nodes projection."""
import os
from pathlib import Path
import re
import subprocess
import sys

def harness(root):
    tests=(root/'web/src/regressions_tests.rs').read_text()
    source=tests.split('fn resource_used_by_later_node_names_its_declaration() {',1)[1].split('    let (_temp',1)[0]
    nested=tests.split('fn nested_option_lowering_refuses_each_generated_depth() {',1)[1]
    builder=nested[nested.index('    for depth'):nested.index('            let plan = crate::plan')]
    return '''fn harvest_early() {
    use exact_plan::{asm::Asm, builder::PlanBuilder, Opcode};
    use std::io::Write;
    let path=std::path::PathBuf::from(std::env::var_os("WEB_NODES_VECTORS").unwrap());
    let mut f=std::fs::File::create(path.with_extension("early")).unwrap();
''' + source + '''
    let plan=contract::compile(source).unwrap();
    assert_eq!(plan.resources.len(),1);
    let row=plan.resources.iter().next().unwrap();
    assert!(plan.fetches.is_empty());
    let fetched=plan.fetches.iter().any(|a|plan.str(plan.sources[a.source.0 as usize].name)==plan.str(row.source));
    writeln!(f,"resource\\t{}\\t{}\\t{}\\t{}",plan.str(row.name),plan.str(row.source),plan.resources.len(),fetched).unwrap();
''' + builder + '''
            let raw=plan.code(code).iter().map(|b|format!("{b:02x}")).collect::<String>();
            let nested=depth+usize::from(inner=="none")>=2;
            writeln!(f,"option\\t{depth}\\t{inner}\\t{raw}\\t{nested}").unwrap();
        }
    }
}
'''

def capture(root,work):
    # Standalone bootstrap against artifacts of the original locked build.
    path=work/'early.rs'
    path.write_text(harness(root)+'fn main(){harvest_early()}\n')
    build=Path(os.environ['CARGO_TARGET_DIR'])/'debug/build'
    cmd=['rustc','--edition=2021',path,'-o',work/'early']
    for path in build.glob('*/*/out'):
        cmd.extend(['-L','dependency='+str(path)])
    for dep in ['contract','exact-plan']:
        name=dep.replace('-','_')
        lib,=(build/dep).glob('*/out/lib'+name+'-*.rlib')
        cmd.extend(['--extern',name+'='+str(lib)])
    subprocess.run(cmd,check=True)
    subprocess.run([work/'early'],env=dict(os.environ,WEB_NODES_VECTORS=str(work/'linked.tsv')),check=True)

if __name__=='__main__':
    capture(Path(os.environ['RUST_TREE']),Path(os.environ['TMPDIR']))

def replay(work,run):
    # Use the expression owner's recipe for the bytecode visitor. Keep its
    # graph separate from the projection unit to avoid duplicate vendors.
    import json
    dest=work/'early-check'
    dest.mkdir(exist_ok=True)
    cwd=Path.cwd()
    try:
        os.chdir('..')
        sys.path.insert(0,str(Path('oracle').resolve()))
        from join import assemble
        src=assemble(['lower','expressions'],dest,{}).read_text()
    finally:
        sys.path.pop(0)
        os.chdir(cwd)
    # As in expressions/oracle/join.py, omit the standalone paint
    # consumer. It depends on edits and is outside this visitor.
    for symbol in ['web_expressions_insert_rule','web_dataset_collect','web_dataset_program']:
        src,n=re.subn(r'(?m)^(?:@export_abi\n)?(?:pub )?fn '+symbol+r'\([^\n]*(?:\n  [^\n]*)*','',src)
        assert n==1
    def leaf(group,file,name):
        text=(Path('..')/group/(file+'.lsrk')).read_text()
        return re.search(r'(?m)^(?:pub )?fn '+name+r'\([^\n]*(?:\n\t[^\n]*)*',text)[0]+'\n'
    for name in ['web_resource_ordinary_live','web_resource_live']:
        src+=leaf('resources','view',name)
    for f,name in [('append','valid'),('append','at'),('append','same'),('replies','table'),('facts','fetch')]:
        src+=leaf('sources',f,'web_sources_'+name)
    for name in ['web_census_put','web_census_num']:
        src+=leaf('census','common',name)
    for name in ['web_census_resource','web_census_admit','web_census_requirement','web_census_reject']:
        src+=leaf('census','admission',name)
    path=dest/'prerequisites.lsrk'
    src=src.expandtabs(2)
    path.write_text(src)
    result=run(os.environ['LASER'],'build',path,'--release','--lean','--static-lib',dest/'libearly.a')
    a,t=map(int,re.search(r'LEAN (\d+)/(\d+)',result).groups())
    tests=leaf('expressions','oracle/replay','web_expressions_test_read')
    lines=Path('oracle/early.tsv').read_text().splitlines()
    kind,name,source,count,fetched=lines[0].split('\t')
    assert (kind,name,source,count,fetched)==('resource','answer','load','1','false')
    tests+=f'''
pub fn test_web_nodes_resource_requirement() -> bool:
    var outbuf: FixedArray[u8,96]=fixed_new()
    let live=web_resource_live(snapshot: 0, turns: 0, resources: {count}, routes: 0, reach: 0, extended: 0, window: 0, form: 0)
    var offsets: FixedArray[u32,1]=fixed_new()
    let index=web_sources_fetch(name: b"{source}", sources: b"", offsets: offsets.as_slice(), paginated: false)
    if index!=-76 or (index>=0)!={fetched}: return false
    let missing=web_census_resource(platform: false, world: false, module: false, esm: false, fetched: index>=0)
    let requests=web_census_admit(snapshot: false, fragment: false, embed: false, live:, style_candidate: false, root_font: false, scheme: false, unsupported_resource: missing, clock: false, sequences: false, module_events: false, modules: false, surface: false, faces: false, keyframes: false, routes: false)
    if requests!=4: return false
    let need=b"a resource answer or refresh"
    let size=web_census_requirement(index: 2, clock: b"", edit dst: outbuf.as_mut_slice())
    if size!=as_i64(need.len) or not outbuf.as_slice().eq_at(0,need): return false
    var reason: FixedArray[u8,96]=fixed_new()
    let expected=b"Declaration {name} needs a resource answer or refresh"
    let n=web_census_reject(kind: 2, site: 0, name: b"{name}", need: outbuf.as_slice().take(need.len), error: b"", failed: false, edit dst: reason.as_mut_slice())
    return n==as_i64(expected.len) and reason.as_slice().eq_at(0,expected)
'''.replace('\n    ','\n\t')
    for line in lines[1:]:
        kind,depth,inner,code,nested=line.split('\t')
        assert kind=='option'
        blob=''.join('\\x%02x'%b for b in bytes.fromhex(code))
        expected='1' if nested=='false' else ''
        failure=-14 if nested=='true' else 0
        tests+=f'\npub fn test_web_nodes_option_{depth}_{inner}() -> bool:\n\treturn web_expressions_test_read(code: b"{blob}", facts: b"", frames: b"", expected: b"{expected}", failure: {failure})\n'
    path.write_text(src+'\n'+tests.expandtabs(2))
    result=json.loads(run(os.environ['LASER'],'test',path,'--pilot-fuel','50000000','--native-timeout-ms','3600000','--json'))
    from verified import verified
    verified(result,path)
    assert result['passed']>=7 and result['arms']==['native-o3','native-asan-ubsan','pilot']
    return dict(approved=a,residual=t-a,replay=result,rows=len(lines))
