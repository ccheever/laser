"""Stage the lower operations used by CLI consumers, from production sources."""
import argparse
import re
import runpy
import shutil
from pathlib import Path
from join import import_records, joined, library


def reachable(text, roots):
    # Keep whole declarations, including their attributes. This is a
    # source selection only. The crate join also builds the full bodies.
    starts=list(re.finditer(r'^(?:@[^\n]*\n)*(?:pub )?(?:fn|const|record|sum|owner) (\w+)',text,re.M))
    parts={}
    for i,m in enumerate(starts):
        end=starts[i+1].start() if i+1<len(starts) else len(text)
        assert m[1] not in parts,m[1]
        parts[m[1]]=text[m.start():end]
    assert set(roots)<=parts.keys(),set(roots)-parts.keys()
    todo=list(roots)
    keep=set()
    while todo:
        key=todo.pop()
        if key in keep:
            continue
        keep.add(key)
        code=re.sub(r'"(?:[^"\\]|\\.)*"|//[^\n]*','',parts[key])
        todo.extend(set(re.findall(r'\b\w+\b',code))&parts.keys()-keep)
    headers=text[:starts[0].start()]
    body=''.join(body for k,body in parts.items() if k in keep)
    code=re.sub(r'"(?:[^"\\]|\\.)*"|//[^\n]*', '', body)
    live=set(re.findall(r'\bCl\w+',code))
    imports=''.join(line for line in headers.splitlines(True) if line.startswith('from ') and line.split()[-1] in live)
    return imports+body


def stage_cli(src,work):
    # Private helpers in each vendor module share one namespace. Use
    # the dependency versions already selected by the producing group.
    for service,groups in (('plan',('tags','transforms','expressions')),
                           ('rows',('tags','design_rows')),('params',())):
        path=src/'shared'/f'cli_{service}.lsrk'
        if not path.exists():
            continue
        target='lower_ops.lsrk' if service=='plan' else service+'_ops.lsrk'
        roots=set()
        for line in path.read_text().splitlines():
            if line.startswith(f'from "{target}" import '):
                roots.update(n.strip() for n in line.split(' import ')[1].split(','))
        assert roots
        if service=='params':
            text=runpy.run_path(str(src/'params/oracle/join.py'))['library']()
        else:
            text=library(extra=('number','table'),syntax=True)+'\n'
            if service=='rows':
                text+=runpy.run_path(str(src/'design_rows/oracle/deps.py'))['deps']()+'\n'
            for name in groups:
                group=src/name
                for line in (group/'sources.txt').read_text().splitlines():
                    rel=line.partition('#')[0].strip()
                    if rel:
                        text+=joined(group/rel).expandtabs(2)+'\n'
        if service=='plan':
            # Consumers also need the named operations that implement
            # individual requests and turn the delete recipe into edits.
            roots.update(re.findall(r'^pub fn (cl_(?:chrome_|a11y_merge_|lower_chrome|lower_a11y_merge|swipe_rows_)\w*)\(',text,re.M))
        (work/target).write_text(reachable(import_records(text),roots))


if __name__=='__main__':
    from join import src
    parser=argparse.ArgumentParser(description='Write the K siblings for contract/cli to a new directory.')
    parser.add_argument('destination',type=Path)
    work=parser.parse_args().destination
    work.mkdir(parents=True)
    for path in [src/'types.lsrk',src/'vendor/base/table.lsrk',*sorted((src/'shared').glob('cli_*.lsrk'))]:
        if not path.stem.endswith('_test'):
            shutil.copyfile(path,work/path.name)
    stage_cli(src,work)
