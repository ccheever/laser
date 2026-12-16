"""Exercise the view reader with all four sets of original Rust replies."""
import argparse, shutil, subprocess
from check import work, src, here, replay
from assembly import root, join

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--max',type=int,default=2)
    args=parser.parse_args()
    dest=work/'seam-view'
    dest.mkdir(exist_ok=True)
    shutil.copyfile(root/'shared/views.lsrk',dest/'views.lsrk')
    shutil.copyfile(src/'view.lsrk',dest/'view.lsrk')
    families={'label','elements','uses','placement'}
    raw=[line for line in (here/'vectors.tsv').read_text().splitlines()
         if line.split('\t')[0] in families]
    assert {s.split('\t')[0] for s in raw}==families
    tests=replay('\n'.join(raw))
    generated=tests[tests.index('pub fn test_cl_anatomy_placement_0('):]
    prefix=join.library().expandtabs(2)+'\n'+(src/'slot.lsrk').read_text()
    helper=(here/'replay.lsrk').read_text().split('fn cl_anatomy_test_reach')[0]
    helper+=(here/'view_test.lsrk').read_text()+(here/'placement_test.lsrk').read_text()
    (dest/'tail.lsrk').write_text(prefix+'\n'+helper+'\n'+generated)
    command=('if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
             'cat view.lsrk tail.lsrk > check.lsrk && "$LASER" test check.lsrk --native-timeout-ms 3600000')
    subprocess.run(['kmutate',dest/'view.lsrk','--root',dest,'--run',command,
                    '--max',str(args.max),'--out',work/'view.seam.tsv'],check=True)

if __name__=='__main__':
    main()
