"""Time the private shipping send function and the actual message adapter."""
from pathlib import Path
import json, os

def bench(run, tmp):
    root=Path(os.environ['RUST_TREE'])
    src=root/'web/src'
    # exact-grants has serde_json as a normal dependency. The plan build
    # script alone provides only a host build dependency.
    log=run('cargo','build','--manifest-path',root/'Cargo.toml','--offline','--locked',
            '--release','-p','exact-plan','-p','exact-grants','--message-format=json')
    paths=set()
    deps={}
    for item in map(json.loads,log.splitlines()):
        if item['reason']!='compiler-artifact': continue
        for filename in item['filenames']:
            path=Path(filename)
            if path.suffix not in ('.rlib','.dylib','.so'): continue
            paths.add(path.parent)
            deps[item['target']['name']]=path
    libs=[]
    for name in ('exact_plan','serde_json'):
        libs.extend(['--extern',name+'='+str(deps[name])])
    for p in sorted(paths):
        libs.extend(['-L','dependency='+str(p)])
    def function(name,signature):
        text=(src/name).read_text()
        start=text.index(signature)
        return text[start:text.index('\n}',start)+2]
    (tmp/'message.rs').write_bytes((src/'world_message.rs').read_bytes())
    (tmp/'quote.rs').write_text(function('resource.rs','pub(crate) fn quote('))
    original=Path('oracle/harvest.rs').read_text()
    program=(original[:original.index('use exact_static_web')]+
             'use serde_json::Value;\nuse std::collections::BTreeMap;\nmod sanitize {\n'+
             function('sanitize.rs','pub fn escape_inline_script(')+'\n}\n'+
             original[original.index('struct Delivery'):original.index('mod runtime;')]+
             original[original.index('fn program('):original.index('fn send(')]+
             Path('oracle/bench.rs').read_text().split('mod adapter {')[0]+
             Path('oracle/message_bench.rs').read_text())
    bench=tmp/'bench_message.rs'
    bench.write_text(program)
    env=dict(os.environ,ADAPTER=str(Path('oracle/adapter/lib.rs').resolve()),
             SEND=str(Path('oracle/adapter/message.rs').resolve()),BINDINGS=str(tmp/'webmodules.rs'))
    env.pop('MODULES_TRACE',None)
    exe=tmp/'message-bench'
    run('rustc','--edition=2021','-O','-C','panic=abort','-C','lto=thin','-C','codegen-units=1',
        bench,*libs,'-L',tmp,'-lstatic=webmodules','-o',exe,env=env)
    samples=run(exe,env=env)
    print(samples)
    Path('message-baseline.csv').write_text(samples)
