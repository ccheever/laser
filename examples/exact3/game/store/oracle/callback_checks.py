"""Replay this provider alone. Run the Wasm vectors before the native builds."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

client = Path('shared/groups/callbacks_test.lsrk')


def fast():
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as folder:
        module = Path(folder)/'callbacks.wasm'
        subprocess.run([os.environ['LASER'], 'build', client, '--target=wasm32',
                        '--release', '--lean', '-o', module], check=True)
        count = int(subprocess.check_output(['node', 'oracle/wasm.js', module]))
        assert count == client.read_text().count('pub fn test_gs_') > 0


if __name__ == '__main__':
    fast()
    if sys.argv[1:] != ['--fast']:
        from mutation import exercise
        exercise(client)
