"""Test the current working copy only, with committed oracle outputs."""
from pathlib import Path
import os
import subprocess
import sys

FILES = 'vendor/base/text vendor/base/number vendor/base/codec blob fallback load catalogue plural list number relative locale compact currency validate cache session zone case calendar_data calendars date vendor/chrono_tz local'

def source():
    code = ''.join(Path(name+'.lsrk').read_text() for name in FILES.split())
    for path in ['oracle/vectors.txt', 'oracle/pack/vectors.txt', 'oracle/boundaries.lsrk']:
        if Path(path).exists():
            code += '\n' + Path(path).read_text()
    return code

if __name__ == '__main__':
    result = subprocess.run([os.environ['INTL_PILOT']], input=source(), text=True)
    sys.exit(result.returncode)
