"""Measure the original share and the integrated K adapter with the same Oxc."""
import json, os, re, subprocess, sys
from pathlib import Path
from prepare import root,work

def install(pkg,adapter):
    file='web/src/regions/data_library.rs'
    source=(root/file).read_text()
    hooks=(adapter/'entries.rs').read_text()
    start=source.index('pub(super) fn read(')
    reader=source[start:source.index('\n}',start)+2]
    reader=reader.replace('fn read(', 'fn converted_read(').replace('inert(e,', 'converted_inert(e,')
    pieces=[source,(adapter/'bridge.rs').read_text(),
            (adapter/'semantic.rs').read_text().split('struct ArmFacts')[0],
            (adapter/'initializers.rs').read_text(), reader]
    for name in ('share','inert'):
        i=source.index('fn '+name)
        header=source[i:source.index('{',i)+1].replace('fn '+name, 'fn converted_'+name)
        body=hooks.split('// data_library '+name+'\n')[1].split('// ')[0]
        pieces.append(header+body.replace('super::split_write','split_write').replace('read(', 'converted_read(')+'}')
    pieces.append(Path('oracle/library_bench.rs').read_text())
    (pkg/file).write_text('\n'.join(pieces)+'\n')

def measure(exe,pkg,cmd,ev):
    path=work/'library-samples'
    with path.open('w') as fp:
        proc=subprocess.Popen([exe,'web_split_library_cost','--nocapture'],cwd=pkg/'web',stdout=fp,stderr=fp)
        _,status,rss=os.wait4(proc.pid,0)
        proc.returncode=os.waitstatus_to_exitcode(status)
        assert not proc.returncode,path.read_text()[-800:]
    rows=re.findall(r'SPLIT-LIB ([0-9 ]+)',path.read_text())
    assert len(rows)==18 and all(len(r.split())==4 for r in rows)
    result={k:ev[k] for k in ('rustc','compiler_pin','rust_pin','host')}
    result.update(workload='two modules including Oxc',batch=10,command=cmd,rows=rows,
                  columns=['declaration_pairs','bytes','rust_ns','adapter_ns'],
                  peak_rss_bytes=rss.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
    Path('library-cost.json').write_text(json.dumps(result,indent=2)+'\n')
