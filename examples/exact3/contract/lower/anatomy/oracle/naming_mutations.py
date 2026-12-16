"""Replay only the component-name projections against their stored Rust results."""
import hashlib, json, os, shutil, subprocess
from check import work, src, here, replay
from assembly import root, stage_component_names


def prepare():
    dest=work/'membership-sweep'
    dest.mkdir(exist_ok=True)
    for path in (src/'membership.lsrk',root/'types.lsrk',root/'shared/component_names.lsrk',
                 root/'vendor/base/text.lsrk'):
        shutil.copyfile(path,dest/path.name)
    stage_component_names(root,dest)
    raw='\n'.join(line for line in (here/'vectors.tsv').read_text().splitlines()
                  if line.startswith('membership\t'))
    tests=replay(raw)
    prefix=(here/'replay.lsrk').read_text().split('fn cl_anatomy_test_reach')[0]
    body='const CL_NONE: u32=4294967295\n'+prefix+tests[tests.index('fn cl_anatomy_test_membership('):]
    (dest/'tail.lsrk').write_text(body)
    return dest


def hashes(dest):
    files=[dest/name for name in ['membership.lsrk','component_names.lsrk','component_name_ops.lsrk',
                                  'text.lsrk','types.lsrk','tail.lsrk']]
    files.extend([here/'naming_mutations.py',here/'membership_test.lsrk'])
    return dict(pin=os.environ['K_PIN'],files={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in files})


if __name__=='__main__':
    dest=prepare()
    command=('if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
             'cat membership.lsrk tail.lsrk > test.lsrk && "$LASER" test test.lsrk --native-timeout-ms 3600000')
    result=work/'membership.tsv'
    subprocess.run(['kmutate',dest/'membership.lsrk','--root',dest,'--run',command,
                    '--max','40','--jobs','2','--timeout','3600','--out',result],check=True)
    (work/'membership-hashes.json').write_text(json.dumps(hashes(dest),indent=2)+'\n')
