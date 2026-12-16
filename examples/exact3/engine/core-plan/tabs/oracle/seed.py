"""Fast replay of the boot family before the complete workspace is built."""
from pathlib import Path
import json, os, re, subprocess

def seed(rust,work,run):
    root=rust/'engine/core-plan/src'
    code=(root/'tabs.rs').read_text()
    tests=(root/'tabs_tests.rs').read_text()
    def part(start,end):
        return code[code.index(start):code.index(end,code.index(start))]
    selector=(part('const ROLE:', '/// A node no region')+
              part('#[derive(Default)]\nstruct Entry','    #[inline]\n    fn read(')+
              '}\nstruct Tree(Vec<Entry>);\nimpl Tree {\n'+
              part('    fn root_of(', '/// The boot passes'))
    (work/'counts.rs').write_text(re.search(r'for tabs in (\[.*?\])',tests)[1])
    order=re.search(r'let order: Vec<usize> = (match reversed .*?\n    });',tests,re.S)[1]
    (work/'order.rs').write_text('{ let tabs:usize=count; let order:Vec<usize>='+order+';order }')
    bridge=Path('oracle/adapter/view.rs').read_text().split('// Each span')[0]
    trace=Path('oracle/trace.rs').read_text().split('pub(super) fn sites')[0]
    program=(selector.replace('fn to_open(', 'fn rust_open(')+'mod bridge {'+bridge+'}\nmod trace {'+trace+
             Path('oracle/boot.rs').read_text()+'}\n')
    (work/'seed.rs').write_text(program)
    run(2,'rustc','--edition=2021','--test','seed.rs')
    dest=work/'seed.jsonl'
    dest.unlink(missing_ok=True)
    os.environ['CP_TABS_TRACE']=str(dest)
    run(2,'./seed','--test-threads=1')
    return dest
