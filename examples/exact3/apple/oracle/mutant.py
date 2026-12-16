"""Fast, family-specific three-arm replays for kmutate's private copies."""
import json, os, subprocess, sys
from pathlib import Path
import join, replay

part = sys.argv[1]
data = Path('oracle/vectors.txt').read_text()
private = join.read('oracle/private')
prefix = join.shared(registry=part!='identifiers',cursor=part=='identifiers')+'\n'
if part=='registry':
    src=join.registry()+'\n'+join.read('oracle/registry_private')
elif part=='diagnostics':
    src=join.diagnostics()+'\n'+replay.diagnostics()
elif part == 'identifiers':
    src = prefix + join.read('identifiers')+replay.tests(data,['turn'])+private.split('pub fn test_apple_configuration')[0]
elif part == 'admission':
    src=join.admission()+'\n'+replay.tests(data,['admit'])+'\n'+join.read('oracle/admission_private')
elif part == 'cursor':
    from native import check_owner
    check_owner(Path.cwd(),Path(os.environ['LASER']),data)
    sys.exit()
else:
    cases = {'identifier_io':[],'accessibility':['access'],'revision':['header','revision'],'links':['select','origin','grid','create','skip','seek'],
             'seek':['seek'],'link_table':['rows','name']}[part]
    src = prefix+join.portable()+'\n'+replay.tests(data,cases)+ 'pub fn test_apple_configuration'+private.split('pub fn test_apple_configuration')[1]
if sys.argv[2:]==['fast']:
    entry='pub fn test_apple_'
    Path('replay.lsrk').write_text(src.replace(entry,'@export_abi\n'+entry))
    subprocess.run([os.environ['LASER'],'build','replay.lsrk','--target=wasm32',
                    '--release','--lean','-o','replay.wasm'],check=True)
    count=int(subprocess.check_output(['node','oracle/wasm.js','replay.wasm'],text=True))
    assert count==src.count(entry)>0
    sys.exit()
Path('replay.lsrk').write_text(src)
env = os.environ.copy()
if sys.platform=='darwin':
    env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
r=subprocess.run([env['LASER'],'test','replay.lsrk','--native-timeout-ms','3600000','--json'],env=env)
sys.exit(r.returncode)
