import re, subprocess
edits=[
    (2,'padding_count','for k in 0..<5:', 'for k in 0..<4:'),
    (16,'drag_order','i: direct, skip: true', 'i: direct, skip: false'),
    (12,'drag_stream','var stream=cl_wl_sub(d:, i:, kind: 76)','var stream=cl_wl_sub(d:, i:, kind: 75)'),
    (1,'line_height','>=CL_WL_IMPLAUSIBLE','>CL_WL_IMPLAUSIBLE'),
    (2,'width','==100.0 and cl_wl_inset','!=100.0 and cl_wl_inset'),
    (3,'container','if grid:', 'if not grid:'),
    (4,'scroll_bound','if scroll==2 and flex.grow==2','if scroll==2 and flex.grow==1'),
    (5,'fixed_beside','<=48.0','<48.0'),
    (7,'text_width','if limit>0.0','if limit>=0.0'),
    (6,'geometry','if near!=0:', 'if near==0:'),
    (8,'own_list','if cl_wl_walk(d:, i: i): return arg==0', 'if cl_wl_walk(d:, i: i): return arg!=0'),
    (8,'rows','if cl_wl_kind(d:, i: i)!=4: continue', 'if cl_wl_kind(d:, i: i)==4: continue'),
    (13,'axis','if v==2: v=cl_wl_axis_word','if v==1: v=cl_wl_axis_word'),
    (11,'transform','if not competing or cl_wl_seen','if competing or cl_wl_seen'),
    (12,'drag','if not plain:', 'if plain:'),
    (14,'refs','o[0]=as_u8(known)','o[0]=as_u8(1-known)'),
    (15,'last','if a==0: return 0\n    return cl_wl_word', 'if a!=0: return 0\n    return cl_wl_word'),
    (11,"reads","if pos==0 or node==id:", "if true:"),
    (8,"lookup","if outer==0 or cl_wl_path_eq", "if outer!=0 or cl_wl_path_eq"),
    (1,"tree","if d.len<48 or cl_wl_kind", "if d.len>=48 or cl_wl_kind"),
    (1,"dispatch","if op==1: return cl_warnings_line_height","if op!=1: return cl_warnings_line_height"),
]

def variant(source, name, before, after):
    """Clone just the changed function and its callers up to the test.
    All other functions have one shared, unchanged definition. No seed
    calls a different seed. This amortizes the compiler's three builds.
    """
    bodies={}
    for m in re.finditer(r'(?m)^(?:pub )?(fn (cl_\w+)\([^\n]*\n(?:[ \t]+[^\n]*\n)+)',source):
        bodies[m[2]]=m[1]
    changed,=[fn for fn,body in bodies.items() if before in body]
    bodies[changed]=bodies[changed].replace(before,after,1)
    needed={changed}
    while True:
        pat=re.compile(r'\b('+'|'.join(sorted(needed))+r')\b')
        more={fn for fn,body in bodies.items() if pat.search(body)}
        if more==needed:break
        needed=more
    assert 'cl_wl_batch' in needed,name
    return '\n'.join(pat.sub(r'\1_bad_'+name,body) for fn,body in bodies.items() if fn in needed)

def refuse(work,laser,source,raw,suite):
    pieces=[source]
    names=[]
    for op,name,before,after in edits:
        selected=''.join(l for l in raw.splitlines(True) if l.startswith(str(op)+'\t'))
        tests,_=suite(selected)
        pieces.append(variant(source+'\n'+tests,name,before,after))
        batch=re.findall(r'return cl_wl_batch\((b".*?")\)',tests)
        assert batch
        pieces.append(f'pub fn test_cl_wl_fault_{name}() -> bool:\n  facets no_gc, fuel')
        pieces.extend(f'  if not cl_wl_batch_bad_{name}({data}): return false' for data in batch)
        pieces.append('  return true\n')
        names.append(name)
    (work/'faults.lsrk').write_text('\n'.join(pieces))
    p=subprocess.run([laser,'test','faults.lsrk','--pilot-fuel','200000000'],cwd=work,text=True,
                     stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/'faults.log').write_text(p.stdout)
    failed=re.findall(r'FAIL test_cl_wl_fault_(\w+): pilot=Ok\(0\).*? 0 0`.*? 0 0`',p.stdout)
    if not p.returncode or sorted(failed)!=sorted(names):
        raise RuntimeError(f'Seeds without a three-arm rejection: {set(names)-set(failed)}\n'+p.stdout[-2200:])
    print('refused',len(failed),'independent seeds',flush=True)
    return names
