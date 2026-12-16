"""Compile the untouched Rust cost methods on the same borrowed columns as K."""
import json
from pathlib import Path

def prepare(work,rust):
    src=rust/'contract/cli/src'
    code=(src/'map.rs').read_text()
    start=code.index('    pub fn component_costs(')
    stop=code.index('\n    }',start)+6
    (work/'stock_method.rs').write_text(
        '#[path = '+json.dumps(str(src/'component_costs.rs'))+'] mod method;\n'
        'impl SourceMap {\n'+code[start:stop]+'\n}\n')

def deps(libs):
    return [item for name in ('contract_lower','exact_plan') for item in ('--extern',name+'='+str(libs[name]))]
