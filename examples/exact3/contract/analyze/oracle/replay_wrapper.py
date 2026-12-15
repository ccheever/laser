"""Exercise mutations of the public module through an importing K consumer."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

root = Path(__file__).resolve().parent.parent
with tempfile.TemporaryDirectory(dir=os.environ['LASER_CACHE_DIR']) as tmp:
    subprocess.run(['python3', '-B', root/'shared/vendor.py', tmp], check=True)
    shutil.copy(root/'oracle/consumer.lsrk', tmp)
    subprocess.run([os.environ['LASER'], 'build', 'consumer.lsrk', '--lean',
                    '--target=wasm32', '--wasm-export', 'laser_consume',
                    '--wasm-export', 'laser_compact_fixture', '-o', 'wrapper.wasm'],
                   cwd=tmp, check=True)
    subprocess.run(['node', root/'oracle/consumer.js', root/'oracle/vectors'],
                   cwd=tmp, check=True, timeout=15)
