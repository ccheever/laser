"""Trace Rust test calls without touching any implementation or original test."""
import os,re
from pathlib import Path

def collect(game,work,run,label):
    tests=game/'hosted/tests'
    trace=work/(label+'.trace')
    trace.write_text('')
    os.environ['HW_TRACE']=str(trace)
    options=[]
    for path in sorted(tests.glob('*.rs')):
        text=path.read_text()
        text=re.sub(r'\.(frame|view|save|record|state|admit|shaders|pressure)\((?!ViewId|VIEW|\))',r'.traced_\1(',text)
        text=re.sub(r'(#\[test\]\s+fn \w+\(\) \{)',r'\1\n    crate::harvest::emit(format_args!("begin"));',text)
        text=text.replace('mounted.turn(Duration::ZERO).unwrap()', '''{
            let turn=mounted.turn(Duration::ZERO).unwrap();
            if let Turn::Frame(ref a)=turn {crate::harvest::emit(format_args!("mounted {a:?}"));}
            turn
        }''')
        text=text.replace('use super::*;', 'use super::*;\n    use crate::harvest::Trace as _;')
        name='trace_'+path.stem
        options.extend(['--test',name])
        (tests/(name+'.rs')).write_text(text+'\n'+Path('oracle/trace.rs').read_text())
    try:
        run('cargo','test','--offline','--locked','--features','dev-observer','-p','exact-game-hosted',*options,'--','--test-threads=1',cwd=game,log=label+'.log')
    finally:
        for f in tests.glob('trace_*.rs'):f.unlink()
    return trace.read_bytes()
