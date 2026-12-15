import json
from struct import pack
from replay import lit

def words(*items):
    return pack('<'+'I'*len(items),*items)

def string(text):
    b=text.encode()
    return words(len(b))+b

def transfers(row):
    roots,dry,links,names,outcomes,_,_=row
    s=json.dumps(roots,separators=(',',':'),ensure_ascii=False).encode()
    expected=words(len(links))+b''.join(words(*v) for v in links)
    expected+=words(len(names))+b''.join(words(*v[:4]) for v in names)
    g=words(len(names))+b''.join(words(v[3])+string(v[5]) for v in names)
    # Form an index of the identities the Rust oracle actually decided.
    batches={}
    for i,(v,result) in enumerate(zip(names,outcomes)):
        if v[3]!=0:
            assert result[2]=='skipped' and 'not-machine-applicable' in result[3]
        else:
            batches.setdefault(v[5],[]).append(i)
    answer=words(len(batches))
    group={}
    for i,(name,members) in enumerate(batches.items()):
        answer+=words(len(members),*members)
        group[name]=i+1
    answer+=words(len(names))
    for name,result in zip(names,outcomes):
        if name[3]==0:answer+=words(group[name[5]])
        else:answer+=words(0)+string(result[4])
    return s,expected,g,answer

def replay(oracle):
    out=[(oracle/'order.lsrk').read_text()]
    rows,paths=json.loads((oracle/'schedule.json').read_text())
    for i,row in enumerate(rows[::2]):
        s,expected,g,batches=map(lit,transfers(row))
        out.append(f"""pub fn test_xcli_order_{i}() -> bool:
	facets fuel
	return xcli_f_order_test(s: {s}, expected: {expected}, g: {g}, batches: {batches})""")
    for i,row in enumerate(paths):
        cwd,written,path,missing=map(lit,row)
        out.append(f"""pub fn test_xcli_join_{i}() -> bool:
	facets fuel
	return xcli_f_path_test(cwd: {cwd}, written: {written}, path: {path}, missing: {missing})""")
    return '\n'.join(out)+'\n'

def check_files(run,oracle,w,source):
    import shutil
    original=(source.parent/'fix.rs').read_text()
    (w/'schedule_stock.rs').write_text(original[original.index('fn identity('):original.index('pub fn run(')])
    shutil.copy(oracle/'adapter/schedule.rs',w)
    shutil.copy(oracle/'drive.rs',w)
    for name,flags in [('stockdrive',[]),('kdrive',['--cfg','typed','-L','.','-lstatic=manual'])]:
        run.link(w/'drive.rs',name,*flags)
        text=run.run(w/name)
        assert text.encode()==(oracle/'schedule.json').read_bytes(),name
        rows,paths=json.loads(text)
        run.report[name]=dict(schedules=len(rows),paths=len(paths))
    print('Compared',run.report['kdrive'],flush=True)

def mutations(run,body,tests):
    from batch import refuse
    seeds=[
        ('root parent','parent=order[3*i+1]+1','parent=order[3*i+1]','order_9'),
        ('edit ordinal','x: index)','x: index+1)','order_5'),
        ('file ordinal','x: j)\n\t\t\t\txcli_p_u','x: j+1)\n\t\t\t\txcli_p_u','order_3'),
        ('level','x: code)','x: 0)','order_4'),
        ('empty record','x: n)\n\tfor i in 0..<n:\n\t\tvar parent','x: n+1)\n\tfor i in 0..<n:\n\t\tvar parent','order_0'),
        ('machine only','if level!=0: continue','if level==0: continue','order_5'),
        ('link members','w[last*6+4]=i','w[last*6+4]=n','order_6'),
        ('result index','w[at+5]=w[first+5]','w[at+5]=0','order_9'),
        ('advice','level: w[i*6+1]+1','level: w[i*6+1]','order_4'),
        ('absolute name','written[0]!=47','written[0]==47','join_1'),
        ('dot removal','if reply==0:','if reply==2:','join_2'),
        ('opaque path','s: resolved)','s: written)','join_3'),
    ]
    return refuse(run,body,tests,['schedule'],seeds,12)
