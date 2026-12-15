"""Stage the shared dependency only once, normalizing leading indentation."""
from pathlib import Path

base = ['fields', 'text', 'number', 'radix', 'pull', 'json', 'ignore', 'digest']
sources = ['json_view', 'surface', 'publication', 'reach', 'scan']

def source(root):
    paths = [root / 'vendor/base' / (n+'.lsrk') for n in base]
    paths += [root / 'vendor/analysis' / (n+'.lsrk') for n in
              ['types','common','plan','canvas_performance','surface_record']]
    paths += [root / (n+'.lsrk') for n in sources]
    lines = []
    for path in paths:
        content=path.read_text()
        if path.name=='surface_record.lsrk':
            # Only the private name projection is needed by the CLI.
            content=content[content.index('fn pa_surface_name('):content.index('// Each frame')]
        for line in content.splitlines():
            if line.startswith('from '):
                continue
            body = line.lstrip(' ')
            depth = (len(line) - len(body)) // 2
            lines.append('\t'*depth + body.replace('pub record ', 'record '))
        lines.append('')
    return '\n'.join(lines)

if __name__ == '__main__':
    print(source(Path.cwd()))
