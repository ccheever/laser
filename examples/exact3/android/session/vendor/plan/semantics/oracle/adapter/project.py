"""Translate scalar Rust fields to schema wire cells, with no plan decisions."""
def projection(tables, names):
    code = ['fn sem_rows(p:&Plan) -> Vec<u8> { let mut v=Vec::<u8>::new();']
    for i,t in enumerate(tables):
        name=t['name']
        if name not in names: continue
        code.append(f'if !p.{name}.is_empty() {{v.push({i});v.extend((u32::try_from(p.{name}.len()).unwrap()).to_le_bytes());for r in p.{name}.iter() {{')
        for f in t['fields']:
            kind=f['codec'].split(':')[0]
            x='r.'+f['name']
            if kind in ('str','idx'): x+='.0'
            if kind=='opt': x+='.map_or(u32::MAX,|x|x.0)'
            if kind in ('enum','bool'): x='('+x+' as u8)'
            if kind in ('range','bytes','code'):
                code.append('v.extend('+x+('.start' if kind=='range' else '.offset')+'.to_le_bytes());')
                x+='.len'
            code.append('v.extend('+x+'.to_le_bytes());')
        code.append('}}')
    return '\n'.join(code)+'\nv}\n'

def layouts(tables,names):
    s='fn plan_semantics_layout(id: u32) -> PlanTable:\n'
    for t in tables:
        if t['name'] in names:
            key=t['name'].upper()
            s+=f'\tif id==PLAN_TABLE_{key}: return plan_rows_new(PLAN_LAYOUT_{key})\n'
    s+='\treturn plan_rows_new(b"")\n'
    s+='fn plan_semantics_own(id: u32, edit t: PlanTable, edit cells: Arena[u64], data: Slice[u8]) -> bool:\n'
    for t in tables:
        if t['name'] in names:
            key=t['name'].upper()
            s+=f'\tif id==PLAN_TABLE_{key}: return plan_rows_materialize(edit t:, edit cells:, data:, layout: PLAN_LAYOUT_{key}, limit: PLAN_NONE)\n'
    return s+'\treturn false\n'
