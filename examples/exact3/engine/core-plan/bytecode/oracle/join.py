from pathlib import Path
import re, os

def project(path, names):
    # Link only the needed declarations from unchanged provider files.
    blocks = re.split(r'(?=^(?:pub )?(?:fn|const|record) )', Path(path).read_text(),flags=re.M)
    return ''.join(next(b for b in blocks if re.match(r'(?:pub )?(?:fn|const|record) '+name+r'\b',b)) for name in names.split()).replace('@export_abi\n','')

def join():
    parent=Path(os.environ.get('CP_TYPES','../types.lsrk'))
    return (parent.read_text()+
        project('vendor/core-eval/strings.lsrk','CE_BAD CE_SPACE')+
        project('vendor/core-eval/wire.lsrk','CE_WIDTH ce_instruction')+
        project('vendor/base/text.lsrk','base_compare base_scalar base_validate')+
        project('vendor/plan/types.lsrk','PLAN_NONE PlanCode')+
        project('vendor/plan/unsettled.lsrk','plan_unsettled_body plan_code_derive plan_code_alias plan_code_next_alias plan_read_code')+
        project('vendor/plan/sources.lsrk','PLAN_RUNNER_OWNED_SOURCES plan_semantics_words plan_is_account_source plan_runner_owned_source plan_host_owned_source')+
        ''.join(Path(name+'.lsrk').read_text()+'\n' for name in 'scan flow tables clipboard branch domains choices queries orders dispatch'.split()))
if __name__=='__main__': print(join())

def native(work):
    schema=Path(os.environ.get('CP_TYPES','../types.lsrk')).read_text()
    (work/'types.lsrk').write_text(schema)
    imports=''.join(f'from "types.lsrk" import {name}\n' for name in
                    ('CpInstruction','CpLiteral','CpClipboardSite'))
    return imports+join().removeprefix(schema)
