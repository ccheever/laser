import os,subprocess,sys
from pathlib import Path as P
import vectors
from join import join
file=sys.argv[1]
tmp=P(os.environ['TMPDIR'])
path=tmp/('mut_'+file+'.lsrk')
if file=='spec':
    import check
    tests=check.replay_spec()
    group=['vendor/base/text','vendor/base/radix','../types','spec']
elif file=='retained':
    group=['retained']
    tests='@export_abi\nfn test_ce_native_retain'+P('oracle/components.lsrk').read_text().split('fn test_ce_native_retain')[1].split('@export_abi')[0]
elif file in ['native_menus','dialogs','packet']:
    group=['vendor/base/text','vendor/schema/types','vendor/schema/common','../types','packet','native_menus','dialogs']
    tests=P('oracle/private.lsrk').read_text()+vectors.dialogs()
else:
    from replay import tests as replay
    group=P('modules').read_text().split()
    tests=replay()
path.write_text(join(group)+tests)
sys.exit(subprocess.call([os.environ['LASER'],'test',path]))
