"""Preserve operation order per table even if Cargo shuffles test processes."""
from collections import Counter, defaultdict
from pathlib import Path
import struct
from workspace import API, OUT, method, mirror, suite


def install(src):
    with (src/"la_trace.rs").open("a") as f:
        f.write("\n"+(API/"oracle/storage/trace.rs").read_text())
    path=src/"lib.rs"
    path.write_text(method(path.read_text(),"write","let previous=self.0;",
                           "crate::la_trace::hash_write(previous,self.0,bytes);"))
    export="pub use hashbrown::{HashMap, HashSet};"
    assert path.read_text().count(export)==1
    path.write_text(path.read_text().replace(export,(API/"oracle/storage/trace_map.rs").read_text()))
    path=src/"pages.rs"
    s=path.read_text()
    for typ, args in [("u32","1,*self,0,0"),("FragmentId","2,self.0,0,0"),
                      ("NodeKey","3,self.index,self.generation,0"),("crate::SceneKey","4,self.0.index,self.0.generation,self.1")]:
        s=method(s,"slot","crate::la_trace::key("+args+");",start=s.index("impl PageKey for "+typ))
    s=s.replace("pub struct Pages<V> {","pub struct Pages<V> {\n    trace_id:crate::la_trace::StoreId,")
    s=s.replace("index: PageIndex::default(),","trace_id:Default::default(), index: PageIndex::default(),")
    s=s.replace("pub struct NodeMarks {","pub struct NodeMarks {\n    trace_id:crate::la_trace::StoreId,")
    for tag,op in enumerate(["insert","contains","len","is_empty","clear","reclaim"],10):
        key="key.slot()" if tag<12 else "0"
        s=method(s,op,f"crate::la_trace::store(&self.trace_id,{tag},{key});",start=s.index("impl NodeMarks {"))
    for tag,op in enumerate(["insert","get_or_insert_with","insert_fresh_with","remove","get","get_mut",
                             "pop","len","is_empty","iter","retire"],20):
        key="key.slot()" if tag<26 else "0"
        s=method(s,op,f"crate::la_trace::store(&self.trace_id,{tag},{key});",start=s.index("impl<V> Pages<V> {"))
    path.write_text(s)
    log=OUT/"storage.bin"
    log.write_bytes(b"")
    return log


def unpack(log):
    data=log.read_bytes()
    keys=set()
    writes=set()
    actions=defaultdict(list)
    offset=0
    counts=Counter()
    while offset<len(data):
        tag,pid,owner,n,lo,hi=struct.unpack_from("<4I2Q",data,offset)
        counts[tag]+=1
        offset+=32
        if tag==5:
            writes.add((lo,hi,data[offset:offset+n]))
        elif tag<=4:
            keys.add((tag,lo,hi))
        else:
            actions[(pid,owner)].append((tag,lo,hi))
        offset+=n
    assert offset==len(data)
    marks=sorted(seq for seq in actions.values() if seq[0][0]<20)
    pages=sorted(seq for seq in actions.values() if 20<=seq[0][0]<40)
    maps=sorted(seq for seq in actions.values() if seq[0][0]>=40)
    print("map owners",len(maps),"operations",sum(map(len,maps)),flush=True)
    with (OUT/"maps.in").open("wb") as target:
        for seq in maps:
            target.write(struct.pack("<I",len(seq)))
            for op,lo,hi in seq:
                assert hi==0 and 41<=op<=54
                target.write(struct.pack("<II",op-40,lo))
    print("traced",dict(sorted(counts.items())),flush=True)
    for name,cases in [("marks",marks),("pages",pages)]:
        print(name,len(cases),"owners, max operations",max(map(len,cases)),flush=True)
        with (OUT/(name+".in")).open("wb") as target:
            for seq in cases:
                target.write(struct.pack("<I",len(seq)))
                for op in seq:
                    target.write(struct.pack("<IQQ",*op))
    with (OUT/"keys.in").open("wb") as target:
        for key in sorted(keys):
            target.write(struct.pack("<IQQ",*key))
    with (OUT/"writes.in").open("wb") as target:
        for a,b,raw in sorted(writes):
            target.write(struct.pack("<QQI",a,b,len(raw))+raw)
    print(len(keys),"keys",len(writes),"hash calls, max bytes",max([len(w[2]) for w in writes] or [0]))
    return {"calls":dict(sorted(counts.items())),"marks":len(marks),"pages":len(pages),"map_tables":len(maps),
            "keys":len(keys),"writes":len(writes)}


if __name__=="__main__":
    work=mirror("stores")
    src=work/"layout/api/src"
    with (src/"lib.rs").open("a") as f:
        f.write("\npub mod la_trace;\n")
    (src/"la_trace.rs").write_text((API/"oracle/trace.rs").read_text())
    log=install(src)
    suite(work,"exact-layout","--","--include-ignored",env={"LA_STORE":str(log)})
    unpack(log)
