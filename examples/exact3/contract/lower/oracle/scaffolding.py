"""Count tracked harness and adapter sources, independently of coverage."""
from collections import Counter
from pathlib import Path
import subprocess


root = Path(__file__).resolve().parents[1]
languages = {'.rs': 'Rust', '.inc': 'Rust', '.py': 'Python', '.lsrk': 'K',
             '.js': 'JavaScript', '.sh': 'Shell', '.c': 'C'}
columns = list(dict.fromkeys(languages.values()))


def inventory():
    files = subprocess.check_output(['git', 'ls-files', '-z', '--', '.'], cwd=root)
    rows = {label: Counter() for label in ('Lead harness', 'Lead adapter',
                                          'Group harnesses', 'Group adapters',
                                          'Shared K tests')}
    for name in files.decode().split('\0'):
        path = Path(name)
        if 'vendor' in path.parts or path.suffix not in languages:
            continue
        if path.match('shared/*_test.lsrk') and len(path.parts) == 2:
            label = 'Shared K tests'
        elif 'oracle' in path.parts or path.name == 'check.sh':
            group = path.parts[0] != 'oracle' and len(path.parts) > 1
            if 'adapter' in path.parts:
                label = 'Group adapters' if group else 'Lead adapter'
            else:
                label = 'Group harnesses' if group else 'Lead harness'
        else:
            continue
        data = (root/path).read_bytes()
        rows[label][languages[path.suffix]] += data.count(b'\n') + int(bool(data) and not data.endswith(b'\n'))
    rows['Total'] = sum(rows.values(), Counter())
    return rows


if __name__ == '__main__':
    print('| Scope | ' + ' | '.join(columns) + ' |')
    print('|---|' + '---:|' * len(columns))
    for label, totals in inventory().items():
        print(f'| {label} | ' + ' | '.join(f'{totals[key]:,}' for key in columns) + ' |')
