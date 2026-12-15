import json, os, subprocess
from pathlib import Path

def libraries(tree, work):
    cmd = ['cargo','build','--offline','--locked','--release','-p','contract','--lib','--message-format=json']
    with (work/'cargo.jsonl').open('w') as log:
        subprocess.run(cmd,cwd=tree,stdout=log,check=True,env=dict(os.environ,CARGO_PROFILE_RELEASE_LTO='false'))
    args = ['rustc','--edition=2024','-O','-Cpanic=abort']
    deps = set()
    for line in (work/'cargo.jsonl').read_text().splitlines():
        item=json.loads(line)
        if item['reason']!='compiler-artifact': continue
        for f in item['filenames']:
            if f.endswith(('.rlib','.dylib','.so')):
                deps.add(str(Path(f).parent))
                name=item['target']['name']
                if name=="serde_json" and "raw_value" not in item["features"]: continue
                if name in ('contract','contract_types','contract_syntax','contract_lower','exact_plan','serde_json'):
                    args.extend(['--extern',name+'='+f])
    for path in sorted(deps):
        args.extend(['-L','dependency='+path])
    (work/'rustc.json').write_text(json.dumps(args))
    return cmd, args

if __name__=='__main__':
    libraries(Path(os.environ['RUST_TREE']),Path(os.environ['CARGO_TARGET_DIR'])/'proof')
