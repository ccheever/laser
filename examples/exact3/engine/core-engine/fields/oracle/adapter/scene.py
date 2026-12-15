"""Produce field loans from the active exact-scene declarations emitted by Cargo."""
from pathlib import Path
import re


def declarations(messages, scratch):
    for obj in messages:
        if obj.get('reason')!='build-script-executed' or '#exact-scene@' not in obj['package_id']:
            continue
        # The reference and the overlay use the default product.
        assert not {'exact_typography','exact_canvas_images'}.intersection(obj['cfgs'])
        source=Path(obj['out_dir'],'scene.rs').read_text()
        (scratch/'fields_scene.rs').write_text(source)
        return
    raise ValueError('missing exact-scene build output')


def fields(schema, name, prefix='r'):
    for key,typ in schema[name]:
        array=re.fullmatch(r'\[(\w+); (\d+)\]',typ)
        count=1
        if array:
            typ,n=array.groups()
            count=int(n)
        for i in range(count):
            v=f'{prefix}.{key}'+(f'[{i}]' if array else '')
            if typ=='f32':
                yield 1,v+'.to_bits() as u64'
            elif typ in ('u32','u64','i64','ColourRole'):
                yield 0,v+' as u64'
            else:
                yield from fields(schema,typ,v)


def diff(source):
    schema={name:re.findall(r'pub (\w+): ([^,]+),',text)
            for name,text in re.findall(r'pub struct (\w+) \{\n([^}]+)\}',source)}
    out=['    use exact_scene::Side;', '    let mut compared=0;']
    bindings=[]
    for column,typ in schema['Sides']:
        name=re.fullmatch(r'Rows<(\w+)>',typ)[1]
        bindings.append(column+':_')
        tags,words=zip(*fields(schema,name))
        out.append(f'''
    {{
        type R=exact_scene::{name};
        let (held,now)=(&held.{column}, &now.{column});
        let (a,b)=(held.get(&key),now.get(&key));
        let unpack=|r:&R| [{', '.join(words)}];
        let same=a.zip(b).is_some_and(|(x,y)| fields_bindings::ce_fields_record_equal(
            &{list(tags)}, &unpack(&x.0), &unpack(&y.0)).unwrap());
        let action=fields_bindings::ce_fields_side_visit(3,0,R::TABLE as u32,R::BY_NODE,
            held.is_empty(),now.is_empty(),a.is_some(),b.is_some(),same,
            a.map_or(&[][..],|r|r.1.as_bytes()),b.map_or(&[][..],|r|r.1.as_bytes())).unwrap();
        match action {{
            0=>(),
            4=>compared+=1,
            5=>{{compared+=1; rows.{column}.insert(key,b.unwrap().clone());}}
            6=>{{compared+=1; removals.push(exact_scene::Removal::new(key,R::TABLE as u32));}}
            _=>unreachable!()
        }}
    }}''')
    # Require exhaustive membership at Rust compile time too.
    out.append('    let exact_scene::Sides{'+','.join(bindings)+'}=held;\n    compared')
    return '\n'.join(out)


def install(code,body,scratch):
    code=body(code,'diff_node_sides(',diff((scratch/'fields_scene.rs').read_text()))
    for name,op,want,key in [('remove_table_key',0,'self.1','self.2'),('remove_rows',1,'0','self.1'),
                             ('merge_sides',2,'0','')]:
        p=code.index('pub(super) fn '+name+'(')
        visit=f'fields_bindings::ce_fields_side_visit({op},{want},R::TABLE as u32,R::BY_NODE,'
        if key:
            call=f'''            if {visit}false,false,false,false,false,&[],&[]).unwrap()==1 {{
                R::of_mut(self.0).remove(&{key});
            }}'''
        else:
            call=f'''            let rows=R::of_mut(&mut self.1);
            let held=R::of_mut(self.0);
            match {visit}held.is_empty(),rows.is_empty(),false,false,false,&[],&[]).unwrap() {{
                0=>(),
                2=>*held=core::mem::take(rows),
                3=>held.extend(core::mem::take(rows)),
                _=>unreachable!()
            }}'''
        code=code[:p]+body(code[p:],'side<R:',call)
    return code
