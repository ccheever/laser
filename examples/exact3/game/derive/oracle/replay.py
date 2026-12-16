"""Render only inputs and expected answers. Tables are independent of Rust Shape."""
from pathlib import Path
import struct
def lit(b):
    return 'b"'+''.join(f'\\x{i:02x}' for i in b)+'"'
def raw(s): return lit(bytes.fromhex(s))
M=2**32-1
# parent, kind, optional tag, flags and param
rows={"Identity":[(0,15),(0,4),(0,4)],
"packet.π":[(0,16),(0,17),(0,17,7,1),(2,11,4,5,M),(2,12,0,4,M),(4,1),
(0,17),(6,13,0,0,2),(7,9),(6,0),(6,14),(10,2),(0,17),(12,11,0,0,3),
(12,12,0,0,2),(14,2),(0,17,M,1),(16,12,0,4,M),(17,11,0,0,M)],
"Scalars":[(0,15)]+[(0,i) for i in [1,2,3,4,5,6,7,8,9,10,0]],
"version":[(0,15),(0,3,7,1),(0,0),(0,2)]}
from generated import generate
rows.update(generate()[0])
def records():
    tests=[Path("oracle/values.lsrk").read_text()]
    groups=[]
    prints=iter(["Idle","Text","Point","Fixed","Nested"])
    for line in Path("oracle/records.txt").read_text().splitlines():
        kind,*v=line.split()
        if kind=="S":
            groups.append((v,bytearray()))
        elif kind=="V":
            a,b=map(bytes.fromhex,v[-1].split(":"))
            groups[-1][1].extend(struct.pack("<IIIQIIII",*map(int,v[:-1]),len(a),len(b))+a+b)
        elif kind=="P":
            t,fp,vid=v
            name=lit("packet.π".encode())
            tests.append(f"""pub fn test_print_{t}() -> bool:
	let name={name}
	return gdr_print(name:, variant: b"{next(prints)}")=={fp} and gdr_variant(id: gdr_id(name), tag: {t})=={vid}
""")
        elif kind=="E":
            a,b,src,code,ty,tag,pos,*out=v
            defaults=b""
            if code=="0":
                defaults=b"\xff"*8+struct.pack("<IQI",8,0,M)
            tests.append(f"""pub fn test_evolve_{code}() -> bool:
	var retired: FixedArray[u32, 2]=fixed_new()
	retired[1]=8
	return gdr_evolution(a: {raw(a)}, b: {raw(b)}, src: {raw(src)}, want: {raw(''.join(out))}, defaults: {lit(defaults)}, retired: retired.as_slice().take({2 if defaults else 0}), code: {code}, ty: {ty}, tag: {tag}, pos: {pos})
""")
        else: raise ValueError(line)
    for idx,((name,wire,*metadata),cases) in enumerate(groups):
        table=rows[name]
        marks=list(map(int,metadata[0].split(','))) if metadata else [M]*len(table)
        tests.append(f"""pub fn test_generated_{idx}() -> bool:
	var rows: FixedArray[GdrField, {len(table)}]=fixed_new()
	var marks: FixedArray[u32, {len(table)}]=fixed_new()""")
        for i,row in enumerate(table):
            p,k,t,f,n=(row+(0,0,0))[:5]
            identity=f'gdr_id({lit(name.encode())})' if not i else 0
            tests.append(f'\trows[{i}]=GdrField(parent: {p}, kind: {k}, tag: {t}, flags: {f}, param: {n}, id: {identity})')
            tests.append(f'\tmarks[{i}]={marks[i]}')
        tests.append(f'\treturn gdr_vectors(rows: rows.as_slice(), wire: {raw(wire)}, expected: marks.as_slice(), cases: {lit(cases)})\n')
    return "\n".join(tests)+"\n"
if __name__=="__main__": print(records())
