"""Relate the original test names to actual returned K calls on each test thread."""
from collections import defaultdict
from pathlib import Path
import os, platform, re, sys, subprocess

def record(text,trace,path,pattern,isolated=None):
    calls=defaultdict(set)
    for line in trace.read_text().splitlines():
        name,entry,kind=line.split('\t')
        if kind=='ffi':calls[name].add(entry)
    if isolated:
        name,entries=isolated
        calls[name].update(entries)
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
    # The encoder test uses unnamed scoped threads. Attribute returns only
    # from an isolated invocation of the same test executable, never from
    # the anonymous workers in a concurrent run.
    w=trace.parent
    name='every_published_document_defines_its_encoder_once'
    binary=Path(re.search(r'Running tests/route_requests.rs \((.*)\)',text)[1])
    assert binary.is_relative_to(w/'linked-target') and binary.is_file()
    separate=w/'encoder.tsv'
    separate.write_text('')
    args=[str(binary),'--exact',name,'--nocapture']
    if platform.system()=='Darwin':
        args=['sandbox-exec','-p','(version 1)(allow default)(deny network*)']+args
    result=subprocess.run(args,cwd=w/'linked/web',env=dict(os.environ,WEB_ROUTING_TRACE=str(separate)),
                          stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (w/'encoder.log').write_text(result.stdout)
    assert result.returncode==0 and 'test '+name+' ... ok' in result.stdout,result.stdout[-1200:]
    entries={key for _,key,kind in (r.split('\t') for r in separate.read_text().splitlines()) if kind=='ffi'}
    assert 'web_route_codec_emit' in entries and 'web_kept_session' in entries,entries
    missed=record(text,trace,Path('oracle/fixtures.tsv'),r'\S+',(name,entries))
    assert not missed,missed
    return dict(test=name,command='route_requests --exact '+name+' --nocapture',
                counts=re.search(r'(?m)^encoder: .*$',result.stdout)[0],bindings=sorted(entries))

if __name__=='__main__':
    w=Path(os.environ['CARGO_TARGET_DIR'])/'web_routing_suite'
    if sys.argv[1]=='library':
        print(library((w/'web.log').read_text(),Path(sys.argv[2])))
    else:
        print(fixtures((w/'siblings.log').read_text(),w/'siblings.tsv'))
