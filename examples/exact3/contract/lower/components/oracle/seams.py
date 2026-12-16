"""Stage the lead's exact modules as siblings in scratch.

The parent join already includes the same definitions once. Only the
standalone library and isolated fault suites need to stage imports.
"""
import os,shutil
from pathlib import Path

modules=('occurrences','expansion','typed','classes')

def imports(parent,work,paths):
    names={name:[] for name in modules}
    for path in paths:
        for line in path.read_text().splitlines():
            if not line.startswith('from '): continue
            key=Path(line.split('"')[1]).stem
            if key not in names: continue
            for name in line.split(' import ')[1].split(', '):
                if name not in names[key]: names[key].append(name)
    if len(paths)>1:
        # The group library shares the expressions join with the folds.
        names['typed']=[]
    out='from "table.lsrk" import base_map_bytes\n' if len(paths)>1 else ''
    for module,items in names.items():
        if not items: continue
        file=module+'.lsrk'
        shutil.copyfile(parent/'shared'/file,work/file)
        out+=f'from "{file}" import '+', '.join(items)+'\n'
    if names['expansion']:
        shutil.copyfile(parent/'vendor/base/table.lsrk',work/'table.lsrk')
    if len(paths)==1 and paths[0].stem=='subjects':
        out+='from "types.lsrk" import ClJob, ClTyping\n'
        for name in ['locals','checked_job']:
            file=name+'.lsrk'
            shutil.copyfile(parent/'shared'/file,work/file)
            out+=next(line for line in paths[0].read_text().splitlines() if line.startswith('from "' + file + '"'))+'\n'
    if names['typed']:
        from shared import stage_expressions
        stage_expressions(parent,work)
        # Fault suites only need these two expression entry points.
        from cli import reachable
        expr=work/'expressions.lsrk'
        expr.write_text(reachable(expr.read_text(),['cl_expr_code','cl_expr_fragment']))
        if paths[0].stem=='subjects':
            from shared import stage_admission,stage_bindings
            for f in ('records','builder','rows','tables'):
                shutil.copyfile(parent/'vendor/plan/shared'/(f+'.lsrk'),work/(f+'.lsrk'))
            stage_bindings(parent,work)
            stage_admission(work)
            from join import joined
            for path,roots in [(work/'builder.lsrk',['plan_builder_code']),
                               (parent/'shared/admission.lsrk',['cl_admit_pending'])]:
                body=reachable(joined(path).expandtabs(2),roots)
                if path.stem=='admission': body=body.replace('fn cl_admit_pending(', 'pub fn cl_admit_pending(')
                import re
                words=set(re.findall(r'\b\w+\b',body))
                if path.stem=="admission": words.update(("ClJob","ClTyping"))
                imports=''
                for line in path.read_text().splitlines():
                    if line.startswith('from '):
                        file,items=line.split(' import ')
                        used=[k for k in items.split(', ') if k in words]
                        if used: imports+=file+' import '+', '.join(used)+'\n'
                (work/path.name).write_text(imports+body)
            out+='from "records.lsrk" import PlanCode, PlanText\nfrom "admission.lsrk" import cl_admit_pending\n'
    return out

# Follow the parent's single-definition join. Select whole declarations
# from the published providers for the standalone and fault drivers.
def providers(parent,paths,isolated=False):
    from cli import reachable
    from join import joined, library
    files=['shared/'+p for p in ('locals','scope_walk','checked_job','messages','views','font_store','filters','facts','syntax_index')]
    files+=['vendor/contract/types/shared/'+p for p in ('lexical','checked','inferred','checked_shapes','ternaries','component_lookup')]
    files+=['vendor/contract/syntax/shared/document']
    roots=[]
    for path in paths:
        for line in path.read_text().splitlines():
            if not line.startswith('from '): continue
            if Path(line.split('"')[1]).stem in {Path(f).name for f in files}:
                roots.extend(line.split(' import ')[1].split(', '))
    if not roots and not isolated: return ''
    extra=''
    if isolated:
        extra=library()+'\n'
        files+=['shared/'+p for p in ('occurrences','classes')]
    text=extra+'\n'.join(joined(parent/(p+'.lsrk')).expandtabs(2) for p in files)
    selected=text if isolated else reachable(text,roots)
    return selected.replace('pub fn ','fn ').replace('@export_abi\n','')+'\n'

def document_fixture(parent):
    # Borrow the lead's authored duplicate-attribute test inputs unchanged.
    fixture=(parent/'shared/syntax_index_test.lsrk').read_text()
    return fixture[fixture.index('  var rows:'):fixture.index('  var entries:')]

def additions(parent,paths,active,isolated=False):
    """Select whole definitions in the same order as the parent library."""
    from cli import declarations, reachable
    from join import joined
    from shared import PLAN_ROWS,normalized
    sources={
        'file_names':['vendor/base/text','shared/component_names'],
        'shape_runs':['shared/equality'],
        'equality_calls':['shared/equality'],

        'design_cache':['vendor/forma/types','shared/design','shared/theme'],
        'plan_rows':['vendor/'+p for p in PLAN_ROWS]+['shared/cli_sites','sites/sites','sites/regions','vendor/plan/code/unsettled','vendor/plan/types'],
        'svg_calls':['shared/publication','graphics/tags','graphics/hoist'],
        'publication_calls':['shared/publication','graphics/tags','graphics/hoist'],
        'subjects':['shared/admission','vendor/plan/shared/records','vendor/plan/shared/builder'],
    }
    names=list(dict.fromkeys(n for p in paths for n in sources.get(p.stem,[])))
    if not names: return ''
    if isolated:
        if 'shared/publication' in names:
            names+=['components/'+p for p in ['regions','sharing','registry','catalog']]
    # Stage the lead's selected definitions for standalone compilation.
    # In the full join this group already provides its own operations.
    from shared import stage_component_names,stage_equality
    from tempfile import TemporaryDirectory
    imports=[]
    with TemporaryDirectory(dir=Path(os.environ['CARGO_TARGET_DIR'])) as tmp:
        stage=Path(tmp)
        if 'shared/component_names' in names:
            stage_component_names(parent,stage)
            ops=joined(stage/'component_name_ops.lsrk')
            imports.append(ops if isolated else reachable(ops,['cl_check_anatomy']))
        if 'shared/equality' in names and isolated:
            stage_equality(parent,stage)
            names+=['shared/expansion','vendor/base/table']
            imports.append(joined(stage/'equality_ops.lsrk'))
    _,live=declarations(active)
    pool={}
    if 'vendor/base/text' in names:
        names.remove('vendor/base/text')
        names.insert(0,'vendor/base/text')
    for source in [joined(parent/(name+'.lsrk')) for name in names]+imports:
        _,parts=declarations(source.expandtabs(2))
        for k,v in parts.items():
            if k not in pool: pool[k]=v
    roots=[]
    for p in paths:
        if p.stem not in sources: continue
        for line in p.read_text().splitlines():
            if line.startswith('from '):
                roots.extend(k for k in line.split(' import ')[1].split(', ') if k in pool)
    _,used=declarations(reachable('\n'.join(pool.values()),roots))
    out=[]
    for k,v in used.items():
        if k in live:
            if normalized(live[k])!=normalized(v): raise ValueError('provider differs at '+k)
        else:
            out.append(v.replace('pub fn ','fn ').replace('@export_abi\n',''))
    return '\n'.join(out)+'\n'
