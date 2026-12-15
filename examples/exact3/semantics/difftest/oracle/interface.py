"""Check the frozen K surface and counts against local sources only."""
import csv
from pathlib import Path
import re

def interface():
    entries = ['module\tname\tdeclaration']
    for path in sorted(Path('shared').glob('*.lsrk')):
        if path.stem.endswith('_tests'):
            continue
        source = path.read_text()
        for match in re.finditer(r'^pub (record|fn) (\w+)(.*)$',source,re.M):
            kind,name,signature=match.groups()
            if kind=='record':
                fields=[]
                for line in source[match.end()+1:].splitlines():
                    if not line.startswith('\t'):
                        break
                    fields.append(line.strip())
                assert fields
                signature='record('+', '.join(fields)+')'
            else:
                signature='fn'+signature.rstrip(':')
            entries.append('\t'.join([path.name,name,signature]))
    return '\n'.join(entries)+'\n'

def verify():
    assert interface()==Path('shared/interface.tsv').read_text(), 'published declaration changed'
    with open('aggregate.csv') as file:
        sizes={r['rust_path']:int(r['rust_lines']) for r in csv.DictReader(file)}
    with open('SEAMS.tsv') as file:
        entries=csv.DictReader(file,delimiter='\t')
        assert entries.fieldnames==['seam','kind','rows waiting','lines waiting','state']
        rows=list(entries)
    assert rows==sorted(rows,key=lambda r:(-int(r['lines waiting']),r['seam']))
    assert len({r['seam'] for r in rows})==len(rows)
    for r in rows:
        paths=r['rows waiting'].split(',')
        assert len(paths)==len(set(paths))
        assert sum(sizes[p] for p in paths)==int(r['lines waiting']),r['seam']
        assert r['kind'] in {'storage','payload','map','object','callback'}
        assert r['state'] in {'open','published','adopted'}
    return len(rows)
