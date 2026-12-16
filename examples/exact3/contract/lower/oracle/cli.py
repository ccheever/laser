"""Stage the lower operations used by CLI consumers, from production sources."""
import argparse
import hashlib
import os
import subprocess
import re
import runpy
import shutil
from pathlib import Path
from parity_report import parity_report
from join import import_records, joined, library


def declarations(text):
    # Keep whole declarations, including their attributes. This is a
    # source selection only. The crate join also builds the full bodies.
    starts=list(re.finditer(r'^(?:@[^\n]*\n)*(?:pub )?(?:fn|const|record|sum|owner) (\w+)',text,re.M))
    parts={}
    for i,m in enumerate(starts):
        end=starts[i+1].start() if i+1<len(starts) else len(text)
        assert m[1] not in parts,m[1]
        parts[m[1]]=text[m.start():end]
    return text[:starts[0].start()],parts


def reachable(text, roots):
    headers,parts=declarations(text)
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
    body=''.join(body for k,body in parts.items() if k in keep)
    code=re.sub(r'"(?:[^"\\]|\\.)*"|//[^\n]*', '', body)
    live=set(re.findall(r'\bCl\w+',code))
    imports=''.join(line for line in headers.splitlines(True) if line.startswith('from ') and line.split()[-1] in live)
    return imports+body


def normalized(body):
    return re.sub(r'^ *//[^\n]*', '', re.sub(r'^pub ', '', body, flags=re.M), flags=re.M).strip()


def plan_imports(module, text, records):
    header,parts=declarations(text)
    common=parts.keys() & records.keys()
    for key in common:
        if normalized(parts[key])!=normalized(records[key]):
            raise ValueError(f'{module} differs from Plan record {key}')
    body=''.join(v for k,v in parts.items() if k not in common)
    used=set(re.findall(r'\bPlan\w+',body))
    imports=''.join(f'from "records.lsrk" import {k}\n' for k in sorted(common & used))
    return imports,header,body


def stage_cli(src,work):
    # Private helpers in each vendor module share one namespace. Use
    # the dependency versions already selected by the producing group.
    fields=src/'vendor/base/fields.lsrk'
    shutil.copyfile(fields,work/fields.name)
    shutil.copyfile(src/'vendor/contract/syntax/shared/document.lsrk',work/'document.lsrk')
    shutil.copyfile(src/'vendor/contract/types/shared/checked.lsrk',work/'checked.lsrk')
    for key in ('builder','records','tables','rows'):
        name=key+'.lsrk'
        shutil.copyfile(src/'vendor/plan/shared'/name,work/name)
    records=declarations((work/'records.lsrk').read_text().expandtabs(2))[1]
    base=joined(fields).expandtabs(2)
    # Phases 38 and 40 consume the same group operations as the flat join.
    effects=library(extra=('number','table','pull','json'))+'\n'+joined(src/'sources/module_sources.lsrk')
    (work/'effects_ops.lsrk').write_text(sibling_ops(effects,base,{'cl_mark_compiled_effects'}))
    for service,groups in (('plan',('tags','transforms','expressions')),
                           ('rows',('tags','design_rows')),('sites',('sites',)),('params',())):
        target='lower_ops.lsrk' if service=='plan' else service+'_ops.lsrk'
        roots=set()
        for path in (src/'shared').glob('cli_*.lsrk'):
            if path.stem.endswith('_test'):
                continue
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
                    # design_rows already supplies CL_TAGS_BAD from validation.
                    # The CLI consumes the tags row lookup, not the validator.
                    if service=='rows' and name=='tags' and rel=='validation.lsrk':
                        continue
                    if rel:
                        text+=joined(group/rel).expandtabs(2)+'\n'
        if service=='sites':
            roots.update(('cl_selection_program','cl_selection_step','cl_selection_guard',
                          'cl_selection_choose','cl_selection_row','cl_selection_unwritten'))
        if service=='plan':
            # Consumers also need the named operations that implement
            # individual requests and turn the delete recipe into edits.
            roots.update(re.findall(r'^pub fn (cl_(?:chrome_|a11y_merge_|lower_chrome|lower_a11y_merge|swipe_rows_)\w*)\(',text,re.M))
        body=sibling_ops(text,base,roots)
        (work/target).write_text(''.join(plan_imports(target,body,records)))


