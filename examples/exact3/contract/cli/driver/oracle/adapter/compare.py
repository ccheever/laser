"""Run the original vector producer again, linked to the adapted library."""
import os
import json
import subprocess
from suite import root, work, tree, command, lead

os.environ.update(CARGO_TARGET_DIR=str(tree/'target'), CARGO_PROFILE_TEST_DEBUG='0',
                  RUSTDOCFLAGS='-L dependency='+str(work)+' --extern cli_k='+str(work/'libcli_k.rlib'),
                  CLI_WORK=str(work), RUSTC_WRAPPER=str(lead/'compiler.py'))
build=command[:command.index('--')]+['--no-run','--message-format=json-render-diagnostics']
artifacts=subprocess.check_output(build,cwd=tree,text=True)
paths=set()
libs={}
for line in artifacts.splitlines():
    if not line.startswith('{'): continue
    obj=json.loads(line)
    for f in obj.get('filenames',[]):
        if f.endswith(('.dylib','.so','.rlib')):
            libs[obj['target']['name']]=f
            paths.add(os.path.dirname(f))
args=['--edition=2024',str(root/'oracle/harvest.rs'),'-o','adapted','-L','dependency=.','-L','native=.']
for p in sorted(paths):
    args+=['-L','dependency='+p]
for name in ['contract','contract_syntax','contract_types','contract_lower','contract_analyze','exact_data_seam','exact_plan']:
    args+=['--extern',name+'='+libs[name]]
(work/'adapted.args').write_text('\n'.join(args)+'\n')
subprocess.run(['rustc','@adapted.args'],cwd=work,check=True)
out=subprocess.check_output(['./adapted'],cwd=work)
(work/'adapted.tsv').write_bytes(out)
assert out==(root/'oracle/vectors.tsv').read_bytes(), 'adapted answers differ'
print(len(out.splitlines()))
