"""kmutate --run 'python3 -B oracle/replay.py' from a copy of this crate."""
import os
from pathlib import Path
import subprocess
import tempfile
from join import join
from private import private

def replay():
    src = join()
    with tempfile.TemporaryDirectory(dir=os.environ['LASER_CACHE_DIR']) as temp:
        work = Path(temp)
        (work/'ca.lsrk').write_text(src)
        subprocess.run([os.environ['LASER'], 'build', 'ca.lsrk', '--lean',
                        '--target=wasm32', '--wasm-export', 'laser_ca_run',
                        '-o', 'ca.wasm'], check=True, cwd=work)
        result = compare(work/'ca.wasm', 0)
        if result:
            return result
        subprocess.run(['node','oracle/bounds.js','0',work/'ca.wasm','oracle/vectors'],check=True)
        (work/'private.lsrk').write_text(src+private())
        return subprocess.call([os.environ['LASER'], 'test', 'private.lsrk',
                                '--target=native64'], cwd=work)

def compare(module, fault):
    result = subprocess.run(['node', 'oracle/wasm.js', str(fault),
                             str(module), 'oracle/vectors'],
                            timeout=int(os.environ.get('CA_TIMEOUT','30')))
    return result.returncode

if __name__ == '__main__':
    raise SystemExit(replay())
