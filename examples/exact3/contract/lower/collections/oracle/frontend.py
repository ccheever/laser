"""Use the published contract-types entry points in the isolated integration overlay."""
from pathlib import Path
import re
import shutil

vendor = Path(__file__).resolve().parents[1]/'vendor/contract/types'
checks = vendor/'collections/oracle'
events = vendor/'events/oracle'

def entries():
    adapters = [checks/'adapter/row.rs', checks/'adapter/write.rs', events/'adapter/mutations.rs']
    return sorted(set(re.findall(r'k::(ct_\w+)', '\n'.join(p.read_text() for p in adapters))))

def services(lower):
    # Use the same files the expressions group contributes to the parent join.
    existing = lower/'expressions/vendor/contract/types'
    def part(path, *names):
        source=path.read_text()
        body=[]
        for name in names:
            hits=re.findall(r'(?m)^(?:pub )?(?:fn|const) '+name+r'\b.*\n(?:\n*[ \t].*\n)*',source)
            if len(hits)!=1:
                raise ValueError(f'expected one {name} in {path}')
            body.append(hits[0])
        return '\n'.join(body)
    return '\n'.join([
        (existing/'algebra/support.lsrk').read_text(),
        part(existing/'algebra/ids.lsrk','ct_ag_decimal'),
        (existing/'collections/shape.lsrk').read_text(),
        part(lower/'vendor/contract/syntax/shared.lsrk','CS_NONE'),
        part(lower/'vendor/contract/syntax/lex/grammar_table.lsrk','cs_matches','cs_table_index','CS_HOST_COMMANDS'),
        part(lower/'vendor/plan/schema/runtime.lsrk','plan_schema_span','plan_schema_vocabulary'),
        part(vendor/'lead/shadows.lsrk','CT_STANDARD_NAMES','ct_shadow_standard'),
        (vendor/'collections/write.lsrk').read_text(),
        part(vendor/'events/commands.lsrk','ct_ev_is'),
        (vendor/'events/mutations.lsrk').read_text(),
    ]).expandtabs(2)

def install(root):
    # Leave unrelated type checking, collection registration and lookup in place.
    with (root/'lib.rs').open('a') as f:
        f.write('\nmod co;\nmod ev;\n')
    co=(checks/'adapter/co.rs').read_text().split('type Plan =')[0]
    (root/'co.rs').write_text(co.replace('collections_ffi::ffi','cl_ffi::ffi'))
    (root/'ev.rs').write_text('pub(crate) use crate::co::{ask,k};\n#[path="resource_input.rs"] pub(crate) mod resource_input;\n')
    resource=(events/'resource_input.rs').read_text()
    (root/'resource_input.rs').write_text('use contract_syntax::{Component, MutationDecl, MutationMode};\n'
        +resource[resource.index('pub fn pair'):resource.index('pub fn partition')]
        +resource[resource.index('pub fn mutation'):])
    shutil.copyfile(events/'adapter/mutations.rs',root/'mutations.rs')
    for name in ['write_input','shape_input']:
        shutil.copyfile(checks/(name+'.rs'),root/(name+'.rs'))
    lookup=(checks/'lookup_input.rs').read_text()
    (root/'lookup_input.rs').write_text('use contract_syntax::CollectionOp;\n'+lookup[lookup.index('pub fn operation'):lookup.index('pub fn member')])
    file=root/'collections.rs'
    code=file.read_text().replace('StatusRef, Ty, TypeError','StatusRef, TypeError')
    begin=code.index('pub(super) fn unheld_fields')
    end=code.index('pub(super) fn declare(',begin)
    code=code[:begin]+'use crate::co::{ask, k};\n'+(checks/'adapter/row.rs').read_text()+code[end:]
    begin=code.index('    for decl in &checked.declarations {')
    end=code.index('    if !checked.reads.is_empty()',begin)
    code=code[:begin]+'    for decl in &checked.declarations { check_row(decl, shapes)?; }\n'+code[end:]
    begin=code.index('pub(super) fn check_write(')
    end=code.index('/// The width check',begin)
    modules='#[path="lookup_input.rs"] mod lookup_input;\n#[path="write_input.rs"] mod write_input;\n'
    file.write_text(code[:begin]+modules+(checks/'adapter/write.rs').read_text()+code[end:])
