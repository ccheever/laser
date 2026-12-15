from pathlib import Path
here=Path(__file__).resolve().parent
def read(name):return (here/(name+".rs")).read_text()
def wrap(s,name,before,after):
    i=s.index("{",s.index("fn "+name+"("))+1
    j=s.index("\n    }",i)
    return s[:i]+before+"let result=(||{"+s[i:j]+"})();"+after+"result"+s[j:]
def install(work,record,extra=False):
    src=work/"layout/block/src"
    p=src/"inline_cache.rs"
    s=p.read_text()
    keys=read("adapter/key")
    if record:
        s=s.replace("    index: HashMap","    log: History,\n    index: HashMap",1).replace("            index: HashMap","            log: History::new(max_bytes),\n            index: HashMap",1)
        s=wrap(s,"get","let r=command(0,key,0);let slot=self.index.get(&key).map_or(0,|i|i+1);","self.trace(r,slot,usize::from(result.is_some()));")
        s=wrap(s,"insert","let r=command(1,key,core.estimated_bytes());let prior=self.index.get(&key).copied();let n=self.slots.len();",
           """let (slot,action)=if r_cost(&r).max(64)>self.max_bytes{(0,0)}else if let Some(i)=prior{(i+1,2)}else{(n+1,3)};
           assert_eq!(result.len(),self.log.removed.len()+usize::from(action==2));self.trace(r,slot,action);""")
        s=s.replace("let slot = self.head?;","let slot = self.head?;self.log.removed.push(slot+1);")
        i=s.index("{",s.index("fn mix_text_node("))+1
        j=s.index("\n}",i)
        s=s[:i]+"let r=mix_input(digest,node,epoch,version);let result=(||{"+s[i:j]+"})();let mut dst=[0;16];dst[..2].copy_from_slice(&wide(result));lb_native::record_packet(&r,&dst);result"+s[j:]
        s+=keys+read("cache_record")
    else:
        s=s[:s.index("struct LruSlot")]+keys+read("adapter/cache")+s[s.index("#[cfg(test)]"):]
    if extra:s+=read("cache_extra")
    p.write_text(s)
