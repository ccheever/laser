from pathlib import Path
import shutil

import csv
from collections import defaultdict

def groups(root):
    with (root/'GROUPS.tsv').open() as f:
        return list(csv.DictReader(f,delimiter='\t'))

def plan(root,selected=None):
    sources={}
    for row in groups(root):
        if selected is not None and row['group'] not in selected: continue
        directory=root/row['group']
        if not directory.is_dir(): continue
        order=directory/'join.order'
        if not order.is_file(): order=directory/'order'
        if not order.is_file():
            raise ValueError(f"{directory.name} has no order or join.order")
        stems=[t for line in order.read_text().splitlines() for t in line.partition('#')[0].split()]
        files=[]
        for stem in stems:
            file=directory/(stem if stem.endswith('.lsrk') else stem+'.lsrk')
            if not file.is_file() or directory.resolve() not in file.resolve().parents:
                raise ValueError('missing group source '+str(file))
            if file.name=='types.lsrk':
                if file.read_bytes()!=(root/'types.lsrk').read_bytes():
                    raise ValueError(f"{directory.name} has a different types.lsrk")
                continue
            if file in files:
                raise ValueError('duplicate group source '+str(file))
            files.append(file)
        sources[directory.name]=files
    return sources

def assemble(root, work, selected=None):
    imports, bodies = defaultdict(list), []
    shutil.copyfile(root/'types.lsrk',work/'types.lsrk')
    for f in (root/'vendor/base').glob('*.lsrk'):
        shutil.copyfile(f,work/f.name)
    api = 'types json writer names schema unicode update android_sdk core release cohort toolchain'.split()
    policy = [(root/'vendor/api'/(f+'.lsrk')).read_text() for f in api]
    policy.append((root/'payload/policy.lsrk').read_text())
    (work/'policy.lsrk').write_text('\n'.join(policy))
    for group,files in plan(root,selected).items():
        for f in files:
            for line in f.read_text().splitlines():
                if line.startswith('from "'):
                    name=line.split('"')[1]
                    if name!='policy.lsrk' and name!='types.lsrk' and not (root/'vendor/base'/name).is_file():
                        raise ValueError(f"{group} must stage the dependency {name} in its join.order")
                    for symbol in line.split(' import ')[1].split(','):
                        if symbol.strip() not in imports[name]:imports[name].append(symbol.strip())
                else:
                    bodies.append(line)
            bodies.append('')
    prefix=[f'from "{name}" import '+', '.join(syms) for name,syms in imports.items()]
    src = '\n'.join(prefix + bodies)
    (work/'xtc.lsrk').write_text(src)
    return src

def fixtures(tree, work):
    tests = (tree/'toolchain/src/payload_tests.rs').read_text()
    start = tests.index('fn build_elf64(')
    end = tests.index('#[test]', start)
    pe = tests[tests.index("    let mut pe ="):tests.index("    for (component, entry)")]
    (work/'fixtures.rs').write_text(tests[start:end]+'fn images() -> ([u8; 1024],[u8; 1024]) {\n'+pe+'    (pe,dll)\n}\n')
