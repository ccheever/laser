"""Stop at the first differing K answer. No Rust oracle runs in this driver."""
import hashlib
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from replay import source, replay


OPS = {
    "timers": {"frame", "init", "due", "reschedule", "step", "key", "beat"},
    "live_time": {"stage"},
    "format": {"format"},
}


def regressions():
    return "".join(p.read_text() for p in sorted(Path("oracle/regressions").glob("*.lsrk")))


def suite(data):
    return Path('oracle/audit.lsrk').read_text() + Path('oracle/expect.lsrk').read_text() + Path('oracle/private.lsrk').read_text() + replay(data) + regressions()


def examples(data, module):
    if module:
        return Path("oracle/expect.lsrk").read_text() + replay(data, OPS[module])
    return suite(data) + Path("oracle/loans.lsrk").read_text() + Path("oracle/guards.lsrk").read_text()


def execute(impl, tests):
    names = re.findall(r"^pub fn (test_cp_clocks_\w+)\(", tests, re.M)
    assert 0 < len(names) < 125
    with tempfile.TemporaryDirectory() as dest:
        file = Path(dest)/'mutant.lsrk'
        file.write_text(impl+tests)
        driver = '#include <stdbool.h>\n#include <stdint.h>\n'
        driver += ''.join(f'extern uint32_t laser_{n}(bool*);\n' for n in names)
        driver += 'int main(void){bool value;\n'
        driver += ''.join(f'value=false; if(laser_{n}(&value)||!value) return {i+1};\n' for i,n in enumerate(names))
        (Path(dest)/'verify.c').write_text(driver+'return 0;}\n')
        subprocess.run([os.environ['LASER'],'build',file.name,'--lean','--dev','--emit-abi','abi','--static-lib','abi/libmutant.a'],cwd=dest,check=True,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,timeout=300)
        subprocess.run(['cc','-ffp-contract=off','verify.c','abi/libmutant.a','-lm','-o','verify'],cwd=dest,check=True,timeout=60)
        status=subprocess.call(['./verify'],cwd=dest,timeout=10)
        if not 0 <= status <= len(names):
            raise RuntimeError(f"invalid driver exit {status}")
        return names, status


if __name__ == "__main__":
    module=sys.argv[1] if sys.argv[1:] else None
    directory=os.environ.get("CP_MUTATION_LOG")
    if directory and module:
        digest=hashlib.sha256(Path(module+".lsrk").read_bytes()).hexdigest()
        (Path(directory)/digest).touch()
    try:
        _,status=execute(source(),examples(Path("oracle/vectors.tsv").read_text(),module))
    except subprocess.CalledProcessError as error:
        # kmutate may replace the '<' in the '..<' range token. Count
        # only this exact syntax rejection separately from test failures.
        msg=(error.stderr or b"").decode(errors="replace")
        if directory and module and "expected exclusive upper bound '..<'" in msg and "..<=" in Path(module+".lsrk").read_text():
            (Path(directory)/digest).write_text("invalid range")
            sys.exit(125)
        print(msg, file=sys.stderr)
        if directory:
            (Path(directory)/"driver-error").touch()
        raise
    except Exception:
        if directory:
            (Path(directory)/"driver-error").touch()
        raise
    sys.exit(status)
