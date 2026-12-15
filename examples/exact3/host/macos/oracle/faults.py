"""Instrument only the scratch ABI. A marker follows each checked FFI return."""
from collections import defaultdict
from pathlib import Path
import os
import re
import subprocess
import sys


def instrument(src):
    for file in ['adapter.rs','options.rs','queries.rs']:
        path=src/file
        path.write_text(re.sub(r'note\("\w+"\);','',path.read_text()))
    path=src/'mac.rs'
    def wrap(m):
        name=m['name']
        return (m['header']+f'\n    if crate::adapter::skipped("{name}") {{return Ok(Default::default());}}'
                +m['body']+f'\n    crate::adapter::note("{name}");'+m['result'])
    data,n=re.subn(r'(?P<header>^pub fn (?P<name>mac_\w+|at_selection_literal_string|cp_bytecode)\([^\n]*\{)'
                   r'(?P<body>.*?LaserError::from_status\(st\)\?;)(?P<result>\n    Ok\([^\n]+\)\n\})',
                   wrap,path.read_text(),flags=re.M|re.S)
    assert n==len(re.findall(r'^pub fn (?:mac_\w+|at_selection_literal_string|cp_bytecode)\(',data,re.M))
    path.write_text(data)
    with (src/'adapter.rs').open('a') as f:
        f.write('''
fn skipped(name:&str)->bool{
    static SKIP:std::sync::OnceLock<String>=std::sync::OnceLock::new();
    if SKIP.get_or_init(||std::env::var("MAC_K_SKIP").unwrap_or_default())!=name {return false}
    note(&format!("skipped_{name}"));
    true
}
''')


def exercised(work,tree,env,log):
    """Repeat one passing case with one wrapper returning the default.
    Reject missing checked returns even if another path computed the answer.
    Keep assertion failures distinct from failures of the call requirement.
    """
    runners={}
    for line in log.read_text(errors='replace').splitlines():
        if m:=re.match(r'\s*Running .+ \((.*)\)$',line):
            binary=m[1]
        if m:=re.match(r'^test ([\w:]+) \.\.\. ok$',line):
            runners[m[1]]=binary
    by_op=defaultdict(set)
    hits=work/'k-calls.tsv'
    if not hits.exists():return {'missing':['no ABI observations']}
    for line in hits.read_text().splitlines():
        case,op=line.split('\t')
        if case in runners:by_op[op].add(case)
    answer={}
    for op,cases in sorted(by_op.items()):
        # Prefer local fixture and unit tests over Swift subprocess exercises.
        def cost(name):
            return ('hostless-' in runners[name],'swift' in name,len(name),name)
        for name in sorted(cases,key=cost)[:3]:
            folder=work/'faults'/op/name
            folder.mkdir(parents=True,exist_ok=True)
            args=[runners[name],'--exact',name]
            result=subprocess.run(args,cwd=tree/'host/macos',env=dict(env,MAC_K_DIR=str(folder),MAC_K_SKIP=op),
                                  stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            (folder/'output').write_bytes(result.stdout)
            markers=folder/'k-calls.tsv'
            if not markers.exists():continue
            records=markers.read_text().splitlines()
            if f'{name}\tskipped_{op}' not in records:continue
            assert f'{name}\t{op}' not in records
            failed=result.returncode!=0 and b'test result: FAILED' in result.stdout
            answer[op]=dict(case=name,caught_by='libtest' if failed else 'completion requirement')
            if failed:break
    missing=sorted(set(by_op)-set(answer))
    # Requiring the first successful run's ABI entries makes a subsequent
    # uninstrumented fallback fail even if it produces matching Rust bytes.
    missing+=missing_returns(by_op,sys.platform)
    return dict(entries=answer,missing=missing)


def missing_returns(observed,platform):
    required=set(Path('oracle/required-returns.txt').read_text().split())
    if platform=='darwin':
        required.update(Path('oracle/darwin-returns.txt').read_text().split())
    return sorted(required-set(observed))
