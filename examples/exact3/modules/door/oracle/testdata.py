"""Build K tests from the recorded answers and explicit boundary cases."""
import struct, json
from pathlib import Path

def vectors(raw):
    tests = {}
    cases = {}
    for line in raw.splitlines():
        if line.startswith('observe '):
            continue
        if line.startswith('message '):
            _,code,reason=line.split(' ',2)
            n,m=(17,16) if code=='3' else (1,0)
            literal=''.join(f'\\x{x:02x}' for x in reason.encode())
            tests['message'+code] = f'@export_abi\npub fn test_message{code}() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8,256]=fixed_new()\n\tlet n=door_reason(code: {code},n: {n},m: {m},a: b"@exact/demo",b: b"outerRetained",c: b"limit",edit dst: dst.as_mut_slice())\n\tif n!={len(reason.encode())}: return false\n\treturn dst.as_slice().eq_at(0,b"{literal}")\n'
        elif line.startswith(('path ', 'url ')):
            name,ok,raw_input = line.split(' ',2)
            key = name+str(sum(n.startswith(name) for n in tests))
            literal = ''.join(f'\\x{x:02x}' for x in raw_input.encode())
            if name=='path':
                call = f'door_path(prefix: b"app:/allowed",raw: b"{literal}",edit dst: dst.as_mut_slice())'
            else:
                call = f'door_origin(raw: b"{literal}",scheme: b"https",host: b"api.example",port: 443)'
            tests[key] = f'@export_abi\npub fn test_{key}() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8,128]=fixed_new()\n\treturn {call}=={ok}\n'
        elif line.startswith('origin '):
            name,x,result = line.split()
            tests[name+x] = f'@export_abi\npub fn test_{name}_{x}() -> bool:\n\tfacets no_gc\n\treturn door_interactive({x})=={result}\n'
        elif line.startswith('case '):
            case = line.split()[1]
            cases[case] = bytearray()
        else:
            op,expected,values = line.split(' ',2)
            args = json.loads(values)
            cases[case] += struct.pack('<BB'+'Q'*(len(args)+1),int(op),len(args),*args,int(expected))
    for line in Path('oracle/diagnostics.tsv').read_text().splitlines():
        code,expected=line.split('\t')
        n=4609434218613702656 if code=='40' else 17
        tests['format'+code]=f"""@export_abi
pub fn test_format{code}() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8,256]=fixed_new()
	let n=door_reason(code: {code},n: {n},m: 16,a: b"a",b: b"b",c: b"c",edit dst: dst.as_mut_slice())
	if n!={len(expected)}: return false
	return dst.as_slice().eq_at(0,b"{expected}")
"""
    return tests,cases
