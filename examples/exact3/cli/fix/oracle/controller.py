import json
from order import transfers
from replay import lit
from struct import unpack_from


def vectors(oracle):
    inputs=[]
    groups=[]
    for line in (oracle/'record-cases.jsonl').read_text().splitlines():
        src,fields=json.loads(line)
        inputs.append((len(src),fields,fields[1:5] if not fields[0] else [0]*4))
    for row in json.loads((oracle/'schedule.json').read_text())[0]:
        packet=transfers(row)[3]
        n=unpack_from('<I',packet)[0]
        at=4
        requests=[]
        for _ in range(n):
            count,first=unpack_from('<II',packet,at)
            end=at+4+count*4
            requests.append([first,at+4,count,end])
            at=end
        groups.append((list(packet),requests))
    return [inputs,groups]


def replay(oracle):
    inputs,groups=vectors(oracle)
    tests=[]
    for i,(size,fields,expected) in enumerate(inputs):
        stores='\n'.join(f'\tdata[{j}]={x}' for j,x in enumerate(fields))
        a,b,c,d=expected
        tests.append(f'''pub fn test_xcli_selected_{i}() -> bool:
	var data: FixedArray[u32,8]=fixed_new()
{stores}
	let r=xcli_fix_selection(size: {size},selection: data.as_slice())
	return r.first=={a} and r.end=={b} and r.argv=={c} and r.stop=={d}''')
    for i,(packet,requests) in enumerate(groups):
        tests.append(f'''pub fn test_xcli_requests_{i}() -> bool:
	let packet={lit(bytes(packet))}
	var s=xcli_fix_decisions(packet:)
	if s.groups!={len(requests)} or s.at!=4 or s.done!=0: return false''')
        for j,(first,items,count,end) in enumerate(requests):
            tests.append(f'''	let r{j}=xcli_fix_request(edit s:,packet:,completed: {j})
	if r{j}.first!={first} or r{j}.items!={items} or r{j}.count!={count} or r{j}.end!={end}: return false
	if s.done!={j+1} or s.at!={end}: return false''')
        tests.append(f'\treturn xcli_fix_request(edit s:,packet:,completed: {len(requests)}).count==0')
    return '\n'.join(tests)+'\n'
