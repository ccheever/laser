"""Keep Swift and contract input bytes in the oracle, outside production K."""
import re, json, hashlib
from pathlib import Path
from cases import lit

def harvest(rust,work,run):
    tests=rust/'apple/tool/tests'
    substitutions=[]
    for fixture,bindings in [('s1_fold_host',{'fold_src':'swift/FoldHost.swift','owners':'swift/ContentOwners.swift'}),
                             ('pull_to_refresh',{'refresh_host_src':'refresh/RefreshHost.swift'})]:
        text=(tests/(fixture+'.rs')).read_text()
        for var,name in bindings.items():
            for op,old,new in re.findall(r'\b'+var+r'\.(replacen?)\(\s*"([^"]*)",\s*"([^"]*)"',text):
                substitutions.append((name,old,new,op=='replace'))
    assert len(substitutions)==6
    code=(tests/'nested_paging.rs').read_text()
    direct=code[code.index('fn direct_list('):code.index('fn samples(')]
    make=code[code.index('    let template = include_str!'):code.index('    let direct = direct_list')]
    make=make.replace('include_str!("nested_paging/app.contract")','&std::fs::read_to_string("apple/tool/tests/nested_paging/app.contract").unwrap()')
    runner=direct+'''
fn main() {
    let origin="http://127.0.0.1:4321";
'''+make+'''
    std::fs::write(std::env::args().nth(1).unwrap(), &nested).unwrap();
    let answer=std::panic::catch_unwind(||direct_list(&nested));
    if let Err(e)=answer {
        println!("{}",e.downcast_ref::<String>().unwrap());
    }
    for (i,chunk) in std::env::args().skip(2).collect::<Vec<_>>().chunks(4).enumerate(){
        let text=std::fs::read_to_string(format!("apple/{}",chunk[0])).unwrap();
        let result=if chunk[3]=="all" {text.replace(&chunk[1],&chunk[2])}
            else {text.replacen(&chunk[1],&chunk[2],1)};
        assert_ne!(text,result);
        std::fs::write(format!("{}-{i}",std::env::args().nth(1).unwrap()),result).unwrap();
    }
}'''
    (work/'patches.rs').write_text(runner)
    run(['rustc','--edition=2021','patches.rs'])
    path=work/'nested.input'
    args=[v for name,old,new,all_ in substitutions for v in (name,old,new,'all' if all_ else 'first')]
    failure=run([str(work/'patches'),str(path),*args],cwd=rust).strip()
    print('Rust direct_list:',failure,flush=True)
    samples=[]
    for i,(name,old,new,all_) in enumerate(substitutions):
        s=(rust/'apple'/name).read_text()
        expected=Path(str(path)+'-'+str(i)).read_text()
        samples.append([name,s,old,new,all_,expected])
    anchors=re.findall(r'let (?:wrapper|else_arm) = (".*?");',direct)
    assert len(anchors)==2
    for a in anchors:
        old=json.loads(a)
        if old in path.read_text(): raise ValueError('direct_list anchor changed')
        samples.append(['nested_paging',path.read_text(),old,'',False,None])
    import templates
    samples.extend(templates.collect(rust,work,run))
    return dict(direct_list=failure,rows=samples)

def make(rows):
    parts=[]
    for i,(_,s,old,new,every,expected) in enumerate(rows):
        n=0 if expected is None else len(expected.encode())
        call=f'at_lists_replace(s: {lit(s)}, old: {lit(old)}, fresh: {lit(new)}, every: {str(every).lower()}, edit dst: dst.as_mut_slice())'
        answer='n== -1 and dst[0]==91' if expected is None else f'n=={n} and dst.as_slice().eq_at(0,{lit(expected)})'
        parts.append(f'''
pub fn test_at_lists_patch_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8,{max(1,n)}]=fixed_new()
	dst[0]=91
	let n={call}
	return {answer}
''')
    return ''.join(parts)+Path('oracle/patch_misuse.lsrk').read_text()

def check(rust,work,run,laser,native,update=False):
    data=harvest(rust,work,run)
    path=Path('oracle/sources.json')
    if update: path.write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n')
    assert json.loads(path.read_text())==data
    tests=make(data['rows'])
    (work/'patch_tests.lsrk').write_text(Path('patch.lsrk').read_text()+tests)
    cmd=[laser,'test','patch_tests.lsrk','--json','--pilot-fuel','200000000']
    result=json.loads(run(cmd,env=native))
    assert result['ok'] and result['passed']==tests.count('pub fn test_')>0
    assert [(e['path'],e['status']) for e in result['entries']]==[('patch_tests.lsrk','complete')]
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    info=dict(command=['laser',*cmd[1:]],passed=result['passed'],arms=result['arms'],direct_list=data['direct_list'])
    print(info,flush=True)
    return info

if __name__=='__main__':
    import check as runner
    check(runner.rust,runner.work,runner.run,runner.laser,runner.native,runner.mode==['harvest'])
