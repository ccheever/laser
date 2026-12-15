"""Re-run the committed examples for one kmutate fault in isolation."""
import os
from pathlib import Path
import subprocess
import sys
import re
import tempfile
from replay import source, replay


def suite(data):
    return Path('oracle/audit.lsrk').read_text() + Path('oracle/expect.lsrk').read_text() + Path('oracle/private.lsrk').read_text() + replay(data)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as dest:
        file = Path(dest)/'mutant.lsrk'
        tests = suite(Path("oracle/vectors.tsv").read_text())
        tests += Path("oracle/loans.lsrk").read_text()+Path("oracle/guards.lsrk").read_text()
        file.write_text(source()+tests)
        names = re.findall(r"^pub fn (test_cp_clocks_\w+)\(", tests, re.M)
        assert names
        driver = '#include <stdbool.h>\n#include <stdint.h>\n'
        driver += ''.join(f'extern uint32_t laser_{n}(bool*);\n' for n in names)
        driver += 'int main(void){bool value;\n'
        driver += ''.join(f'value=false; if(laser_{n}(&value)||!value) return {i+1};\n' for i,n in enumerate(names))
        (Path(dest)/'verify.c').write_text(driver+'return 0;}\n')
        subprocess.run([os.environ['LASER'],'build',file.name,'--lean','--dev','--emit-abi','abi','--static-lib','abi/libmutant.a'],cwd=dest,check=True,stdout=subprocess.DEVNULL)
        subprocess.run(['cc','-ffp-contract=off','verify.c','abi/libmutant.a','-lm','-o','verify'],cwd=dest,check=True)
        sys.exit(subprocess.call(['./verify'],cwd=dest,timeout=5))
