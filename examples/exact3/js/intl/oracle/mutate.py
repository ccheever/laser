"""Test the current working copy only, with committed oracle outputs."""
from pathlib import Path
import os
import subprocess
import sys

FILES = 'vendor/base/text vendor/base/fields vendor/base/number vendor/base/codec blob fallback load catalogue plural list number relative locale compact currency validate cache session zone case calendar_data calendars date vendor/chrono_tz local'

def combine(files):
    # The standalone builder takes one file. Inline the imported records
    # from the snapshot exactly once, removing only the import declaration.
    data = ''.join(Path(name+'.lsrk').read_text() for name in files.split())
    return data.replace('from "fields.lsrk" import base_Decimal, base_Width\n', '')

def source():
    code = combine(FILES)
    for path in ['oracle/vectors.txt', 'oracle/pack/vectors.txt', 'oracle/boundaries.lsrk']:
        code += '\n' + Path(path).read_text()
    return code

if __name__ == '__main__':
    code = source()
    if sys.argv[1:] == ['--vendor']:
        code += '\n' + Path('oracle/vendor-tests.lsrk').read_text()
    if sys.argv[1:] == ['--compact']:
        code += '\n' + Path('oracle/compact-tests.lsrk').read_text()
    result = subprocess.run([os.environ['INTL_PILOT']], input=code, text=True)
    sys.exit(result.returncode)
