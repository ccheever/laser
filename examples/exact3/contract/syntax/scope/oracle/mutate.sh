#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${KMUTATE_ROOT:-} ]]; then
  if [[ ! -x trial ]]; then
    cat "$SC_BASE" $(cat sources.txt) "$SC_REPLAY" >trial.lsrk
    "$LASER" build trial.lsrk --dev --lean --force-all-checks --emit-abi abi --static-lib libtrial.a >build.log
    cc -ffp-contract=off main.c libtrial.a -lm -o trial
  fi
  if [[ $1 == fast ]]; then
    python3 -c 'import subprocess,sys; sys.exit(subprocess.run(["./trial","fast"],timeout=10).returncode)'
    exit
  fi
  python3 -c 'import subprocess,sys; sys.exit(subprocess.run(["./trial"],timeout=10).returncode)'
  opts=(-lm -lpthread -ldl)
  if [[ $(uname -s) == Darwin ]]; then opts+=(-liconv -framework Security -framework CoreFoundation); fi
  cc -ffp-contract=off probe.c "$SC_RUN/libprobe.a" libtrial.a "${opts[@]}" -o probe
  python3 -c 'import subprocess;subprocess.run(["./probe"],stdout=open("actual","wb"),timeout=10,check=True)'
  cmp actual "$SC_RUN/ref.txt"
  exit
fi
cd "$(dirname "$0")/.."
run=$1
shift
export SC_RUN="$run" SC_BASE="$run/prelude" SC_REPLAY="$run/replay"
export TMPDIR="$run"
mkdir -p "$run/src/oracle"
cp *.lsrk sources.txt "$run/src/"
cp oracle/mutate.sh "$run/src/oracle/"
python3 -B - <<'PY'
from pathlib import Path
import sys,os,re
sys.path.insert(0,'oracle')
from join import join
from replay import tests,edges
Path(os.environ['SC_BASE']).write_text(join().split(Path("common.lsrk").read_text())[0])
text=''.join(tests())+''.join(edges())
Path(os.environ['SC_REPLAY']).write_text(text.replace('pub fn test_cs_','@export_abi\npub fn test_cs_'))
modes=[int(line.split()[0]) for line in Path('oracle/vectors.txt').read_text().splitlines()]
run=Path(os.environ['SC_RUN'])
for file in Path('sources.txt').read_text().splitlines():
    lines=['#include "abi/trial.h"','int main(int argc, char **argv){ bool answer = false;']
    for name in re.findall(r'pub fn (test_cs_\w+)\(\)',text):
        fast=False
        if '_doc_' in name:
            mode=modes[int(name.split('_')[-1])]
            fast=file.split('.')[0] in (('summary','agenda','common'),('summary','agenda','common'),('scope','animation','names','agenda','common'),('clock','common'),('notfound','common'))[mode]
        elif '_role_' in name or name.endswith('invalid_utf8'):fast=file.split('.')[0] in ('motion','slots')
        elif '_clock_' in name: fast=file=='clock.lsrk'
        else:
            group=name.split('_')[2]
            if group=='nf':group='notfound'
            fast=file==group+'.lsrk' or file=='common.lsrk'
            if group=='scope':fast=file.split('.')[0] in ('common','scope','summary','agenda','animation','names','slots')
        lines.append(('' if fast else 'if(argc==1) ')+f'if (laser_{name}(&answer) || !answer) return 1;')
    assert len(lines)>2
    (run/(file+'.c')).write_text('\n'.join(lines+['return 0; }']))
PY
cd "$run/src"
echo 'extern void scope_probe(void); int main(void){scope_probe();return 0;}' >probe.c
for file in "$@"; do
  cp "$run/$file.c" main.c
  kmutate "$file" --root . --fast 'bash oracle/mutate.sh fast' --run 'bash oracle/mutate.sh full' --max 40 --jobs 2 --out "$run/$file.tsv" || test -s "$run/$file.tsv"
done
