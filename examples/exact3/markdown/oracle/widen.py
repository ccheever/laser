"""Specialize the canonical K parser for disjoint banks of zeroed u64 words.

Both checked-in modules use exactly this transform. The short bank list avoids
passing 128 descriptors between helpers on ordinary large requests. Keep the
u32 implementation for the small, reusable and streaming entry point.
"""
from source import files
from pathlib import Path
import re,sys
variants={'mw':8, 'mx':128}

def staged(src):
    """Same parser on str bytes already lent to K through md_stage.

    The host supplies byte counts and the sum of K's newline counts. Keep
    source at 128, leave eight lookahead words, then a counted argument and
    the two configuration documents. The directory and columns follow the
    same rules as the contiguous specialization.
    """
    def section(start,stop):
        i=src.index(start)
        return src[i:src.index(stop,i)]
    dims='n: u32, lines: u32, arg_len: u32, kind_len: u32, face_len: u32'
    init=section('fn md_init(', 'fn md_empty(')
    init=init.replace('s: Slice[u8], arg: Slice[u8]',dims)
    init=init[:init.index('\tif not md_valid')]+init[init.index('\tlet segments='):]
    init=init[:init.index('\t// Count actual')]+init[init.index('\tvar cols'):]
    init=init.replace('as_u64(arg.len)','arg_len+kind_len+face_len')
    init=init[:init.index('\tfor i in 0..<n:')]+init[init.index('\tlet last='):]
    init=init.replace('var t=padding','var t=padding+1+arg_len+kind_len+face_len')
    init=init[:init.index('\tlet pos=md_put')]+('\tw[MD_ARG]=padding\n\tw[padding]=arg_len\n\treturn 0\n\n')
    atoms=section('fn md_atoms(', 'fn md_config(').replace('data: Slice[u8]','a: u32, b: u32')
    atoms=atoms[:atoms.index('\tlet a=md_lit')]+atoms[atoms.index('\tvar i=md_white'):]
    req=src[src.index('@export_abi\npub fn md_request('):]
    req=req.replace('s: Slice[u8], arg: Slice[u8], kinds: Slice[u8], faces: Slice[u8]',dims)
    req=req[:req.index('\tif op==10')]+('\tif op==10 and n>2048:\n\t\tif w.len<3: return 1\n\t\tw[MD_TOP]=3\n\t\tw[MD_RESULT]=3\n\t\treturn 0\n'
         '\tlet error=md_init(op:, n:, lines:, arg_len:, kind_len:, face_len:, edit w:)\n\tif error!=0: return error\n'
         '\tlet first=MD_TEXT+n+9\n\tlet k=first+arg_len\n\tlet f=k+kind_len\n')+req[req.index('\tlet configured='):]
    req=req[:req.index('\tif op==0:')]+'\tif op==0: return 3\n'+req[req.index('\tif op>=39'):]
    req=req.replace('arg.len','arg_len').replace('arg[i]','w[first+i]').replace('kinds.len','kind_len').replace('faces.len','face_len')
    req=req.replace('md_atoms(data: kinds,','md_atoms(a: k, b: f,').replace('md_atoms(data: faces,','md_atoms(a: f, b: f+face_len,')
    # A real source offset may now equal the old u32 sentinel.
    segments=section('fn md_segments(', 'fn md_provider(')
    segments=segments.replace('n: 4294967295','n: 0xffffffffffffffff')
    # Only non-ASCII Offsets builds a checked u32 prefix sum. With ASCII
    # Rust searches in bytes and casts just the published endpoints.
    project="""@export_abi
pub fn mp_offset(units: u32, bytes: u32) -> u32:
	facets no_gc, fuel
	let value=units&0xffffffff
	if units!=bytes and units>0xffffffff: return value|0x100000000
	return value

fn md_to8(u: u32, w: Slice[u32]) -> u32:
	facets no_gc, fuel
	let n=w[MD_END]-MD_TEXT
	if u==0xffffffffffffffff: return w[MD_END]
	if w[54]!=0: return MD_TEXT+md_min(a: n, b: u)
	// Match the partition_point probes even for a wrapped table.
	var left=MD_TEXT
	var size=n+1
	while size>1:
		let half=size/2
		let mid=left+half
		if w[w[MD_COL_U]+mid]<u: left=mid
		size-=half
	if left<w[MD_END] and w[w[MD_COL_U]+left]<u: left+=1
	return left

"""
    init=init.replace('w[w[MD_COL_U]+k]=u','w[w[MD_COL_U]+k]=u&0xffffffff')
    init=init.replace('w[w[MD_COL_U]+last]=u','''let endUnit=mp_offset(units: u, bytes: n)
		w[w[MD_COL_U]+last]=endUnit&0xffffffff
		w[54]=md_bit(x: u==n)
		w[55]=endUnit>>32''')
    # Only the public Range is u32. Rust String byte counts use usize.
    values=Path('values.lsrk').read_text().replace('n>429496729 or (n==429496729 and d>5)',
            'n>1844674407370955161 or (n==1844674407370955161 and d>5)')
    return project+init+atoms+segments+values+req

