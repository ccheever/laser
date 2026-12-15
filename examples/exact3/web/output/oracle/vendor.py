from pathlib import Path as P
import shutil
root=P('../../contract/cli')
dest=P('oracle/adapter/vendor/cli')
paths=list((root/'agent').glob('*.lsrk'))+list((root/'agent/oracle/adapter').glob('*.*'))
paths+=[root/n for n in ['shared.lsrk','paths/exports.lsrk','paths/workspace_policy.lsrk','agent/oracle/scans.py']]
paths+=[root/'vendor/plan'/(n+'.lsrk') for n in ['types','reader','code/decode','analysis/layout','analysis/common','analysis/plan','analysis/code','analysis/rows','analysis/row_deps','analysis/scans']]
for p in paths:
    d=dest/p.relative_to(root)
    d.parent.mkdir(exist_ok=True,parents=True)
    shutil.copy(p,d)
