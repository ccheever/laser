"""Resolve the exact artifacts Cargo built, including its new per-crate out directories."""
import json, os
from pathlib import Path

def libraries(run,tree,package,*features):
    output=run('cargo','test','--offline','--locked','--no-run','--message-format=json',
               '-p',package,*features,cwd=tree)
    paths=set()
    libs={}
    debug={}
    for item in map(json.loads,output.splitlines()):
        if item.get('reason')=='build-script-executed' and 'exact-apple-vectors' in item['package_id']:
            os.environ['OUT_DIR']=item['out_dir']
        if item.get('reason')!='compiler-artifact': continue
        for name in item['filenames']:
            if name.endswith(('.rlib','.dylib','.so')):
                paths.add(Path(name).parent)
                # Build-script dependencies may have a separate serde_core.
                # Prefer the target test profile over Cargo's host override.
                key=item['target']['name']
                level=bool(item['profile'].get('debuginfo'))
                if key not in libs or level>=debug[key]:
                    libs[key]=name
                    debug[key]=level
    return [f'-Ldependency={p}' for p in sorted(paths)],libs

def compare(run,tree,root):
    flags,libs=libraries(run,tree,'exact-apple-inputs')
    run('rustc','--edition=2021','--cfg','linked',root/'arm.rs',*flags,
        '--extern','exact_apple_inputs='+libs['exact_apple_inputs'],
        '--extern','exact_engine_api='+libs['exact_engine_api'],'-o',root/'linked')
    answers=run(root/'linked')
    assert answers==Path('oracle/arm.tsv').read_text()
    return len(answers.splitlines())
