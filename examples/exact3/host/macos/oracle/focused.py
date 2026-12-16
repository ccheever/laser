from pathlib import Path
import re, subprocess, os, sys, tempfile
from replay import metadata_cases
name=sys.argv[1]
paths=['vendor/base/text','bytes','config','validate']
cases=[]
if name=='artifact':paths=['vendor/base/text','bytes','shared/release']
if name in ('features','node_features'):paths.extend(['vendor/base/ascii','vendor/engine/core-plan/native/words','build','vendor/base/digest','vendor/base/radix','vendor/base/fields','vendor/base/number','vendor/base/pull','vendor/base/json','plist','prebuilt'])
if name in ('features','node_features'):paths.append('manifest')
if name in ('features','node_features'):
    from node_cases import node_cases
    paths.extend(['vendor/plan/types','vendor/plan/entry','vendor/plan/reader','vendor/plan/code/layout',
                  'vendor/plan/code/decode','vendor/plan/code/unsettled','vendor/apple/tool/selection/literals',
                  'features' if name=='node_features' else 'node_features'])
    cases.extend(node_cases())
if name in ["manifest","options"]: paths.extend(["vendor/base/fields","vendor/base/number","vendor/base/radix","vendor/base/pull","vendor/base/json"])
if name=='package': paths.extend(['vendor/base/fields','vendor/base/number'])
if name=='providers': paths.extend(['vendor/base/fields','vendor/base/number','vendor/base/radix','vendor/base/pull','vendor/base/json','plist','manifest'])
if name in ['plist','validate']:
    paths.extend(['vendor/base/fields','vendor/base/number','vendor/base/radix','vendor/base/pull','vendor/base/json','plist'])
    for case in metadata_cases():
        if ('test_mac_plist_' in case)==(name=='plist'):
            cases.append(case)
else:
    if name=="options": paths.append("manifest")
    paths.append(name)
for part in (Path('oracle/protocol.lsrk').read_text()+Path('oracle/sweep_vectors.lsrk').read_text()).split('pub fn ')[1:]:
    if part.startswith('test_mac_'+name+'_'):
        cases.append('pub fn '+part)
if name=="plist":
    from replay import permission_cases
    cases.extend(permission_cases())
if name in ['prebuilt','build','admit','resources','documents']:
    if name in ['build','prebuilt']:
        paths.extend(['vendor/base/digest','vendor/base/radix','vendor/base/fields','vendor/base/number','vendor/base/pull','vendor/base/json','plist'])
        if name=='build':paths.append('prebuilt')
    if name in ['prebuilt','build']: paths.append('manifest')
    if name=='documents':paths.extend(['resources','vendor/base/fields','vendor/base/number'])
    from more import extra_cases
    cases.extend(c for c in extra_cases() if 'test_mac_'+name+'_' in c)
assert cases
with tempfile.TemporaryDirectory() as root:
    data='\n'.join(Path(f+'.lsrk').read_text() for f in paths)
    data=re.sub(r'^from .* import .*$', '', data, flags=re.M)
    data=re.sub(r'^(  )+',lambda m:'\t'*(len(m[0])//2),data,flags=re.M)
    path=Path(root)/'one.lsrk'
    path.write_text(data+'\n'+'\n'.join(cases))
    env=os.environ.copy()
    if 'MAC_TEST_SDK' in env:env['SDKROOT']=env['MAC_TEST_SDK']
    if name=='manifest':
        # Exercise the closing delimiter before the broader vectors.
        # A missing stop condition otherwise loops on a zero-filled tape.
        edge,=[c for c in cases if 'test_mac_manifest_object_stop(' in c]
        guard=Path(root)/'guard.lsrk'
        guard.write_text(data+'\n'+edge)
        subprocess.run([env['LASER'],'test',guard,'--json'],env=env,check=True)
    sys.exit(subprocess.run([env['LASER'],'test',path,'--json'],env=env).returncode)
