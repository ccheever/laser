"""Run each changed consumer against the relevant committed vectors."""
from check import work, src, here, replay
from assembly import root
import argparse, shutil, subprocess

parser=argparse.ArgumentParser()
parser.add_argument('--max',type=int,default=2)
parser.add_argument('names',nargs='+')
args=parser.parse_args()
for name in args.names:
    dest=work/('seam-'+name)
    dest.mkdir(exist_ok=True)
    for path in ['shared/occurrences','shared/expansion','shared/classes','vendor/base/table']:
        shutil.copyfile(root/(path+'.lsrk'),dest/(path.split('/')[-1]+'.lsrk'))
    family={'visits':'visits','component':'reads','class_rows':'classes','viewport':'viewport'}[name]
    lines=[s for s in (here/'vectors.tsv').read_text().splitlines() if s.startswith(family+'\t')]
    assert lines
    tests=replay('\n'.join(lines))
    generated=tests[tests.index('pub fn test_cl_anatomy_'+family+'_0('):]
    helper=(here/'replay.lsrk').read_text().split('fn cl_anatomy_test_reach')[0]
    helper+=(here/({'reads':'read'}.get(family,family)+'_test.lsrk')).read_text()
    theme=(root/'design/theme.lsrk').read_text()
    start=theme.index('pub fn cl_theme_leaves(')
    prefix='const CL_NONE: u32=4294967295\n'+theme[start:theme.index('\n// Origin',start)]
    if name in ('component','visits'):
        helper+=(here/'component_test.lsrk').read_text()
        snapshot=(src/'snapshot.lsrk').read_text()
        start=snapshot.index('fn cl_anatomy_contains(')
        prefix+=snapshot[start:snapshot.index('\n// Closure',start)]
    if name=='visits':
        helper+=(here/'read_test.lsrk').read_text()
        reads=replay('\n'.join(s for s in (here/'vectors.tsv').read_text().splitlines() if s.startswith('reads\t')))
        generated+=reads[reads.index('pub fn test_cl_anatomy_reads_0('):]
    files=['visits','component' if name=='visits' else name]
    if name=='class_rows':
        prefix='const CL_NONE: u32=4294967295\n'
        files=['class_rows','parts']
    for item in files:
        shutil.copyfile(src/(item+'.lsrk'),dest/(item+'.lsrk'))
    (dest/'tail.lsrk').write_text(prefix+'\n'+helper+'\n'+generated)
    command='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cat '+' '.join(f+'.lsrk' for f in files)+' tail.lsrk > check.lsrk && "$LASER" test check.lsrk'
    subprocess.run(['kmutate',dest/(name+'.lsrk'),'--root',dest,'--run',command,
                    '--max',str(args.max),'--out',work/(name+'.seam.tsv')],check=True)
