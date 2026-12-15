"""Report public K entries in the groups that own the needed interfaces."""
from pathlib import Path
import re

owners = {
    'icons': '../driver', 'gen': '../forma_params', 'css': '../session',
    'import': '../../../forma/dtcg', 'export': '../../../forma/export',
    'motion': '../forma_params',
}
for name, folder in owners.items():
    probe=Path('repro')/(name+'.lsrk')
    entry=probe.read_text().strip().split()[-1]
    root=Path(folder)
    assert root.is_dir()
    candidates=[str(path) for path in root.glob('*.lsrk')
                if re.search(r'(?m)^pub fn '+re.escape(entry)+r'\(', path.read_text())]
    print(name, entry, ', '.join(candidates) if candidates else 'unavailable')
