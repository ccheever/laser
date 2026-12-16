"""Publish deterministic input and reply bytes for preflight and build."""
import hashlib
from pathlib import Path
import json
import re
from vectors import literal

def generate(work,rust):
    tests=[Path(__file__).with_name('inputs.in').read_text()]
    counts={}
    def add(key,expr):
        counts[key]=counts.get(key,0)+1
        tests.append(f'pub fn test_cli_{key}_{len(tests)}() -> bool:\n  return {expr}\n')
    def stable(raw):
        data=bytes.fromhex(raw)
        for directory in [work,work.resolve()]:
            data=re.sub(re.escape(str(directory).encode())+rb'/exact-preflight-\d+-\d+-(\d+)',rb'$APP-\1',data)
        data=re.sub(rb'(?<=\.\./)exact-preflight-\d+-\d+-(\d+)',rb'$APP-\1',data)
        return data.replace(str(rust).encode(),b'$ROOT')
    for group,name,index,count,status in json.loads((work/'observed.json').read_text()):
        for line in (work/group/f'{index}.log').read_text().splitlines():
            key,*args=line.split('\t')
            if key=='input':
                name,data=map(stable,args)
                flag=name.endswith(b'.json')
                valid=True
                if flag:
                    try:json.loads(data)
                    except ValueError:valid=False
                add(key,f'cli_input_file(name: {literal(name)},data: {literal(data)},json: {str(flag).lower()},valid: {str(valid).lower()})')
            elif key=='browser':
                code,raw=args
                assert code in ['0','4','5']
                add(key,f'base_accept(s: {literal(stable(raw))})')
            elif key=='cli':
                argv,code,out,err=args
                data=b''.join(stable(arg)+b'\0' for arg in argv.split(','))
                add(key,f'cli_preflight_reply(args: {literal(data)},status: {code},reply: {literal(stable(out))},errors: {literal(stable(err))})')
    print(counts)
    text='\n'.join(tests)
    (work/'inputs.sha256').write_text(hashlib.sha256(text.encode()).hexdigest()+'\n')
    (work/'inputs_test.lsrk').write_text(text)
