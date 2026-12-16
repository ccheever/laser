from stage import root
oracle=root/'oracle'

def lit(h):
    return 'b"'+''.join('\\x%02x'%c for c in bytes.fromhex(h))+'"'

def snapshot(v):
    _,path,stale,failures,notes,error,digest=v
    assert digest and not error
    code=''
    for i,entry in enumerate(filter(None,stale.split(','))):
        assert notes.split(',')[i]=='warning:'+entry
        code+=f'\tif cli_snapshot_diagnostic(op: 30, index: {i}, warning: true, id: b"{entry}")!=2: return false\n'
    for i,entry in enumerate(filter(None,failures.split(','))):
        code+=f'\tif cli_snapshot_diagnostic(op: 31, index: {i}, warning: false, id: b"{entry}")!=0: return false\n'
    steps=bytes(i for i in range(21,33) if i!=25 and (i!=27 or path=='true'))
    return code+f'\treturn cli_driver_snapshot_path(steps: {lit(steps.hex())}, path: {path}, imports: false, parent: {path})'

def warning(v):
    _,key,msg,said,n,rank,web,info,parsed,result=v
    return f'\treturn cli_driver_warning_case(id: {lit(key)}, message: {lit(msg)}, said: {lit(said)}, count: {n}, rank: {rank}, web: {web}, info: {info}, parsed: {parsed}, expected: {lit(result)})'

def tests(vectors):
    methods={'T':('bake',trap),'D':('display',display),'B':('bake',frame),'F':('shape',fact_case),'U':('unresolved',use_case),'R':('properties',root_case),'P':('properties',prop),'L':('properties',launch),'W':('warnings', warning),'S':('testing',snapshot)}
    blocks={name:(oracle/(name+'.lsrk')).read_text() for name in (root/'order').read_text().split()}
    for i,row in enumerate(vectors.splitlines()):
        v=row.split('\t')
        name,generate=methods[v[0]]
        blocks[name]+=f'\npub fn test_cli_driver_{name}_{i}() -> bool:\n\tfacets no_gc, fuel\n'+generate(v)+'\n'
    batch=[line.split('\t') for line in vectors.splitlines() if line.startswith('W\t')]
    text=''
    ends=[]
    for row in batch:
        for field in row[1:3]:
            text+=field
            ends.append(str(len(text)//2))
    expected=sorted(range(len(batch)),key=lambda i:int(batch[i][5]))
    setup,rows=array('ends',','.join(ends))
    blocks['compile']+=f"""
pub fn test_cli_driver_stable_order() -> bool:
	facets no_gc, fuel
{setup}	var order: FixedArray[u32,{len(batch)}]=fixed_new()
	if cli_driver_warning_order(text: {lit(text)}, ends: {rows}, edit order: order.as_mut_slice())!={len(batch)}: return false
	return """+' and '.join(f'order[{i}]=={j}' for i,j in enumerate(expected))+'\n'
    return blocks

def array(name,raw):
    nums=raw.split(',') if raw else []
    code=f'\tvar {name}: FixedArray[u32,{max(1,len(nums))}]=fixed_new()\n'
    for i,n in enumerate(nums):
        code+=f'\t{name}[{i}]={n}\n'
    return code, f'{name}.as_slice().take({len(nums)})'

def launch(v):
    _,text,rows,n,order=v
    code,items=array('rows',rows)
    expected=order.split(',')
    code+='\tvar indices: FixedArray[u32,64]=fixed_new()\n'
    call=f'cli_tests(text: {lit(text)}, rows: {items}, launch: {n}, edit order: indices.as_mut_slice()'
    code+=f'\tif {call}.take_mut({len(expected)-1}))!=-1: return false\n'
    code+=f'\tif {call}.take_mut({len(expected)}))!={len(expected)}: return false\n'
    return code+'\treturn '+' and '.join(f'indices[{i}]=={x}' for i,x in enumerate(expected))

def root_case(v):
    _,count,name,names,ends,tag,result=v
    size=len(ends.split(',')) if ends else 0
    code=f'\tif cli_standalone_root(components: {count}, props: {size})!={tag}: return false\n'
    if tag!='2':
        assert (name or "-")==result
        return code+'\treturn true'
    setup,indices=array('ends',ends)
    return code+setup+f'\treturn cli_driver_root_case(name: {lit(name)}, names: {lit(names)}, ends: {indices}, expected: {lit(result)})'

def prop(v):
    _,ok,n,result=v
    return f'\treturn cli_properties(parsed: {ok}, declarations: {n}, error: 4294967295)=={result}'

def use_case(v):
    _,names,ends,path,answer=v
    code,indices=array('ends',ends)
    return code+f'\treturn cli_driver_use_case(names: {lit(names)}, ends: {indices}, path: {lit(path)}, expected: {lit(answer)})'

def fact_case(v):
    _,plan,answer=v
    if answer=='-': answer=''
    return f'\treturn cli_driver_shape_case(plan: {lit(plan)}, expected: {lit(answer)})'

def frame(v):
    _,ready,saved,digest=v
    assert digest
    placeholder='false' if ready=='true' else 'true'
    return f'\treturn (cli_bake_with_warnings(store: false, pending: false, placeholder: {placeholder}, entropy: false, dated: false, present: true)==2)=={saved}'

def display(v):
    _,text,rows,answer=v
    if answer=="-": answer=""
    code,indices=array('rows',rows)
    return code+f'\treturn cli_driver_display_case(text: {lit(text)}, rows: {indices}, expected: {lit(answer)})'

def trap(v):
    _,line,site=v
    return f'\treturn cli_driver_trap({lit(line)})=={site}'
