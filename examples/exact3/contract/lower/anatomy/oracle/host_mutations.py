"""Sweep only the slot host projection against the original Rust chain rows."""
import hashlib, json, os, shutil, subprocess
from check import work, src, here, replay, host_tests
from assembly import root, stage_hosts


def prepare():
    dest=work/'host-sweep'
    dest.mkdir(exist_ok=True)
    for path in (src/'slot_hosts.lsrk',root/'shared/views.lsrk',root/'shared/host_rows.lsrk'):
        shutil.copyfile(path,dest/path.name)
    stage_hosts(dest)
    raw='\n'.join(line for line in (here/'vectors.tsv').read_text().splitlines()
                  if line.startswith('hosts\t'))
    tests=replay(raw)
    prefix=(src/'view.lsrk').read_text().split('// Resolve one ID')[0]
    (dest/'forest.lsrk').write_text(prefix.split('\n',1)[0].replace(', cl_view_next','')+'\n')
    body='const CL_NONE: u32=4294967295\n'+prefix.split('\n',1)[1]
    body+=(root/'graphics/tags.lsrk').read_text()+'\n'
    body+=(here/'replay.lsrk').read_text().split('fn cl_anatomy_test_reach')[0]
    body+=host_tests()+tests[tests.index('pub fn test_cl_anatomy_hosts_0('):]
    (dest/'tail.lsrk').write_text(body)
    return dest


def hashes(dest):
    files=[dest/name for name in ['slot_hosts.lsrk','views.lsrk','host_rows.lsrk',
                                  'host_ops.lsrk','forest.lsrk','tail.lsrk']]
    files.extend([here/'host_mutations.py',here/'hosts_test.lsrk'])
    return dict(pin=os.environ['K_PIN'],files={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in files})


if __name__=='__main__':
    dest=prepare()
    command=('if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
             'cat forest.lsrk slot_hosts.lsrk tail.lsrk > test.lsrk && "$LASER" test test.lsrk --native-timeout-ms 3600000')
    result=work/'hosts.tsv'
    subprocess.run(['kmutate',dest/'slot_hosts.lsrk','--root',dest,'--run',command,
                    '--max','40','--jobs','2','--timeout','3600','--out',result],check=True)
    (work/'hosts-hashes.json').write_text(json.dumps(hashes(dest),indent=2)+'\n')
