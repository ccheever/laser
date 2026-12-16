"""Resolve field numbers against the independently loaded schema."""
import json

def write(work):
    schema=json.loads((work/'format.json').read_text())
    fields={t['name']:[f['name'] for f in t['fields']] for t in schema['tables']}
    fields['header']=[f['name'] for f in schema['header']]+['ext_features','compiler_identity','pool_mask']
    fields['directory']=['table_id']
    fields['resource_pages']+=['args','gate']
    fields['list_maxima']+=['count']
    body=["fn field_name(table:&str,field:u64)->Option<&'static str>{match (table,field){"]
    for table,names in fields.items():
        for i,name in enumerate(names):
            body.append(f'("{table}", {i})=> Some("{name}"),')
    body.append('_=>None}}')
    (work/'field_names.rs').write_text('\n'.join(body))
