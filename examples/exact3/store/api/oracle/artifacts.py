"""Use the rlibs Cargo actually emitted for the isolated reference build."""
import json
from pathlib import Path
import sys

manifest, *args = sys.argv[1:]
libs = {}
for line in Path(manifest).read_text().splitlines():
    msg = json.loads(line)
    if msg['reason'] == 'compiler-artifact':
        for path in msg['filenames']:
            if path.endswith('.rlib'):
                libs[msg['target']['name']] = Path(path)
for name in ('exact_store_api', 'exact_store_files', 'exact_store_memory', 'exact_game_durable'):
    path = libs[name]
    assert path.is_file()
    print('-L')
    print('dependency=' + str(path.parent))
    print('--extern')
    print(name + '=' + str(path))
