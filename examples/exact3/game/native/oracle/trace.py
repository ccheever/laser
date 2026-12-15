"""Keep named threads separate from anonymous worker and process calls."""
from pathlib import Path

def save(paths):
    from guide import exercise
    paths.append(exercise(paths[0].parent))
    rows=[]
    for directory in paths:
        entries={}
        for probe in sorted(directory.glob('gn_*')):
            for name in set(probe.read_text().splitlines()):
                entries.setdefault(name,[]).append(probe.name)
        for name in sorted(entries):
            rows.append('\t'.join([directory.name,name,' '.join(entries[name])]))
    Path('oracle/cases.tsv').write_text('package\tthread\tentered\n'+'\n'.join(rows)+'\n')
    return len(rows)
