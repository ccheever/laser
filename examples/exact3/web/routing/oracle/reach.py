"""Relate the original test names to actual returned K calls on each test thread."""
from collections import defaultdict
from pathlib import Path
import os, re, sys

def record(text,trace,path,pattern):
    calls=defaultdict(set)
    for line in trace.read_text().splitlines():
        name,entry,kind=line.split('\t')
        if kind=='ffi':calls[name].add(entry)
    rows={}
    for name,status in re.findall(r'(?m)^test (\S+) \.\.\. (ok|FAILED)$',text):
        if re.fullmatch(pattern,name):
            rows[name]=(status,' '.join(sorted(calls[name])) or '-')
    if not rows: raise RuntimeError('no test names for '+path.name)
    path.write_text('test\tstatus\tbindings\n'+''.join(
        f'{name}\t{status}\t{bindings}\n' for name,(status,bindings) in sorted(rows.items())))
    return [name for name,(_,bindings) in rows.items() if bindings=='-']

def library(text,trace):
    missed=record(text,trace,Path('oracle/library.tsv'),r'(?:routes::(?:requests::tests|tests|route_walk)|route_tests)::\S+')
    assert not [n for n in missed if n.startswith('routes::requests::tests::')],missed
    return missed

def fixtures(text,trace):
    missed=record(text,trace,Path('oracle/fixtures.tsv'),r'\S+')
    assert not missed,missed

if __name__=='__main__':
    w=Path(os.environ['CARGO_TARGET_DIR'])/'web_routing_suite'
    if sys.argv[1]=='library':
        print(library((w/'web.log').read_text(),Path(sys.argv[2])))
    else:
        fixtures((w/'siblings.log').read_text(),w/'siblings.tsv')
