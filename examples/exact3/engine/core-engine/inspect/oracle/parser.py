import json
from events import events
from pathlib import Path as P

def parser(rust,work,run):
    source=(rust/'engine/core-engine/src/development/mod.rs').read_text()
    def part(a,b):
        start=source.index(a)
        return source[start:source.index(b,start)]
    text=part('#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]','impl std::fmt::Display')
    text+=part('fn parse_declarations','/// Monospace platform')
    text+=part('fn parse_core_row_keys','impl<const DATA')
    scene=None
    libs={}
    paths=set()
    data=run('cargo','test','--offline','--locked','-p','exact-core-engine','--features','development','--lib','--no-run','--message-format=json',cwd=work/'tree')
    for line in data.splitlines():
        if line.startswith('{'):
            event=json.loads(line)
            if event.get("reason")=="build-script-executed" and "exact-scene" in event['package_id']:
                scene=(P(event['out_dir'])/'scene-native.rs').read_text()
            for path in event.get('filenames',[]):
                if path.endswith((".rlib",".so",".dylib")):
                    paths.add(P(path).parent)
                    libs[event['target']['name']]=P(path)
    text+=events(source,scene)
    text+='mod subjects {\n'+P('oracle/subjects.rs').read_text()+part('fn subject_reads(', '#[cfg(test)]\nmod tests;')+'}\n'
    (work/'parser.rs').write_text('include!("abi/inspect.rs");\n'+text+P('oracle/parser.rs').read_text())
    args=[]
    for parent in sorted(paths):
        args+=['-L','dependency='+str(parent)]
    for name in ['serde_json','exact_num','exact_plan']:
        args+=['--extern',name+'='+str(libs[name])]
    run('rustc','--edition=2021','-O','parser.rs','-L','abi','-lstatic=inspect',*args,cwd=work)
    return run(work/'parser')
