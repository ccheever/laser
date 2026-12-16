"""Use the lead's production join and stage the same sibling services as the parent."""
import os
from pathlib import Path
import runpy
import re
import shutil
import sys
import types

src = Path(__file__).resolve().parents[1]
lower = Path(os.environ.get("CL_LOWER", src.parent)).resolve()
foundation = runpy.run_path(str(lower/'oracle/join.py'))
order = [Path(p).stem for p in (src/'sources.txt').read_text().splitlines()]

def expression_closure(path):
    # The complete expressions join also declares the public base_Decimal
    # already owned by the root. Keep the two emitters and their transitive
    # declarations intact, excluding unrelated base and syntax definitions.
    source = path.read_text().replace('@export_abi\n','')
    parts = re.split(r'(?m)^(?=(?:pub )?(?:fn|const|record|sum) )',source)
    blocks = {re.match(r'(?:pub )?\w+ (\w+)',s)[1]:s for s in parts[1:]}
    needed = set()
    todo = ['cl_expr_code','cl_expr_fragment']
    while todo:
        key = todo.pop()
        if key in needed: continue
        needed.add(key)
        code = re.sub(r'"(?:[^"\\]|\\.)*"|//[^\n]*', '',blocks[key])
        todo.extend(k for k in re.findall(r'\b\w+',code) if k in blocks)
    body = ''.join(v for k,v in blocks.items() if k in needed)
    imports = [l for l in parts[0].splitlines() if l.startswith('from ') and
               re.search(r'\b'+l.split()[-1]+r'\b',body)]
    body = re.sub(r'(?m)^pub fn (?!cl_expr_code\(|cl_expr_fragment\()', 'fn ', body)
    path.write_text('\n'.join(imports)+'\n'+body)

def stage(work):
    # The parent's shared.py imports its own join.py by unqualified name.
    owner = types.ModuleType('join')
    owner.__dict__.update(foundation)
    # shared.py imports these siblings by bare name. Isolate that namespace
    # even when another checkout has already loaded a module named cli.
    previous = {key: sys.modules.pop(key, None) for key in ('join','cli','parity_report')}
    sys.modules['join'] = owner
    sys.path.insert(0,str(lower/'oracle'))
    try:
        loaders = runpy.run_path(str(lower/'oracle/shared.py'))
        loaders['stage_collection_args'](lower,work)
        loaders['stage_origin_job'](work,library())
        ops=work/'origin_job_ops.lsrk'
        origin=(lower/'shared/origin_job.lsrk').read_text()
        roots=next(line for line in origin.splitlines() if line.startswith('from "origin_job_ops')).split(' import ')[1].split(', ')
        code=ops.read_text()
        for key in re.findall(r'(?m)^pub fn (\w+)',code):
            if key not in roots:
                code=code.replace('pub fn '+key+'(', 'fn '+key+'(')
                continue
            code=re.sub(r'\b'+key+r'\b','cl_col_dep_'+key,code)
            origin=re.sub(r'\b'+key+r'\b','cl_col_dep_'+key,origin)
        ops.write_text(code)
        (work/'origin_job.lsrk').write_text(origin)
        from cli import reachable
        # The root already defines BaseCursor and the axis checker.
        # Only the formatter and edge-event writer are needed here.
        ops=work/'collection_ops.lsrk'
        fmt=reachable(ops.read_text(),['cl_put','cl_col_refusal','cl_vocab_collection_edge_refusal'])
        ops.write_text(re.sub(r'\bBaseCursor\b','ClColReportCursor',fmt))
        text=(lower/'vendor/base/text.lsrk').read_text().expandtabs(2)
        text=reachable(text,['base_validate']).replace('@export_abi\n','')
        (work/'text.lsrk').write_text(re.sub(r'^pub fn (?!base_validate\()', 'fn ', text, flags=re.M))
        loaders['stage_bindings'](lower,work)
        loaders['stage_expressions'](lower,work)
        for key in ('records','builder','rows','tables'):
            shutil.copyfile(lower/'vendor/plan/shared'/(key+'.lsrk'),work/(key+'.lsrk'))
        loaders['stage_admission'](work)
        loaders['stage_inherit'](lower,work)
        inherit = work/'inherit_ops.lsrk'
        inherit.write_text(re.sub(r'(?m)^pub fn (?!cl_theme_inherit_partition\()', 'fn ', inherit.read_text().replace('@export_abi\n','')))
    finally:
        sys.path.pop(0)
        for name, module in previous.items():
            if module is None:
                sys.modules.pop(name, None)
            else:
                sys.modules[name] = module
    from plan import stage as stage_plan
    stage_plan(lower,work)
    from linked import style
    style(work)
    expression_closure(work/'expressions.lsrk')
    for key in loaders['CHECKED_MODULES']:
        module=lower/'vendor'/(key+'.lsrk')
        shutil.copyfile(module,work/module.name)
    for name in ('messages','collection_args','occurrences','typed','classes','theme','functions','locals','filters',
                 'facts','syntax_index','scope_walk','checked_job','admission'):
        shutil.copyfile(lower/'shared'/(name+'.lsrk'),work/(name+'.lsrk'))
    # In a separate module pub functions acquire native symbols. Give
    # these overlapping roots private names in their siblings.
    for key,files in [('base_validate',('text','messages')),
                      ('cl_put',('collection_ops','collection_args')),
                      ('cl_col_refusal',('collection_ops','collection_args'))]:
        for name in files:
            path=work/(name+'.lsrk')
            path.write_text(re.sub(r'\b'+key+r'\b', 'cl_col_dep_'+key, path.read_text()))
    shutil.copyfile(lower/'vendor/base/table.lsrk',work/'table.lsrk')
    shutil.copyfile(lower/'vendor/forma/types.lsrk',work/'forma_types.lsrk')

def body():
    return '\n'.join((src/(p+'.lsrk')).read_text() for p in order)

def library():
    from frontend import services
    group = body().splitlines(keepends=True)
    modules = {}
    for line in group:
        if line.startswith('from '):
            module, symbols = line.strip().split(' import ')
            modules.setdefault(module, {}).update(dict.fromkeys(symbols.split(', ')))
    imports = ''.join(m+' import '+', '.join(names)+'\n' for m,names in modules.items())
    code = ''.join(l for l in group if not l.startswith('from '))
    # Class storage uses the two counted-byte helpers from atom_registry.
    registry = (lower/'styles/atom_registry.lsrk').read_text()
    style = (lower/'styles/class_store.lsrk').read_text()
    bad = next(l for l in (lower/'tags/validation.lsrk').read_text().splitlines() if l.startswith('const CL_TAGS_BAD:'))
    joined = '\n'.join([foundation['library'](extra=['number']),
        (lower/'locales/intersect.lsrk').read_text(),bad,
        registry[:registry.index('fn cl_atom_close')],style,code,services(lower)])
    # Explicitly imported record types also used in the foundation are
    # already supplied by its generated import list.
    return imports + foundation['import_records'](joined)

if __name__ == '__main__':
    print(body() if '--body' in sys.argv else library())
