import os
from pathlib import Path
import subprocess

s = Path(os.environ["S"])
src = (s / "collection.lsrk").read_text()
seeds = [
    ("v==CA_SIGN: return", "v==CA_SIGN and false: return"),
    ("if r.pos!=r.end: return ca_fail", "if false: return ca_fail"),
    ("if text and not ca_utf8(raw)", "if false"),
    ("if scale>=0:\n\t\tif n!=1", "if scale>0:\n\t\tif n!=1"),
    ("if initial==48", "if initial==49"),
    ("0x6a09e667", "0x6a09e666"),
    ("number==0", "number==3"),
    ("return d.local", "return not d.local"),
    ("h[p]<h[selected]", "h[p]>h[selected]"),
    ("v<=r.written", "v<r.written"),
]
for i, (old, new) in enumerate(seeds):
    if i<3:
        paths="types lib wire records remedy ports_tests"
    elif i<5:
        paths="types number number_tests"
    elif i==5:
        paths="lib digest"
    else:
        paths="types lib evolution evolution_tests"
    src="\n".join(Path(x+".lsrk").read_text() for x in ("vendor/base/text "+paths).split())
    assert src.count(old) == 1, old
    path = s / "mutant.lsrk"
    path.write_text(src.replace(old,new))
    r = subprocess.run([os.environ["LASER"], "test", path], capture_output=True,text=True)
    log = r.stdout + r.stderr
    (s / f"mutation{i}.log").write_text(log)
    assert r.returncode and "test_ca_" in log and "FAIL" in log, log[:500]

# These seeds use a harvested witness, including the reference status.
from index import rows
extra=[
    (8,0,"if tag==2: bits=bits^CA_SIGN","if tag==2: bits=bits",lambda b:b[13]==2),
    (6,112,"if missing<4294967296","if missing<1",lambda b:True),
    (22,12,"if ca_cmp(h:, a: id, b: as_u32(h[seen+1+j]))==0","if false",lambda b:True),
    (32,213,"if index!=0 and not ca_remember","if index>20 and not ca_remember",lambda b:len(b)<4096),
]
extra.extend([
    (53,0,"checks+=1\n\t\tif cmp==0","checks+=m.count\n\t\tif cmp==0",lambda b:True),
    (53,0,"m.moves=m.moves+as_u64(moved)\n\th[p+1+2*index]","m.moves=m.moves+as_u64(m.count-index)\n\th[p+1+2*index]",lambda b:int.from_bytes(b[13:17],"little")==512),
    (54,0,"if not ca_prefix_matches(h:, key: k, prefix:): continue","if false: continue",lambda b:True),
    (55,0,"h[p+3]=(as_u64(v[2])<<32)|as_u64(v[3])","h[p+3]=0",lambda b:True),
    (56,113,"local!=(size!=n)","false",lambda b:b[13:13+int.from_bytes(b[1:5],"little")].endswith(bytes([1,0,0,0,0]))),
    (61,211,"fields+=1","fields+=2",lambda b:len(b)<4096),
    (62,0,"declare source $0 once","declare source $0 twice",lambda b:b[13]==101),
    (62,0,"edit has $0 writes","edit has $0 rows",lambda b:int.from_bytes(b[13:17],"little")==310),
    (40,6,"o.blocked=309","o.blocked=0",None),
    (40,11,"last and epoch==o.epoch and counter==o.counter","false",None),
    (40,14,"if tag==0 and ca_retained","if tag==9 and ca_retained",None),
    (40,24,"not o.stored or (o.seq==0)==o.last","false",None)
])
histories=[]
for code,b in rows():
    if code==40:histories.append(bytearray())
    if 40<=code<=47:histories[-1].extend(b)
for i,(op,err,old,new,choose) in enumerate(extra,len(seeds)):
    data=histories[err] if op==40 else next(b for code,b in rows() if code==op and int.from_bytes(b[5:9],"little")==err and choose(b))
    literal=''.join('\\x%02x'%x for x in data)
    body=(s/('collection.lsrk' if op>60 else 'packet-base.lsrk')).read_text()
    assert body.count(old)==1,old
    path=s/'mutant.lsrk'
    path.write_text(body.replace(old,new)+f'\npub fn test_ca_seed() -> bool:\n\treturn ca_vector_test(b"{literal}")\n')
    r=subprocess.run([os.environ['LASER'],'test',path],text=True,capture_output=True)
    log=r.stdout+r.stderr
    (s/f'mutation{i}.log').write_text(log)
    assert r.returncode and 'FAIL test_ca_seed:' in log, (i,old,log[:500])
    print(i,old.splitlines()[0],flush=True)
print(len(seeds)+len(extra),"mutants killed")
