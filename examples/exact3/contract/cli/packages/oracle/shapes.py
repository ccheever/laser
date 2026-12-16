"""Turn Rust shape answers into checks of the module group's typed rows."""
import json
from group_runner import work,oracle

def shape_tests(literal):
    code=[(oracle/'shapes_test.in').read_text()]
    for i,case in enumerate((oracle/'shapes.tsv').read_text().split('\n')[:-1]):
        src,answer=json.loads(case)
        failed=isinstance(answer,str)
        code.append(f'''
pub fn test_cli_shapes_{i}() -> bool:
	facets fuel
	var words: FixedArray[u64,1024]=fixed_new()
	var bytes: FixedArray[u8,512]=fixed_new()
	if cli_declaration_shapes(src: {literal(src)}, span: 97, edit d: words.as_mut_slice(), edit b: bytes.as_mut_slice())!={int(failed)}: return false
	let d=words.as_slice()
	let b=bytes.as_slice()
	let root=as_u32(d[4])''')
        def check(expr):
            code.append('\tif not '+expr+': return false')
        def key(id,text):
            check(f'cli_shape_key(d:, b:, id: {id}, text: {literal(text)})')
        def row(id,kind,tag,n):
            check(f'cli_shape_row(d:, id: {id}, kind: {kind}, tag: {tag}, len: {n})')
            if kind:
                check(f'(cli_shape_at(d:, id: {id}, i: {n-1})==97)')
        def child(name,parent,j):
            code.append(f'\tlet {name}=cli_shape_at(d:, id: {parent}, i: {j})')
            return name
        if failed:
            key('root',answer)
        else:
            row('root',0,2,len(answer))
            for j,(name,fields) in enumerate(answer):
                shape=child(f'shape{j}','root',j)
                row(shape,33,0,3)
                key(child(f'name{j}',shape,0),name)
                items=child(f'items{j}',shape,1)
                row(items,0,2,len(fields))
                for k,(field,tokens) in enumerate(fields):
                    index=f'{j}_{k}'
                    f=child('field'+index,items,k)
                    row(f,37,0,3)
                    key(child('key'+index,f,0),field)
                    ty=child('ty'+index,f,1)
                    for w,tag in enumerate(tokens[:-1]):
                        row(ty,38,tag,2)
                        ty=child(f'ty{index}_{w}',ty,0)
                    atom=tokens[-1]
                    row(ty,38,2 if isinstance(atom,str) else 0,2)
                    data=child('data'+index,ty,0)
                    if isinstance(atom,str):
                        key(data,atom)
                    else:
                        row(data,0,2,len(atom))
                        for m,item in enumerate(atom):
                            key(child(f'member{index}_{m}',data,m),item)
        code.append('\treturn true')
    (work/'shapes_test.lsrk').write_text('\n'.join(code)+'\n')
