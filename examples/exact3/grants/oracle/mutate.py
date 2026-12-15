"""Apply one source mutation and demand a real vector failure on laser test."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import os,re,subprocess,sys
from audit import audit
S=Path(os.environ['GR_WORK'])
tests=(S/'test.lsrk').read_text()
cases=Path('oracle/mutations.tsv').read_text().splitlines()
modules={name:Path(name+'.lsrk').read_text() for name in Path('order').read_text().split()}

def focused(source,tag):
    # Select the tag's unmodified batches. Drop other dispatch branches
    # and then unreachable functions to keep mutant rebuilds small.
    pattern=r'(?ms)^pub fn test_gr_(?!'+tag+r'_\d+\().*?(?=^pub fn test_gr_|\Z)'
    source=re.sub(pattern,'',source)
    idx=int(re.search(r'return gr_replay\(id: (\d+),',source)[1])
    def trim(match):
        cond=match[1]
        # This tiny grammar accepts only integer comparisons on the tag.
        assert re.fullmatch(r'id[>=<]+\d+(?: (?:and|or) id[>=<]+\d+)*',cond),cond
        def compare(expr):
            op,val=re.fullmatch(r'id([>=<]+)(\d+)',expr).groups()
            return {'==':idx==int(val),'>=':idx>=int(val),'<=':idx<=int(val)}[op]
        return match[0] if any(all(compare(e) for e in part.split(' and ')) for part in cond.split(' or ')) else ''
    start=source.index('fn gr_check_vector(')
    end=source.index('fn gr_replay(',start)
    body=re.sub(r'(?m)^\tif (id[^:\n]*):[^\n]*\n(?:\t\t[^\n]*\n)*',trim,source[start:end])
    source=source[:start]+body+source[end:]
    vendor,source=(source[:source.index("record gr_")],source[source.index("record gr_"):])
    data=re.findall(r'(?m)^const gr_(?:UCD|COMPOSE|EXPANSION):.*$',source)
    source=re.sub(r'(?m)^const gr_(?:UCD|COMPOSE|EXPANSION):.*$','',source)
    # Constants do not belong to the preceding function. Keeping that
    # function without its callees used to leave unresolved K calls.
    constants=re.findall(r'(?m)^const gr_.*$',source)
    source=re.sub(r'(?m)^const gr_.*$','',source)
    blocks=re.split(r'(?m)(?=^(?:pub )?fn \w+\()',source)
    funcs={re.match(r'(?:pub )?fn (\w+)\(',b)[1]:b for b in blocks[1:]}
    keep=set()
    pending=[k for k in funcs if k.startswith('test_gr_')]
    while pending:
        k=pending.pop()
        if k in keep:continue
        keep.add(k)
        pending.extend(x for x in re.findall(r'\b(gr_\w+)\(',funcs[k]) if x in funcs)
    if 'gr_ucd_row' not in keep: data=[]
    return vendor+'\n'.join(data+constants)+'\n'+blocks[0]+''.join(b for k,b in funcs.items() if k in keep)

def check_one(pair):
    i,line=pair
    name,src,dst,tag=line.split('\t')
    body=modules[name]
    assert src in body,(name,src)
    candidate=tests.replace(body,body.replace(src,dst,1),1)
    assert candidate!=tests
    p=S/f'mut{i}.lsrk'
    reduced=focused(candidate,tag)
    audit(reduced,verbose=False)
    p.write_text(reduced)
    result=subprocess.run([os.environ['LASER'],'test',str(p),'--target=native64'],capture_output=True,text=True)
    log=result.stdout+result.stderr
    (S/f'mut{i}.log').write_text(log)
    hit=re.search('FAIL test_gr_'+tag+r'_\d+.*',log)
    msg=hit[0] if hit else log
    mismatch=re.search(r'FAIL (test_gr_\w+): pilot=Ok\(([1-9]\d*)\) arm1=`\1 0 \2` arm2=`\1 0 \2`',msg)
    return i,tag,msg[:160],bool(result.returncode and mismatch)

# Each process has its own input path and log. Keep output in seed order.
selected=[(i,line) for i,line in enumerate(cases,1) if not sys.argv[1:] or str(i) in sys.argv[1:]]
fail=[]
with ThreadPoolExecutor(max_workers=min(2,int(os.environ.get('CARGO_BUILD_JOBS','1')))) as pool:
    for i,tag,msg,ok in pool.map(check_one,selected):
        print(i,tag,msg,flush=True)
        if not ok:fail.append(i)
if fail:sys.exit('mutations not rejected by assertions '+str(fail))