def wide(n,parts=False):
    def banks(edit,decl=False):
        return ', '.join(edit+'z'+str(i)+(':' if not decl else ': Slice[u64]') for i in range(n))
    def subst(s):
        return re.sub(r'\b(edit )?w:( Slice\[u64\])?',lambda m:banks(m[1] or '',m[2]),s)
    def reads(s):
        while 'w[' in s:
            i=s.rindex('w[')
            j=s.index(']',i)
            s=s[:i]+'md_get(i: '+s[i+2:j]+', w:)'+s[j+1:]
        return s
    src='\n'.join(Path(f+'.lsrk').read_text() for f in files[2:-1] if f not in ['stream','unicode'])
    # No speculation or windowing here. This is the full-document path.
    src=src[:src.index('if s.len>0 and arg.len')]+src[src.index('let error=md_init'):src.index('// A non-indented')]
    src=src[:src.index('// Directory, source')]+src[src.index('// Directory values'):]
    src=src.replace('@export_abi\npub fn md_', 'fn md_').replace('fn md_request(', '@export_abi\npub fn md_request(')
    src=src.replace('\tfor i in last..<t:\n\t\tw[i]=0\n','').replace(' and words<=4294967295','')
    if parts: src=staged(src)
    src=src.replace("let kind=1<<","let kind: u64=1<<")
    src=src.replace('MD_ALPHA.read_u32_le(m*4)','as_u64(MD_ALPHA.read_u32_le(as_u32(m*4)))').replace('f32_to_bits(x)','as_u64(f32_to_bits(x))')
    src=re.sub(r'\bu32\b','u64',src.replace('as_u32(', 'as_u64(')).replace('read_u32_le(as_u64','read_u32_le(as_u32')
    src=src.replace('w.len','md_capacity(w:)')
    src=re.sub(r'(\w+\.len)',r'as_u64(\1)',src)
    src=re.sub(r'\b(s|pat|arg|data)\[([^]]+)\]',r'\1[as_u32(\2)]',src)
    # Counted loops use u32 in K. Snapshot both endpoints and increment
    # before the body to preserve continue as well as break.
    # After applying edits a UTF-16 endpoint can exceed the input length.
    # Rust publishes each endpoint as u32 even in a 64-bit process.
    assert parts or src.count('\treturn u\n')==1
    src=src.replace('\treturn u\n','\treturn as_u64(as_u32(u))\n')
    lines=[]
    for k,l in enumerate(src.splitlines()):
        if m:=re.match(r'^(\t+)for (\w+) in (.*)\.\.<(.*):$',l):
            t,v,a,b=m.groups()
            lines.extend([f'{t}var at{k}: u64={a}',f'{t}let end{k}: u64={b}',f'{t}while at{k}<end{k}:',f'{t}\tlet {v}=at{k}',f'{t}\tat{k}+=1'])
        else:
            l=re.sub(r'^(\s*(?:if .*: )?)w\[(.+?)\]=(?!=)(.+)',r'\1let _=md_store(i: \2, x: \3, edit w:)',l)
            lines.append(l)
    body=subst(reads('\n'.join(lines)))
    if parts:
        body=body.replace('md_', 'mx_')
        for f in ['init','atoms','segments','request','to8','read','read_text','styled','materialized']:
            body=body.replace('mx_'+f+'(', 'mp_'+f+'(')
        return body.rstrip()+'\n'
    buf=subst('fn md_capacity(w: Slice[u64]) -> u64:\n\tfacets no_gc, fuel\n\treturn ')+'+'.join(f'as_u64(z{i}.len)' for i in range(n))+'\n'
    for write in [True,False]:
        buf+='\n'+subst('fn md_store(i: u64, x: u64, edit w: Slice[u64]) -> u64:' if write else 'fn md_get(i: u64, w: Slice[u64]) -> u64:')+'\n\tfacets no_gc, fuel\n'
        # A short final bank may be followed only by empty slices.
        buf+='\tlet width=as_u64(z0.len)\n\tif i<width:\n'
        buf+=('\t\tz0[as_u32(i)]=x\n\t\treturn i\n' if write
              else '\t\treturn z0[as_u32(i)]\n')
        buf+='\tlet bank=i/width\n\tlet j=as_u32(i%width)\n'
        for i in range(1,n):
            buf+=f'\tif bank=={i}:\n'
            p=f'z{i}[j]'
            buf+='\t\t'+(p+'=x\n\t\treturn i' if write else 'return '+p)+'\n'
        buf+='\treturn 0\n'
    return (buf+'\n'+body).replace('md_', 'mw_').replace('mw_valid','md_valid').rstrip()+'\n'
def joined_wide(name):
    base=Path('vendor/base/text.lsrk').read_text().replace('@export_abi\npub fn','fn')
    return '\n'.join([base,Path('offsets.lsrk').read_text(),Path('unicode.lsrk').read_text(),
                       Path(f'wide/{name}.lsrk').read_text()]) + (Path('wide/mp.lsrk').read_text() if name=='mx' else '')

def generate(write=False):
    for name,n in [*variants.items(),('mp',variants['mx'])]:
        path=Path(f'wide/{name}.lsrk')
        expected='// Generated by oracle/widen.py --write. Supply fresh zeroed banks.\n'
        expected+=wide(n,True) if name=='mp' else wide(n).replace('mw_',name+'_')
        if write:
            path.write_text(expected)
        if path.read_text()!=expected:
            raise ValueError(f'{path} differs from the canonical K parser')

if __name__=='__main__':
    generate(sys.argv[1:]==['--write'])
