"""Target the shared reader in a disposable join without editing its source."""
import json, os, subprocess, tempfile
from pathlib import Path
import check

faults=[('key: b"default-members"','key: b"default-memberx"','workspace'),
        ('if width==0:\n', 'if width!=0:\n', 'diagnostics')]
with tempfile.TemporaryDirectory(dir=check.w) as temp:
    check.w=Path(temp)
    src=check.source()
    cases=Path('oracle/bounds/manifest.lsrk').read_text()
    observations=[]
    for old,new,case in [('', '', ''),*faults]:
        if old:
            assert check.manifest_provider().read_text().count(old)==src.count(old)==1
        (check.w/'manifest.lsrk').write_text(src.replace(old,new)+cases)
        cmd=[check.laser,'test','manifest.lsrk','--native-timeout-ms','3600000','--json']
        env=os.environ.copy()
        if env.get('AT_SDKROOT'): env['SDKROOT']=env['AT_SDKROOT']
        p=subprocess.run(cmd,cwd=temp,env=env,text=True,stdout=subprocess.PIPE)
        result=json.loads(p.stdout)
        assert result['arms']==['native-o3','native-asan-ubsan','pilot']
        if not old:
            assert p.returncode==0 and result['ok'] and result['passed']==2,result
            continue
        target='test_ci_manifest_'+case
        assert p.returncode==1 and result['failed']==1 and result['failures'][0]['test']==target,result
        observations.append(dict(was=old,became=new,exit=p.returncode,refused_by=target))
print(json.dumps(dict(command='python3 -B oracle/manifest_fault.py',baseline=2,faults=observations)))
