"""Select whole definitions from immutable providers, in dependency order."""
from pathlib import Path
import re

def read(name):
    return Path(name+'.lsrk').read_text()

def take(path, names):
    src = read('vendor/'+path)
    parts = re.split(r'(?=^(?:pub )?(?:fn|const|record|sum) )', src, flags=re.M)
    found = []
    for name in names.split():
        decl = [s for s in parts if re.match(r'(?:pub )?(?:fn|const|record|sum) '+name+r'\b',s)]
        if len(decl)!=1:
            raise ValueError((path,name))
        found.append(decl[0].replace('@export_abi\n',''))
    return '\n'.join(found)

def providers():
    return '\n'.join([
        take('engine/core/style/border','core_style_grid_valid'),
        take('plan/types','PLAN_NONE PlanCode plan_code_fit'),
        take('plan/code/unsettled','PLAN_CODE_BAD_ROW plan_unsettled_body plan_code_derive plan_code_alias plan_code_next_alias plan_read_code'),
        take('engine/core-plan/types','CpInstruction'),
        take('engine/core-eval/strings','CE_BAD CE_SPACE'),
        take('engine/core-eval/wire','CE_WIDTH ce_instruction'),
        take('engine/core-plan/bytecode/scan','CP_BC_NONE cp_bytecode_step cp_bytecode_empty'),
        take('engine/core-plan/bytecode/tables','cp_bytecode_read cp_bytecode_append'),
        take('engine/core-plan/bytecode/branch','cp_bytecode_value'),
        take('engine/core-plan/bytecode/queries','cp_bytecode_command cp_any_command'),
        read('vendor/apple/tool/selection/rows')])

def portable():
    return '\n'.join([providers(),read('accessibility'),read('revision'),read('identifier_io'),
                     read('links').split('\n',1)[1],read('seek'),read('link_table')])

def shared(registry=True,cursor=True):
    types=(['AppleRegistry'] if registry else [])+(['AppleIdentifier','AppleCursor'] if cursor else [])
    return 'from "types.lsrk" import '+', '.join(types)

def names():
    # An owner may import declarations, but its routines must be local.
    return shared(registry=False)+'\n'+read('identifiers')+'\n'+read('cursor')

def admission():
    deps = []
    for line in Path('oracle/plan_deps.txt').read_text().splitlines():
        path,names=line.split(' ',1)
        deps.append(take(path.removesuffix('.lsrk'),names))
    return '\n'.join([*deps,
        take('plan/codec/oracle/adapter/decode','plan_adapter_result'),
        take('engine/core-plan/types','CpInstruction'),
        take('engine/core-eval/strings','CE_BAD CE_SPACE'),
        take('engine/core-eval/wire','CE_WIDTH ce_instruction'),
        take('engine/core-plan/bytecode/scan','CP_BC_NONE cp_bytecode_step cp_bytecode_empty'),
        take('engine/core-plan/bytecode/queries','cp_bytecode_command'),
        read('admission')])
