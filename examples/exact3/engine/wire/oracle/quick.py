"""Run all test exports on the native dev build of a copy for kmutate."""
import os,re,subprocess,sys,tempfile
from pathlib import Path
files=Path(sys.argv[1] if len(sys.argv)>1 else "oracle/sources").read_text().split()
src='\n'.join(Path(p).read_text() for p in files)
src=re.sub(r'^from .+$','',src,flags=re.M)
with tempfile.TemporaryDirectory() as tmp:
    f=Path(tmp)/'suite.lsrk'
    f.write_text(src)
    subprocess.run([os.environ['LASER'],'build',f.name,'--dev','--lean','--target=native64','--emit-abi','.'],cwd=tmp,check=True,stdout=subprocess.DEVNULL)
    c=f.with_suffix('.c')
    tests=re.findall(r'^uint32_t (laser_test_\w+)\(bool \*out_ret\) \{',c.read_text(),re.M)
    assert tests and len(tests)==len(re.findall(r'^pub fn test_',src,re.M))
    with c.open('a') as out:
        out.write('\n#include <stdio.h>\nint main(void){bool b;int errors=0;\n')
        for test in tests:
            out.write(f'if({test}(&b)||!b){{puts("{test}"); errors++;}}\n')
        out.write('return errors!=0;}\n')
    subprocess.run(['clang','-O0','-ffp-contract=off',c.name,'-o','replay','-lm'],cwd=tmp,check=True)
    sys.exit(subprocess.run(['./replay'],cwd=tmp).returncode)
