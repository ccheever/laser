"""Small projected plans for the exact node-selection boundaries."""
from replay import literal


def plans():
    # Field tags are indices in the adapter's tag list. Use nonzero wire
    # values so absent properties cannot accidentally match a zero-filled row.
    ordinary, editor, control = 1, 23, 24
    yield 'empty', [], 0
    for i, (fields, expected) in enumerate([
        ([], 8), ([(7,'textarea')],0), ([(7,'input')],8),
        ([(8,'password')],0), ([(8,'text')],8), ([(9,None)],0),
        ([(8,'password'),(8,'text')],0),
    ]):
        yield f'editor_{i}', [(editor, fields)], expected
    for i, (fields, expected) in enumerate([
        ([],16), ([(8,'button')],0), ([(8,'progress')],0),
        ([(8,'radio')],16), ([(8,None)],16),
        ([(8,'text'),(8,'button')],0), ([(8,'button'),(8,None)],16),
        ([(8,'alias:button')],0), ([(8,'prefix:progress')],0),
    ]):
        yield f'control_{i}', [(control, fields)], expected
    for i, (fields, expected) in enumerate([
        ([(2,'/'),(3,'_blank')],4), ([(2,'//'),(3,'_blank')],0),
        ([(2,None),(3,None)],4), ([(2,'/'),(4,'Cmd+,')],4),
        ([(2,'/'),(4,'Cmd+,'),(3,'_self')],0), ([(3,'_blank')],0),
        ([(10,'dock menu(status)')],32), ([(10,'menu(dock) status')],64),
        ([(10,'status dock')],96), ([(10,None)],96), ([(10,'menu(dock')],0),
        ([(5,'tablist'),(11,None),(6,'auto')],1),
        ([(5,'radiogroup'),(12,None)],2), ([(5,'tablist'),(12,None)],0),
        ([(5,None),(11,None),(12,None)],3),
        ([(5,None),(11,None),(12,None),(6,None)],0),
        ([(5,'tab'),(11,None)],0), ([(5,'alias:tablist'),(11,None)],1),
    ]):
        yield f'props_{i}', [(ordinary, fields)], expected
    yield 'scoped_veto', [(ordinary,[(5,'tablist'),(11,None)]),
        (ordinary,[(5,'radiogroup'),(12,None)]),(ordinary,[(6,'none'),(5,'radio')])], 1
    yield 'cross_node', [(editor,[(2,'/'),(9,None)]),(editor,[(3,'_blank')])], 8


def node_cases():
    for name, nodes, expected in plans():
        types, text, code = bytearray(), bytearray(), bytearray()
        strings, derives, bindings, spans = [], [], [], []
        tags=list(range(10,25))
        for kind, fields in nodes:
            types.append(kind)
            spans.extend([0,len(bindings)//5,len(fields),0,0])
            for tag, value in fields:
                expr=b'\0'
                if value is not None:
                    word=value.split(':')[-1].encode()
                    expr=b'\2'+(len(strings)//2).to_bytes(4,'little')+b'('
                    strings.extend([len(text),len(word)])
                    text.extend(word)
                    if value.startswith('prefix:'):
                        expr=expr[:5]
                    if value.startswith('alias:'):
                        derives.extend([len(code),len(expr),0,1,0])
                        code.extend(expr)
                        expr=b'\7\0\0\0\0('
                bindings.extend([tags[int(tag==6)],tags[tag],len(code),len(expr),0])
                code.extend(expr)
        p=[0]*14
        for index, row in [(0,strings),(1,derives),(2,[]),(5,bindings),(6,[]),(12,spans),(13,[])]:
            p[index]=len(p)
            p.extend(row)
        yield (f'pub fn test_mac_node_features_{name}() -> bool:\n\tfacets fuel\n'
               f'\tvar p: FixedArray[u32,{len(p)}]=fixed_new()\n'
               '\tvar tags: FixedArray[u32,15]=fixed_new()\n'
               + ''.join(f'\tp[{i}]={x}\n' for i,x in enumerate(p) if x)
               + ''.join(f'\ttags[{i}]={x}\n' for i,x in enumerate(tags))
               + f'\treturn mac_node_features(p:p.as_slice(),text:{literal(text)},pool:{literal(code)},'
                 f'types:{literal(types)},tags:tags.as_slice())=={expected}\n')
