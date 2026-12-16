import json
from replay import lit
from vectors_verify import field


def compare(run,oracle,w,capture=False):
    run.link(oracle/'success_cases.rs','success_cases',crates=('exact_toolchain',))
    result=run.run(w/'success_cases')
    if capture:
        (oracle/'success.jsonl').write_text(result)
    assert (oracle/'success.jsonl').read_bytes()==result.encode()
    run.report['update_success']=len(result.splitlines())
    print('Update publication',run.report['update_success'],flush=True)


def replay(oracle):
    tests=[(oracle/'success_vectors.lsrk').read_text()]
    for index,(status,doc,text) in enumerate(map(json.loads,(oracle/'success.jsonl').read_text().splitlines())):
        u=json.loads(doc)
        bits=lambda n:'~0' if n==2**64-1 else str(n)
        args=[f'step: {5+index%2}',f'status: {status}']
        for key,field_name in [('previous','previous'),('tool','toolchain'),('commit','commit')]:
            args.append(key+': '+lit(u[field_name].encode()))
        args.extend([f"sequence: {bits(u['sequence'])}",f"age: {bits(u['head_age_seconds'])}",
                     f"ahead: {bits(u['head_future_seconds'])}",f"warn: {str(u['head_age_warning']).lower()}",
                     'expected: '+lit(field(doc)+field(text))])
        tests.append(f"pub fn test_xcli_success_{index}() -> bool:\n\tfacets fuel\n\treturn xcli_success_case({', '.join(args)})")
    return '\n'.join(tests)+'\n'
