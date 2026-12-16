"""Check the contribution of each binding to each public output separately."""
from collections import Counter
from pathlib import Path
import os,subprocess

# Mark record boundaries only after all println! arguments have run.
MARKERS=r'''
macro_rules! println {
    ($($arg:tt)*) => {{
        std::println!($($arg)*);
        if let std::option::Option::Some(path)=std::env::var_os("CL_EXPRESSIONS_SEQUENCE") {
            use std::io::Write;
            writeln!(std::fs::OpenOptions::new().append(true).open(path).unwrap(),"@").unwrap();
        }
    }};
}
'''

def split_source(code):
    # A second test executable deliberately ignores a successful K call
    # only on share. Keep the stock implementation out of the live probe.
    path=Path(os.environ['RUST_TREE'])/'contract/lower/src/expr.rs'
    rust=path.read_text().split('pub fn command_args',1)[1].split('/// [`compile`]',1)[0]
    assert 'fn main()' in code and code.count('use contract_lower::expr::command_args;')==1
    return code.replace('use contract_lower::expr::command_args;',"""
fn command_args<'a>(name:&str,args:&'a [Expr])->Vec<Option<&'a Expr>> {
    let from_k=contract_lower::expr::command_args(name,args);
    if name=="share" { stock_command_args(name,args) } else { from_k }
}
fn stock_command_args"""+rust)


def selected(binary,overlay,name,start,count,expected,second=False):
    env=dict(os.environ,CL_EXPRESSIONS_SKIP=name,CL_EXPRESSIONS_LIVE='1',
             CL_EXPRESSIONS_RANGE=f'{start}-{start+count}')
    env.pop('CL_EXPRESSIONS_TRACE',None)
    if second: env['CL_EXPRESSIONS_SECOND']='1'
    p=subprocess.run([binary],cwd=overlay,env=env,stdout=subprocess.PIPE,
                     stderr=subprocess.STDOUT,text=True,timeout=90)
    return bool(p.returncode or p.stdout!=expected)


def matrix(work,overlay,binaries,expected,reached):
    sequence=(work/'sequence').read_text().splitlines()
    rows=[]
    current=Counter()
    for name in sequence:
        if name=='@':
            rows.append(current)
            current=Counter()
        else: current[name]+=1
    answers=expected.splitlines()
    assert len(rows)==len(answers) and not current,(len(rows),len(answers),current)
    before=Counter()
    live=binaries['expressions_live']
    split=binaries['expressions_split']
    env=os.environ.copy()
    env.pop('CL_EXPRESSIONS_TRACE',None)
    assert subprocess.check_output([split],cwd=overlay,env=env,text=True)==expected
    # Even the split passes the old global bypass control.
    command='cl_expr_command_args'
    assert selected(split,overlay,command,0,sum(r[command] for r in rows),expected)
    controls=[]
    detected=0
    visible=set()
    sensitive=set()
    for i,row in enumerate(rows):
        for name,count in sorted(row.items()):
            first=before[name]
            before[name]+=count
            changes=int(selected(live,overlay,name,first,count,expected))
            if not changes and selected(live,overlay,name,first,count,expected,second=True):
                changes=2
            if changes:
                visible.add(name)
                sensitive.add(i)
            controls.append(f'{i+1}\t{name}\t{count}\t{int(changes)}\n')
            if name==command and answers[i].startswith('command\tshare\t'):
                assert changes==1 and not selected(split,overlay,name,first,count,expected),('split escaped',i+1)
                detected+=1
    assert detected==sum(line.startswith('command\tshare\t') for line in answers)>0
    # Assembly and decoder fixtures have no crate calls. Every output
    # that does make a call has to depend on at least one of its results.
    assert sensitive=={i for i,row in enumerate(rows) if row}
    assert visible==reached==set(before),(reached-visible,set(before)^reached)
    output=work/'case-probes.tsv'
    output.write_text('record\tentry\tcalls\tchanges\n'+''.join(controls))
    stored=Path(__file__).with_name('case-probes.tsv')
    assert stored.read_bytes()==output.read_bytes(),'public per-input routing or answer dependence changed'
    return dict(records=len(rows),dependent_records=len(sensitive),calls=sum(before.values()),pairs=len(controls),
                changed=sum(not line.endswith('\t0\n') for line in controls),
                second_only=sum(line.endswith('\t2\n') for line in controls),
                entries=len(visible),split_refusals=detected)
