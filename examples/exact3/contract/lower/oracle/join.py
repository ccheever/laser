"""Write the checked K library or the foundation group alone to stdout."""
from pathlib import Path
import sys

src = Path(__file__).resolve().parent.parent
parts = ['identity', 'operand', 'bytes', 'error', 'warning_rank', 'style_table', 'style_names']


def joined(path):
    lines = path.read_text().splitlines(True)
    body = ''.join(line for line in lines if not line.startswith('from '))
    # Shared arena loans stay inside the module. In the flattened build
    # a public K helper would otherwise become a Wasm host entry.
    if path.parent == src/'vendor/contract/syntax/shared':
        return body.replace('pub fn cs_', 'fn cs_')
    if path.parent == src/'vendor/contract/types/shared':
        return body.replace('@export_abi\n', '').replace('pub fn ct_', 'fn ct_')
    if path.parent == src/'shared':
        # The flat Plan join hides PlanError and PlanAsm. Their
        # enclosing records match that visibility only in this join.
        enclosed={'cli_result.lsrk':'ClCliBuild','dataset_writer.lsrk':'ClDatasetWriter'}
        if path.name in enclosed:
            record='record '+enclosed[path.name]+':'
            body=body.replace('pub '+record,record)
        return body.replace('pub fn cl_', 'fn cl_')
    return body


syntax_parts = ['shared','lex/lib','lex/text','lex/grammar_table','tree/state']


def library(body_only=False, extra=(), syntax=False):
    body = '\n'.join(joined(src / 'foundation' / (name + '.lsrk')) for name in parts)
    if body_only:
        return body
    base = ['fields', 'text', 'checksum', 'radix', 'cursor']
    base.extend(name for name in extra if name not in base)
    if syntax and 'number' not in base:
        base.append('number')
    text = '\n'.join(joined(src / 'vendor/base' / (name + '.lsrk')).expandtabs(2) for name in base)
    if syntax:
        text+='\n'+'\n'.join(joined(src/'vendor/contract/syntax'/(name+'.lsrk')).expandtabs(2) for name in syntax_parts)
    return text + '\n' + joined(src / 'types.lsrk') + '\n' + body


if __name__ == '__main__':
    if sys.argv[1:] not in ([], ['--body']):
        sys.exit('usage: python3 oracle/join.py [--body]')
    sys.stdout.write(library(body_only=len(sys.argv) > 1))


def import_records(source):
    """Stage types.lsrk next to the returned body. Import only live names."""
    import re
    declarations = joined(src/'types.lsrk')
    assert source.count(declarations)==1
    body=source.replace(declarations,'')
    # Quoted diagnostics and comments may mention types absent from the code.
    code=re.sub(r'"(?:[^"\\]|\\.)*"|//[^\n]*', '', body)
    used=set(re.findall(r'\bCl\w+',code))
    names=[n for n in re.findall(r'^pub record (\w+):',declarations,re.M) if n in used]
    imports=''.join(f'from "types.lsrk" import {n}\n' for n in names)
    return imports+'\n'+body
