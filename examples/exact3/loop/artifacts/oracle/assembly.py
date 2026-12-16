from pathlib import Path

def assemble(changed=None, source=None):
    imports, body = [], []
    for name in Path('order').read_text().splitlines():
        f=Path(name)
        for line in (source if changed==f else f.read_text()).splitlines():
            (imports if line.startswith('from "') else body).append(line)
    return '\n'.join(imports+body)+'\n'
