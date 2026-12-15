"""Stage the shared dependency only once, normalizing leading indentation."""
from pathlib import Path

base = ['fields', 'text', 'number', 'radix', 'pull', 'json', 'ignore', 'digest']
sources = ['json_view', 'surface', 'publication', 'reach', 'scan']

def source(root):
    paths = [root / 'vendor/base' / (n+'.lsrk') for n in base]
    paths += [root / (n+'.lsrk') for n in sources]
    lines = []
    for path in paths:
        for line in path.read_text().splitlines():
            if line.startswith('from '):
                continue
            body = line.lstrip(' ')
            depth = (len(line) - len(body)) // 2
            lines.append('\t'*depth + body.replace('pub record ', 'record '))
        lines.append('')
    return '\n'.join(lines)

if __name__ == '__main__':
    print(source(Path.cwd()))
