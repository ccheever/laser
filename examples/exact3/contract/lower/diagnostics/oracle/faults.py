"""One independent fault per predicate or kind of repair."""
import re,subprocess
edits=[
(1,'event','a handler is named','a handlex is named'),
(2,'rename','renamed: flags>=4','renamed: flags>4'),
(2,'style','c==59 and depth==0','c==59 and depth!=0'),
(3,'tag','if html!=CL_NONE:', 'if false:'),
(4,'css','b"writing-mode"','b"writing-modE"'),
(5,'fragment','b"column-span"','b"column-spaN"'),
(6,'native','b"paddingHorizontal"','b"paddingHorizontaL"'),
(7,'migration','while target.len-i>=8','while target.len-i>800'),
(8,'edge','b"top|inset"','b"none|inset"'),
(9,'arms','var budget: u32=64','var budget: u32=0'),
(10,'declared','(flags&24)!=0','(flags&24)==0'),
(11,'unused','reached.at(c)==0 and d.read_u32_le','reached.at(c)!=0 and d.read_u32_le'),
(12,'literal','(cl_wl_x(d:, i:)&128)!=0','(cl_wl_x(d:, i:)&128)==0'),
(13,'cap','if count==20: break','if count==19: break'),
(14,'filter','if unused and cl_wl_is(d:, i:, s: b"lower-attr-value")','if false'),
(15,'a11y','requires a boolean literal','requires a number literal'),
(16,'clock','if x==1 and (y==1 or y==8)','if false'),
(16,'state','the persisted state','the saved state'),
(16,'priority','higher==CL_MAX_WARNINGS','higher>CL_MAX_WARNINGS'),
(17,'lookup','if op==17:\n    let name','if false:\n    let name'),
(18,'metadata','if meta.at(i)==0: break','if meta.at(i)!=0: break'),
(19,'back','this is the route','here is the route'),
(20,'header','if header or hidden','if hidden'),
(21,'schedule','if active.back!=0:', 'if false:'),
(22,'rank','n==CL_MAX_WARNINGS*4','n==CL_MAX_WARNINGS*3'),
(23,'distinct','if cl_same_diag(data: d, a: row, b: seen.at(j))','if false'),
(24,'refusal','op: 52, i: 0','op: 51, i: 0'),
(25,'site','if inherited==1 and cl_same','if inherited==0 and cl_same'),
(25,'theme','if exact and cl_wl_x(d:, i:)!=0: token=2','if false: token=2'),
(25,'leaf','depth>0 and (k==36','depth>4 and (k==36'),
(25,'repair','the same colour in light and dark','a different colour in light and dark'),
(26,'pair','x.rgb!=y.rgb','x.rgb==y.rgb'),
(26,'pair_space','let pair=value.take(bounds.hi).tail(bounds.lo)','let pair=value'),
(27,'short_circuit','request<17 and response==0','request<17 and response!=0'),
]
def variant(source, name, before, after):
    """Clone just the changed function and its callers up to the test.
    All other functions have one shared, unchanged definition. No seed
    calls a different seed. This amortizes the compiler's three builds.
    """
    bodies={}
    for m in re.finditer(r'(?m)^(?:pub )?(fn (cl_\w+)\([^\n]*\n(?:[ \t]+[^\n]*\n)+)',source):
        bodies[m[2]]=m[1]
    changed,=[fn for fn,body in bodies.items() if before in body and fn.startswith(("cl_diagnostics","cl_lint","cl_warnings_with_text_styles","cl_warnings_refusals_view"))]
    bodies[changed]=bodies[changed].replace(before,after,1)
    needed={changed}
    while True:
        pat=re.compile(r'\b('+'|'.join(sorted(needed))+r')\b')
        more={fn for fn,body in bodies.items() if pat.search(body)}
        if more==needed:break
        needed=more
    assert 'cl_diagnostics_batch' in needed,name
    return '\n'.join(pat.sub(r'\1_bad_'+name,body) for fn,body in bodies.items() if fn in needed)

def refuse(work,laser,source,raw,suite):
    pieces=[source]
    names=[]
    for op,name,before,after in edits:
        selected=''.join(l for l in raw.splitlines(True) if l.startswith(str(op)+'\t'))
        tests=suite(selected)
        pieces.append(variant(source+'\n'+tests,name,before,after))
        batch=re.findall(r'return cl_diagnostics_batch\((b".*?")\)',tests)
        assert batch
        pieces.append(f'pub fn test_cl_diagnostics_fault_{name}() -> bool:\n  facets no_gc, fuel')
        pieces.extend(f'  if cl_diagnostics_batch_bad_{name}({data})!=0: return false' for data in batch)
        pieces.append('  return true\n')
        names.append(name)
    (work/'faults.lsrk').write_text('\n'.join(pieces))
    p=subprocess.run([laser,'test','faults.lsrk','--pilot-fuel','200000000'],cwd=work,text=True,
                     stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/'faults.log').write_text(p.stdout)
    failed=re.findall(r'FAIL test_cl_diagnostics_fault_(\w+): pilot=Ok\(0\).*? 0 0`.*? 0 0`',p.stdout)
    if not p.returncode or sorted(failed)!=sorted(names):
        raise RuntimeError(f'Seeds without a three-arm rejection: {set(names)-set(failed)}\n'+p.stdout[-2200:])
    print('refused',len(failed),'independent seeds',flush=True)
    return names
