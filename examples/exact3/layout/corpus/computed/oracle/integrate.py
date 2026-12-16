"""Compare stock and adapter outcomes by test and by diagnostic."""
import json
import re
from check import OUT, RUST, SRC, integrated_code, native, run, COMMANDS
from overlay import install
from linked import imports
from workspace import tree, ARGS
from pathlib import Path
import os

def build():
    source=OUT/'observations.lsrk'
    source.write_text(imports(integrated=True)+integrated_code(['computed']))
    return native(source)

def stage():
    root=tree('observed')
    src=root/'layout/corpus/src'
    (src/'box_page.rs').write_bytes(Path('oracle/adapter/box_page.rs').read_bytes())
    for name in ['layout/corpus/src/main.rs','layout/parity/tests/parity.rs']:
        (root/name).write_text((RUST/name).read_text()+'''
#[link(name="observations",kind="static")] extern "C" {}
#[allow(dead_code,unused_imports)]
mod lc {include!(concat!(env!("LC_LIB"),"/observations.rs"));}
''')
    install(src,SRC)
    return root

def run_tests(root,adapter):
    target=OUT/'adapter-target' if adapter else Path(os.environ['CARGO_TARGET_DIR'])/'layout-corpus-oracle'
    env={'LC_LIB':str(OUT),'RUSTFLAGS':f'-Lnative={OUT}'} if adapter else {}
    code,data=run(*ARGS,'--target-dir',target,'-p','exact-layout-corpus','-p','exact-layout-parity','--','--test-threads=2',env=env,cwd=root,failure=None)
    log=data.decode(errors='replace')
    (OUT/('adapter.log' if adapter else 'stock.log')).write_bytes(data)
    lines=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',log)
    if len(lines)!=5: raise RuntimeError(log[-3500:])
    def counts(rows):
        return dict(zip(['passed','failed','ignored'],[sum(map(int,col)) for col in zip(*rows)]))
    rows=re.search(r'controls-paragraph-line-edges-differing.tsv is not .*?kept and gone: \d+ rows',log,re.S)
    return dict(exit=code,corpus=counts(lines[:3]),parity=counts(lines[3:]),
                computed=re.findall(r'^test (computed::\S+) \.\.\. ok',log,re.M),
                failures=re.findall(r'^test (\S+) \.\.\. FAILED',log,re.M),
                diagnostic=rows.group().splitlines() if rows else [])

def integration():
    at=len(COMMANDS)
    stats=build()
    root=stage()
    stock=run_tests(RUST,False)
    adapter=run_tests(root,True)
    result=dict(native=stats,stock=stock,adapter=adapter,matched=stock==adapter,
                passed=adapter==stock and not stock['exit'],commands=COMMANDS[at:])
    (OUT/'comparison.json').write_text(json.dumps(result,indent=2))
    print(json.dumps(adapter),flush=True)
    assert result['matched'] and adapter['computed'] and len(adapter['failures'])==adapter['corpus']['failed']
    return result

if __name__=='__main__': integration()
