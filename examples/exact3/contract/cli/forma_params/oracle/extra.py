def tests(oracle,literal):
    body=(oracle/'extra.lsrk').read_text()
    def string(x):return literal(bytes.fromhex(x))
    cases=[]
    for line in (oracle/'extra.tsv').read_text().splitlines():
        kind,*xs=line.split('\t')
        if kind=='diag':
            b,x,y,col,file,shown,message,located=xs
            present=file!='-'
            if not present:file=b'd.forma'.hex()
            cases.append(f'cli_fp_diag_case(b: {string(b)},line: {x},expected: {y},col: {col},file: {string(file)},present: {str(present).lower()},shown: {string(shown)},message: {string(message)},located: {string(located)})')
        elif kind=='shown':
            b,x,y=map(string,xs)
            cases.append(f'cli_fp_shown_case(data: {b},message: {x},expected: {y})')
        elif kind=='hide':
            x,y=xs
            cases.append(f'cli_hide({string(x)})=={y}')
        elif kind=='alias':
            b,y=xs
            assert y.startswith("=")
            y=y[1:]
            expected=bytes(int(i) for i in y.split(',') if i)
            cases.append(f'cli_fp_alias_case(b: {string(b)},expected: {literal(expected)})')
        else: raise ValueError(kind)
    for i in range(0,len(cases),8):
        body+=f'\n@export_abi\npub fn test_cli_fp_extra_{i}() -> bool:\n'
        for x in cases[i:i+8]:body+=f'\tif not ({x}): return false\n'
        body+='\treturn true\n'
    return body+selection(literal)+fallback(literal)

# Private selection tests. Model the loader's admitted string and list loans.
class Packet:
    def __init__(self,n):
        self.buf=bytearray(4*n)
    def row(self,*fields):
        import struct
        i=len(self.buf)
        self.buf.extend(struct.pack('<'+'I'*len(fields),*fields))
        return i
    def ids(self,items):
        return self.row(len(items),*items)
    def string(self,s):
        b=s.encode()
        i=self.row(len(b))
        self.buf.extend(b)
        return i
    def strings(self,ss):
        return self.ids([self.string(s) for s in ss])
    def finish(self,*fields):
        import struct
        struct.pack_into('<'+'I'*len(fields),self.buf,0,*fields)
        return self.buf

def selection(literal):
    body='\n@export_abi\npub fn test_cli_fp_select() -> bool:\n'
    for names,y in [([], -2),(['x','ab'], -2),(['a','t'],-1),(['t','b'],-1),(['x','b','a'],1),(['a','b'],0),(['a'],0)]:
        p=Packet(3)
        b=p.finish(p.string('t'),p.strings(['a','b']),p.strings(names))
        body+=f'\tif cli_motion_sites({literal(b)})!={y}: return false\n'
    for names,y in [([], -1),(['icon'],1),(['icon','brand'],0),(['symbol:param.x'],3),(['symbol:t'],3),(['symbol:r'],2),(['param.x','t','symbol','symbol:','symbol.x','symbol:wrong','symbol:param.'], -1),(['symbol:param.x','icon'],1)]:
        p=Packet(4)
        pp=[p.row(p.string(i),p.string(n),p.string(t)) for i,n,t in [('i','y','r'),('i','x','t'),('j','x','wrong')]]
        b=p.finish(p.string('i'),p.strings(['brand','icon']),p.ids(pp),p.strings(names))
        body+=f'\tif cli_icon_sites({literal(b)})!={y}: return false\n'
    p=Packet(4)
    b=p.finish(p.string('i'),p.ids([]),p.ids([p.row(p.string('i'),p.string(''),p.string('unused'))]),p.strings(['symbol:param.']))
    body+=f'\tif cli_icon_sites({literal(b)})!=0: return false\n'
    return body+'\treturn true\n'

def fallback(literal):
    p=Packet(3)
    b=p.finish(p.ids([]),p.ids([]),p.ids([p.row(2,3,0,p.string('file'))]))
    return f"""
@export_abi
pub fn test_cli_fp_fallback() -> bool:
	let b={literal(b)}
	var pos: FixedArray[u32,2]=fixed_new()
	var dst: FixedArray[u8,4]=fixed_new()
	if cli_relocate(b:,line: 536870912,col: 9,edit pos: pos.as_mut_slice(),edit dst: dst.as_mut_slice().take_mut(3))!=-1: return false
	if cli_relocate(b:,line: 536870912,col: 9,edit pos: pos.as_mut_slice(),edit dst: dst.as_mut_slice())!=4: return false
	return dst.as_slice().eq_at(0,b"file") and pos[0]==2 and pos[1]==3
"""
