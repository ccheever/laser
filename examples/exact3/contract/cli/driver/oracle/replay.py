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
    methods={'W':('warnings', warning),'S':('testing',snapshot)}
    blocks={name:(oracle/(name+'.lsrk')).read_text() for name in (root/'order').read_text().split()}
    for i,row in enumerate(vectors.splitlines()):
        v=row.split('\t')
        name,generate=methods[v[0]]
        blocks[name]+=f'\npub fn test_cli_driver_{name}_{i}() -> bool:\n\tfacets no_gc, fuel\n'+generate(v)+'\n'
    return blocks
