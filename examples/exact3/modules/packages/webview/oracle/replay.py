"""Fast native replay for kmutate's temporary source copy."""
from pathlib import Path
import os, re, subprocess
files = Path('oracle/order').read_text().splitlines()
body = '\n'.join(Path(f).read_text().expandtabs(2) for f in files)
tests = Path('oracle/vectors.txt').read_text()+'\n'+Path('oracle/private.lsrk').read_text().expandtabs(2)
entries = re.findall('pub fn (test_wv_\\w+)',tests)
assert entries
checks = '\n'.join(f'  if not {name}(): return {i+1}' for i,name in enumerate(entries))
Path('replay.lsrk').write_text(f'{body}\n{tests}\n@export_abi\npub fn wv_check() -> u32:\n  facets fuel\n{checks}\n  return 0\n')
subprocess.run([os.environ['LASER'],'build','replay.lsrk','--dev','--lean','--emit-abi','.','--static-lib','libreplay.a'],stdout=subprocess.DEVNULL,check=True)
Path('main.c').write_text('''#include "replay.h"
int main(void) { unsigned n=1; return laser_wv_check(&n)!=0 || n!=0; }
''')
subprocess.run(['clang','-ffp-contract=off','main.c','libreplay.a','-lm','-o','runner'],check=True)
subprocess.run(['./runner'],check=True,timeout=8)
