"""Keep named threads separate from anonymous worker and process calls."""
from results import evidence, cases as cases_file, output
from pathlib import Path

def save(paths):
    rows=[]
    for directory in paths:
        entries={}
        for probe in sorted(directory.glob('gn_*')):
            for name in set(probe.read_text().splitlines()):
                entries.setdefault(name,[]).append(probe.name)
        for name in sorted(entries):
            rows.append('\t'.join([directory.name,name,' '.join(entries[name])]))
    cases_file.write_text('package\tthread\tentered\n'+'\n'.join(rows)+'\n')
    return len(rows)
