from packets import *
from build_shaping import source
import sys
name="shaping"
fixture=Path("shaping/oracle/stock.bin.xz")
def program():
    return source()+Path("shaping/oracle/cache_test.lsrk").read_text()+Path("shaping/oracle/contract.lsrk").read_text()
def main(mode):
    if mode=="capture":
        counts,data=record(name)
        raw,stats=collect(data,16)
        print(counts,stats["operations"],stats["observed"],len(raw))
        fixture.write_bytes(lzma.compress(raw))
    elif mode=="mutate":
        print(wasm(name,program(),lzma.decompress(fixture.read_bytes()),16))
    elif mode=="replay":
        print(replay(name,program(),lzma.decompress(fixture.read_bytes()),16))
    else:check()

changes={
    "text digest":("h>>57","h>>56"),
    "absent version":("if has: tag=version+%1","if not has: tag=version+%1"),
    "key":("s[p+2]==as_u64(k.run_index)","s[p+2]!=as_u64(k.run_index)"),
    "hot hit":("if tail==id: return","if tail!=id: return"),
    "prior cost":("s[1]=s[1]-old","s[1]=s[1]"),
    "evict":("s[1]>s[4] or s[0]>1024","s[1]>=s[4] or s[0]>1024"),
    "entry cap":("or s[0]>1024","or s[0]>1023"),
    "budget refusal":("if cost>s[4]: return 0","if cost>=s[4]: return 0"),
    "cost floor":("if cost<64: cost=64","if cost<64: cost=63"),
    "replace":("events[1]=2","events[1]=3"),
    "grow":("if prior==0 and s.len<","if prior!=0 and s.len<"),
    "open":("if explicit: s[4]=budget","if not explicit: s[4]=budget"),
    "close":("if s.len<LB_CACHE_BASE: return 0","if s.len<=LB_CACHE_BASE: return 0"),
    "style limit":("n: r.read_u32_le(8),limit: 32","n: r.read_u32_le(8),limit: 31"),
    "revision":("env<<29","env<<28"),
    "receive":("at: held,n:,limit: 32","at: held,n:,limit: 31"),
    "deliver":("if pending!=answers","if pending==answers"),
    "post":("if outgoing!=0","if outgoing==0"),
    "batch":("n: answers,limit: 32","n: answers,limit: 31"),
    "take":("if op==5:\n\t\tdst[0]=a","if op==5:\n\t\tdst[0]=0"),
    "deduplicate":("if a==0:\n\t\t\tdst[0]=1","if a!=0:\n\t\t\tdst[0]=1"),
    "request":("if a!=0: dst[0]=1+b","if a==0: dst[0]=1+b"),
    "window":("dst[1]=LA_FALLBACK_BYTES_PER_POLL","dst[1]=1"),
    "text":("n:,limit: 65536","n:,limit: 65535"),
    "equality":("if a[i-origin]!=b[i-origin]","if a[i-origin]==b[i-origin]"),
    "failed run":("if n>LA_FALLBACK_BYTES_PER_POLL","if n>=LA_FALLBACK_BYTES_PER_POLL"),
    "copy":("at:,n:,limit: 4096","at:,n:,limit: 4095"),
    "metrics":("dst[1]=f32_to_bits(m.descent)","dst[1]=f32_to_bits(m.ascent)"),
    "right to left":("let rtl=(level&1)!=0","let rtl=(level&1)==0"),
    "utf8":("if base_validate(part)!=as_u64(part.len)","if base_validate(part)==as_u64(part.len)"),
    "cluster":("words[p]=words[p]+lo","words[p]=words[p]"),
    "glyph count":("n==count-done","n!=count-done"),
    "shape refusal":("if not shaped.ok: return false","if shaped.ok: return false"),
    "cancel":("if a!=0 or b!=0:", "if a==0 and b==0:"),
    "default em":("if a!=0: dst[0]=b","if a==0: dst[0]=b"),
    "paragraph retention":("if a!=0 and b!=0: dst[0]=1","if a==0 and b!=0: dst[0]=1"),
    "placeholder":("if a==0: dst[0]=1","if a!=0: dst[0]=1"),
    "chain order":("if next>=id: return false","if false: return false"),
    "directory":("reply[0]=n+1","reply[0]=n"),
    "paragraph collision":("a.len==b.len and a.eq_at(0,b)","a.len==b.len or a.eq_at(0,b)"),
}
def check():
    from run import compiler_pin,commands
    from shaping_integration import bypass
    target=Path(name,"evidence.json")
    target.unlink(missing_ok=True)
    pin=compiler_pin()
    counts,data=record(name)
    raw,stats=collect(data,16)
    del data
    assert raw==lzma.decompress(fixture.read_bytes())
    stats["recorded_suite"]=counts
    stats.update(validate(name,program(),raw,16,changes))
    extra=sum(Path(name,"oracle",part+"_extra.rs").read_text().count("#[test]") for part in ("cache","shaper"))
    result,link=native(name,[("inline_cache","apply"),("inline_cache","mix_text_node"),("shaper","configure"),("shaper","perform")],counts,extra)
    result["rung2"]=stats
    details=result["rung3"]
    cases={}
    parts=re.split(rb"(?m)^test ([\w:]+) \.\.\. ",(tmp/"parity-block.log").read_bytes())
    for test,log in zip(parts[1::2],parts[2::2]):
        calls=Counter(x.decode() for x in re.findall(rb"lb-shaping (\w+)",log))
        if calls:cases[test.decode()]=dict(calls)
    for filename in ["src/inline_cache.rs","src/shaper/tests.rs","tests/prepared_cache.rs"]:
        import os
        code=(Path(os.environ["RUST_TREE"])/"layout/block"/filename).read_text()
        names=re.findall(r"#\[test\]\s*fn (\w+)",code)
        assert names
        for n in names:
            k,=[k for k in cases if k.split("::")[-1]==n]
            assert k in stats["by_case"]
    details["cases"]=cases
    details["bypasses"]=refuse(link,bypass)
    assert compiler_pin()==pin
    result["commands"]=commands
    target.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
    print("Wrote",target)
if __name__=="__main__":main(sys.argv[1] if len(sys.argv)>1 else "check")
