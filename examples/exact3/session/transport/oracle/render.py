from pathlib import Path


def lit(raw):
    return 'b"'+''.join('\\x%02x'%c for c in raw)+'"'


def replay():
    lines=Path("oracle/paths.txt").read_text().splitlines()
    ident,default=lines[0].split()
    output=[]
    def case(i,call,expected):
        n=len(expected)
        output.append(f"""pub fn test_ses_transport_path_{i}() -> bool:
	var buf: FixedArray[u8, 256]=fixed_new()
	if {call}, edit dst: buf.as_mut_slice().take_mut({n-1}))!=-1: return false
	if {call}, edit dst: buf.as_mut_slice().take_mut({n}))!={n}: return false
	return buf.as_slice().eq_at(0,b"{expected}")
""")
    case("id",'ses_id(path: b"/"',ident)
    case("default",'ses_default_dir(app: b"/", resolved: b"/"',default)
    for i,line in enumerate(lines[1:]):
        raw,name=line.split(" ")
        temp=["","/","tmp","tmp/"][i%4]
        case(i,f'ses_socket(path: {lit(bytes.fromhex(raw))}, temp: b"{temp}"',
             temp+('/' if temp=='tmp' else '')+name)
    return '\n'.join(output)
