"""Confirm which assigned tests enter K, independently from suite exit codes."""
import json, os, re, sys
from group_runner import evidence, work, run, repo, oracle, rust

def trace():
    tree=work/'tree'
    tests=rust/'contract/cli/tests/it'
    expected=[]
    for name in ['library_rules','members','use']:
        names=re.findall(r'^#\[test\]\s*fn (\w+)\(',(tests/(name+'.rs')).read_text(),re.M)
        expected.extend(('r#use' if name=='use' else name)+'::'+test for test in names)
    trace=work/'entries.txt'
    trace.write_text('')
    binding=(work/'abi/imports.rs').read_text()
    binding+='\npub mod binding {\n'+(work/'abi/binding.rs').read_text()+'\n}\n'
    binding+='\npub mod fix_walk {\n'+(work/'abi/fix_walk.rs').read_text()+'\n}\n'
    binding+='\npub mod name_table {\n'+(work/'abi/name_table.rs').read_text()+'\n}\n'
    binding+='\npub mod metadata {\n'+(work/'abi/metadata.rs').read_text()+'\n}\n'
    binding+='\npub mod manifest {\n'+(work/'abi/manifest.rs').read_text()+'\n}\n'
    binding+='\npub mod exports {\n'+(work/'abi/exports.rs').read_text()+'\n}\n'
    binding+='\npub mod choices {\n'+(work/'abi/choices.rs').read_text()+'\n}\n'
    def log(m):
        return m[0]+'''
    if let Some(path)=std::env::var_os("IMPORT_TRACE") {
        use std::io::Write;
        let row=format!("{}\\t{}\\n", std::thread::current().name().unwrap_or("-"),"'''+m[1]+'''");
        std::fs::OpenOptions::new().append(true).open(path).unwrap().write_all(row.as_bytes()).unwrap();
    }'''
    instrumented,count=re.subn(r'^pub fn ((?:cli_|cs_)\w+)\(.*?\{',log,binding,flags=re.M)
    assert count>0
    (work/'trace.rs').write_text(instrumented)
    run(3,'instrument',['python3',oracle/'adapter/install.py','trace.rs'])
    env=dict(RUSTC_WRAPPER=str(repo.parent/'oracle/adapter/compiler.py'),CLI_WORK=str(work),
             CARGO_TARGET_DIR=str(tree/'target'),CARGO_PROFILE_TEST_DEBUG='0',
             TMPDIR=str(work.parent.parent/'contract-import-fixtures'),IMPORT_TRACE=str(trace))
    result=run(3,'assigned',['cargo','test','--offline','--locked','-p','contract','--test','it','--',
                           '--test-threads=2','--exact',*expected],cwd=tree,**env)
    passed=set(re.findall(r'^test (\S+) \.\.\. ok$',result,re.M))
    assert passed==set(expected)
    hits={case:set() for case in expected}
    for line in trace.read_text().splitlines():
        name,entry=line.split('\t')
        if name in hits: hits[name].add(entry)
    actual=set.union(*hits.values())
    entry=evidence['rungs']['3'][-1]
    entry.update(passed=len(passed),exports=count,seen=sorted(actual),
                 calls={k:sorted(v) for k,v in hits.items()})
    assert {'cli_reached_with_fixes','cli_import_ids'}<=actual
    print(len(expected),len(actual),'missing', [k for k,v in hits.items() if not v])

if __name__=='__main__':
    trace()
    (work/'trace.json').write_text(json.dumps(evidence['rungs']['3']))