def sibling_ops(text,declarations,roots):
    assert text.count(declarations)==1
    body=reachable(import_records(text.replace(declarations,'')),roots)
    used=set(re.findall(r'\b\w+\b',body))
    imports=''.join(f'from "fields.lsrk" import {name}\n'
                    for name in re.findall(r'^pub record (\w+):',declarations,re.M) if name in used)
    # Sibling operations are internal K calls. Suppressing their
    # host shims avoids three exports for the same base helper.
    body=re.sub(r'^@export_abi\n','',body,flags=re.M)
    body=re.sub(r'^pub fn (\w+)',lambda m: m[0] if m[1] in roots else 'fn '+m[1],body,flags=re.M)
    return imports+body


def check_cli(src,work):
    """Compile a single consuming module against the actual exported siblings."""
    from cli_vectors import checked_vectors, plan_bytes, replay
    imports={}
    tests=[]
    for path in [*sorted((src/'shared').glob('cli_*_test.lsrk')),src/'oracle/cli_handoff.lsrk',src/'oracle/cli_steps.lsrk']:
        fixture=path.read_text()
        if path.name=='cli_result_test.lsrk':
            fixture=plan_bytes(src,fixture)
        for line in fixture.splitlines():
            if line.startswith('from '):
                prefix,names=line.split(' import ')
                imports.setdefault(prefix,set()).update(n.strip() for n in names.split(','))
            else:
                tests.append(line)
    tests.extend(replay(src))
    tests.extend(checked_vectors(src))
    header=[prefix+' import '+', '.join(sorted(names)) for prefix,names in imports.items()]
    return check_consumer(src,work,'\n'.join(header+tests)+'\n')


def check_consumer(src,work,source):
    (work/'suite.lsrk').write_text(source)
    names=re.findall(r'^pub fn (test_cl_\w+)\(',source,re.M)
    assert names and len(names)==len(set(names))
    def run(*args):
        result=subprocess.run(args,cwd=work,env=dict(os.environ,TMPDIR=str(work.resolve())),
                              text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        if result.returncode or '--json' not in args: print(result.stdout.strip(),flush=True)
        result.check_returncode()
        return result.stdout
    laser=os.environ['LASER']
    native=parity_report(run(laser,'test','--json','suite.lsrk'),'suite.lsrk',names)
    print(native,flush=True)
    assert '3-arm parity' in native and f'{len(names)}/{len(names)} passed' in native
    flags=[arg for name in names for arg in ('--wasm-export','laser_'+name)]
    build=run(laser,'build','suite.lsrk','--target=wasm32','--release','--lean',*flags)
    wasm=run('node',src/'oracle/shared_wasm.js',str(len(names)))
    assert f'{len(names)} wasm tests passed' in wasm
    return dict(tests=names, native=native.strip(), wasm=wasm.strip(), build=build.strip(),
                sha256=hashlib.sha256((work/'suite.lsrk').read_bytes()).hexdigest())


if __name__=='__main__':
    from join import src
    parser=argparse.ArgumentParser(description='Write the K siblings for contract/cli to a new directory.')
    parser.add_argument('destination',type=Path)
    parser.add_argument('--check',action='store_true',help='Test all CLI imports in one consumer on both targets.')
    args=parser.parse_args()
    work=args.destination
    work.mkdir(parents=True)
    for path in [src/'types.lsrk',src/'vendor/base/table.lsrk',*sorted((src/'shared').glob('cli_*.lsrk'))]:
        if not path.stem.endswith('_test'):
            shutil.copyfile(path,work/path.name)
    stage_cli(src,work)
    if args.check:
        check_cli(src,work)
