from vectors import literal
from pathlib import Path


def emit(lines,test,plans):
    inputs={}
    sources=[]
    package=[]
    reads=[]
    for line in lines:
        key,*args=line.split('\t')
        if key=='bake':
            before,after,result=args
            for data in [before,after]:
                if not data:continue
                plans.append(f'pub fn test_cli_baked_plan_{len(plans)}() -> bool:\n'
                             f'\treturn cli_verify_plan(data: {literal(bytes.fromhex(data))},entry: b"")\n')
            if after:
                one,two=map(int,result.split(','))
                assert one and two
                test('baked',f'cli_corpus_baked(one: {one},two: {two})')
            else:
                code=result.split(']')[0][1:].encode()
                test('bake_failure',f'cli_corpus_result(kind: 4294967295,operation: 16,index: 0,length: 0,ids: {literal(code)},errors: 1)')
        if key=='graph-input':inputs[args[0]]=bytes.fromhex(args[1])
        if key=='graph-source':sources.append(args[0])
        if key=='graph-package':package.append(args)
        if key=='graph-read':reads.append(args[0])
    if package:
        (name,version,root,manifest),=package
        assert manifest in reads and sources[0]=='app.contract'
        target='./'+str(Path(sources[1]).relative_to(root))
        for mode,path,query,answer,field in [(1,'package.json',name,version,''),(2,manifest,'',target,version)]:
            test('graph',f'cli_manifest_match(mode: {mode},raw: {literal(inputs[path])},query: {literal(query.encode())},'
                         f'root: b"",status: {len(answer)},answer: {literal(answer.encode())},field: {literal(field.encode())},named: 0)')
        test('graph_module',f'base_accept(s: {literal(inputs[sources[1]])})')
        test('graph_ts',f'base_find(s: {literal(inputs["app.ts"])},needle: {literal(name.encode())},start: 0)>=0')
