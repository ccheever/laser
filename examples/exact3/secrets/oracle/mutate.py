"""Run committed differential vectors inside kmutate's isolated working copy."""
from pathlib import Path
import os
import re
import subprocess
import sys
import tempfile

groups = {
    'lib': ['vendor/grants/text', 'types', 'lib', 'memory', 'oracle/names_vectors',
            'oracle/memory_cases', 'oracle/memory_vectors'],
    'memory': ['vendor/grants/text', 'types', 'lib', 'memory',
               'oracle/memory_cases', 'oracle/memory_vectors'],
    'error': ['vendor/grants/text', 'lib', 'error', 'oracle/errors_cases', 'oracle/errors_vectors'],
    'android': ['vendor/grants/text', 'lib', 'android', 'oracle/android_cases', 'oracle/android_vectors'],
    'desktop': ['vendor/grants/text', 'lib', 'vendor/grants/sha256', 'desktop',
                'oracle/desktop_vectors', 'oracle/desktop_cases'],
    'files': ['vendor/grants/text', 'lib', 'vendor/grants/sha256', 'vendor/grants/codec',
              'file', 'directory', 'oauth', 'host', 'oracle/host_cases', 'oracle/files_vectors', 'oracle/files_cases'],
    'slot': ['vendor/grants/text', 'lib', 'vendor/grants/sha256', 'desktop',
             'vendor/grants/codec', 'oauth', 'vendor/base/radix', 'vendor/base/ignore', 'fields', 'slot', 'journal', 'oracle/slot_cases', 'oracle/slot_vectors'],
}
parts = groups[sys.argv[1]]
with tempfile.TemporaryDirectory() as tmp:
    src = Path(tmp)/'replay.lsrk'
    src.write_text(re.sub(r'^from [^\n]+\n','', '\n'.join(Path(name+'.lsrk').read_text() for name in parts),flags=re.M))
    sys.exit(subprocess.call([os.environ['LASER'], 'test', str(src)]))
