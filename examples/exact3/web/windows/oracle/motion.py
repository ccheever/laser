from pathlib import Path
import json,os
def compare(run,work,stage):
    src=Path(os.environ['RUST_TREE'])
    adapter=Path('oracle/adapter/transition.rs').read_text()
    path=work/'parse-observer.rs'
    reference=(src/'web/src/height_drag.rs').read_text()
    (work/'height-drag-spring.js').write_bytes((src/'web/src/height-drag-spring.js').read_bytes())
    ref=('struct HeightDrags {targets:std::collections::BTreeMap<u32,Vec<Transitions>>}\n'
         +reference[reference.index('impl HeightDrags'):reference.index('    pub(crate) fn choice_declaration')]
         +reference[reference.index('    pub(crate) fn script'):reference.index('fn held_transition')]
         +reference[reference.index('const MAX_SEGMENTS'):])
    choices=Path('oracle/adapter/choices.rs').read_text()
    path.write_text(adapter[:adapter.index('fn printed(')]+choices[choices.index('fn encode_transitions'):choices.index('impl HeightDrags')]+ref)
    os.environ['PARSE_ADAPTER']=str(path)
    os.environ['BINDINGS']=str(work/'windows.rs')
    records=run('cargo','build','--offline','--locked','--release','--manifest-path',src/'Cargo.toml',
        '--target-dir',work/'motion-control','-p','exact-motion','--message-format=json')
    dirs=set()
    for record in map(json.loads,records.splitlines()):
        for file in record.get('filenames',[]):
            if file.endswith('.rlib'):
                lib=Path(file)
                dirs.add(lib.parent)
                if 'exact_motion' in file: motion=lib
    deps=['-Ldependency='+str(p) for p in sorted(dirs)]
    exe=work/'motion'
    run('rustc','--edition=2021','-O','-Cpanic=abort','oracle/motion.rs','--extern','exact_motion='+str(motion),*deps,
        '-L',work,'-lstatic=windows','-o',exe)
    answers=run(exe).split()
    stage['transition_accepted'],stage['curves'],stage['spring_scripts'],stage['transition_inputs']=map(int,answers)
    assert stage['transition_inputs']>=1_000_000
