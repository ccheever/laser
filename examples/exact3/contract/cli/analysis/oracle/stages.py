"""Stage analysis roots and the unchanged dependency sources."""
import shutil
from group_runner import repo, work, evidence

modules = ['termination','collection','build_advice','lowered','placement','holes','entries','ranking','reply']


def stage():
    src=repo/'vendor'
    base=repo.parents[2]/'base/snapshot'
    newest=max(p for p in base.iterdir() if p.is_dir() and p.name.isdigit())
    for p in (src/'base').glob('*.lsrk'):
        if p.read_bytes()!=(newest/p.name).read_bytes():
            raise RuntimeError('refresh vendor/base/'+p.name+' from '+newest.name)
        shutil.copyfile(p,work/p.name)
    print('base content matches',newest.name,flush=True)
    evidence['base_snapshot']=newest.name
    types=src/'contract/types/shared.lsrk'
    lower=src/'contract/lower'
    for path in [types,*lower.rglob('*.lsrk')]:
        assert path.read_bytes()==(repo.parents[2]/path.relative_to(src)).read_bytes(),path
    shutil.copyfile(types,work/'typed.lsrk')
    shutil.copyfile(lower/'types.lsrk',work/'lower_types.lsrk')
    parts=[(lower/'foundation'/name).read_text() for name in
           ('bytes.lsrk','error.lsrk','warning_rank.lsrk')]
    # The lower group publishes these as fragments of one K module.
    (work/'rank_provider.lsrk').write_text('from "lower_types.lsrk" import ClDiagnostic\n'+'\n'.join(parts))
