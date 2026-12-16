"""Resolve the records group's private dependencies directly from their owners."""
from pathlib import Path
from functools import lru_cache
import re
import subprocess
import sys


@lru_cache(maxsize=4)
def records_source(roots, standalone=True):
    records = Path('../records')
    sources = list(records.glob('*.lsrk'))
    sources += list((records/'vendor/host').glob('*.lsrk'))
    sources += list(Path('../../diag').glob('*.lsrk'))
    sources += [Path('../../base/snapshot/007',f+'.lsrk') for f in ['json','text','number']]
    defs = {}
    for path in sorted(sources):
        src = path.read_text()
        starts = list(re.finditer(r'(?m)^(?:pub )?(?:fn|record|const) (\w+)',src))
        for m in starts:
            block = re.match(r'[^\n]+(?:\n(?:[ \t][^\n]*|(?=\n)))*',src[m.start():])[0]
            defs[m[1]] = block
    external = {'base_validate','base_scalar','base_digits','base_encode_scalar','base_find'}
    used = set()
    pending = set(roots)
    while pending:
        name = pending.pop()
        used.add(name)
        pending |= (set(re.findall(r'\b\w+\b',defs[name])) & defs.keys()) - used - external
    header = ''
    if standalone:
        header = ('from "text.lsrk" import base_validate, base_scalar, base_find\n'
                  'from "number.lsrk" import base_digits\n')
    return header+'\n'.join(v for k,v in defs.items() if k in used)+'\n'


def records_roots(program):
    return frozenset(re.findall(r'\bweb_records_\w+',program)) | {'base_quote'}


def stage_records(work,program):
    (work/'names.lsrk').write_text(records_source(records_roots(program)))
    (work/'plan.lsrk').write_text(facts_path())
    # The diagnostic owner's own join resolves private DgRange and the builder.
    # The K transport imports its public operations from the resulting module.
    subprocess.run([sys.executable,'-B','oracle/join.py',str(work)],cwd='../../diag',check=True)
    owner = (work/'port.lsrk').read_text()
    # Retain the runtime closure. The independent TOML build path needs its
    # own local base helpers to certify no_alloc and has no diagnostic calls.
    starts = list(re.finditer(r'(?m)^(?:pub )?(?:record|fn|const|sum) (\w+)',owner))
    defs = {m[1]:owner[m.start():starts[i+1].start() if i+1<len(starts) else len(owner)]
            for i,m in enumerate(starts)}
    pending = {'dg_run'}
    used = set()
    while pending:
        n = pending.pop()
        used.add(n)
        pending |= (set(re.findall(r'\b\w+\b',defs[n])) & defs.keys()) - used
    blocks = [block.replace('@export_abi','') for name,block in defs.items() if name in used]
    # The owning source stays unchanged. Resolve the shared base names locally,
    # just as the owner's joint build does, with only dg_run publicly visible.
    module = '\n'.join(blocks)
    module = re.sub(r'(?m)^pub fn base_', 'fn base_',module)
    assert 'record base_Decimal:' not in module
    (work/'dg_owner.lsrk').write_text(module)


def program_text():
    source = '\n'.join(Path(name).read_text() for name in Path('order').read_text().split())
    # The web join coalesces imports before declarations. Keep that order
    # in the isolated build when a new source adds an import.
    imports=re.findall(r'(?m)^from .+? import .+$',source)
    source='\n'.join(imports)+'\n'+re.sub(r'(?m)^from .+? import .+$','',source)
    bridge = Path('oracle/adapter/transport.lsrk').read_text()
    return 'from "dg_owner.lsrk" import dg_run\n'+source+'\n'+bridge


def facts_path():
    types=Path('../facts/vendor/plan/types.lsrk').read_text()
    none=re.search(r'(?m)^const PLAN_NONE: .*',types)[0]
    plan=Path('../facts/plan.lsrk').read_text()
    arm=plan.index('pub fn web_plan_baked_arm')
    end=plan.index('\n// The caller passes',arm)
    return none+'\n'+plan[arm:end]
