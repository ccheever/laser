"""Compare symbol reads and the complete reached-slot projection on real inputs."""
import json,shutil
from pathlib import Path
from stage import rust,work
from constant_bench import compile_driver,sample_pairs
from integrate import build_adapter
from adapter.install import link

def measure(evidence):
    common={key:evidence[key] for key in ('host','rust_pin','rustc','compiler_pin')}
    common.update(commands=[],sha256=evidence['rung1']['sha256'])
    build=build_adapter(common)
    tree=work/'provider-timing'
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    src=tree/'web/src'
    link(tree,rust)
    (src/'bindings.rs').write_text((rust/'web/src/bindings.rs').read_text()+
        '\n#[cfg(test)]\n#[path="provider-bench.rs"]\nmod timing;\n')
    shutil.copyfile('oracle/provider-bench.rs',src/'provider-bench.rs')
    shutil.copyfile('oracle/adapter/observe.rs',src/'member_walk.rs')
    stops=(src/'binding-stops.rs').read_text()
    (src/'symbol_types.rs').write_text(stops[stops.index('#[derive(Deserialize, Ord'):stops.index('#[derive(Default)]\nstruct File')])
    (src/'bindings_window.txt').write_text((src/'binding_length_tests.rs').read_text().split('r#"')[1].split('"#')[0])
    fixture,=[q for q in json.loads(Path('oracle/queries.json').read_text()) if q[0]==28 and q[3]=='/fixture/app.contract']
    assert fixture[1]==[7,15] and fixture[4:]==[21,fixture[3],[1,4]]
    (src/'bindings_symbols.json').write_text(fixture[2])
    binary=compile_driver(tree,build,common)
    for name,reads,repeats,workload in [
        ('symbol',1,512,'One call-site lookup per compiler reply'),
        ('cached',16,32,'Sixteen repeated call-site lookups per compiler reply'),
        ('reached',0,4096,'Reached slot ids including projection of the virtualized list plan')]:
        report=dict(common,commands=common['commands'].copy(),samples=[],workload=workload)
        sample_pairs(report,binary,'bindings::timing::compare_provider_batch',repeats,max(reads,1),
                     name,EDGE_READS=str(reads))
