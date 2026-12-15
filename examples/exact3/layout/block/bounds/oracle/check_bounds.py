from packets import *
from build_bounds import source
import sys
name="bounds"
fixture=Path("bounds/oracle/stock.bin.xz")
def program():return source()+Path("bounds/oracle/test.lsrk").read_text()
def record(name):
    from run import workspace,suite
    import runpy
    work=workspace("reference")
    directory=tmp/"collector"
    directory.mkdir(exist_ok=True)
    run("rustc","--edition=2021","-O","--crate-type","rlib","--crate-name","lb_native",
        "oracle/collect.rs","--out-dir",directory)
    runpy.run_path("bounds/oracle/overlay.py")["install"](work,True,False)
    return suite("reference","block",directory)

def collect(data,words):
    import packets
    parts=re.split(rb"(?m)^test ([\w:]+) \.\.\. ",data)
    keep=[b"test "+k+b" ... "+v for k,v in zip(parts[1::2],parts[2::2]) if k.startswith((b"checks::",b"endings::",b"cost_edges"))]
    return packets.collect(b"".join(keep),words)

def main(mode):
    if mode=="readings":
        from readings import readings
        readings()
    elif mode=="capture":
        counts,data=record(name)
        raw,stats=collect(data,16)
        print(counts,stats["operations"],stats["observed"],len(raw))
        fixture.write_bytes(lzma.compress(raw))
    elif mode=="mutate":
        print(wasm(name,program(),lzma.decompress(fixture.read_bytes()),16))
    elif mode=="replay":
        print(replay(name,program(),lzma.decompress(fixture.read_bytes()),16))
    else:check()

changes={'block witness': ['kind==0: return asked>=target', 'kind==0: return asked>target'],
 'end witness': ['kind==1: return after==1', 'kind==1: return after==0'],
 'reply witness': ['kind==2: return site==1', 'kind==2: return site==2'],
 'drop witness': ['kind==3: return site==2', 'kind==3: return site==3'],
 'balance witness': ['return site==3\n\nfn lb_cost_split', 'return site!=3\n\nfn lb_cost_split'],
 'input length': ['row.len<256 or dst.len<16', 'row.len<255 or dst.len<16'],
 'output length': ['row.len<256 or dst.len<16', 'row.len<256 or dst.len<15'],
 'maximum readings': ['n>9 or which>=n', 'n>=9 or which>=n'],
 'reading index': ['n>9 or which>=n', 'n>9 or which>n'],
 'invalid cause': ['kind>4 or site>3', 'kind>5 or site>3'],
 'invalid site': ['kind>4 or site>3', 'kind>4 or site>4'],
 'own system charge': ['if system<own: own=system', 'if system>own: own=system'],
 'excess refusal': ['delta>0xffffffffffffffff/909', 'delta>0xffffffffffffffff/908'],
 'kernel rate': ['let allowance=delta*909', 'let allowance=delta*908'],
 'saturating adjustment': ['if raw>allowance: cost=raw-allowance', 'if raw>allowance: cost=raw'],
 'initial tolerance': ['delta>400 and delta>raw/25000', 'delta>=400 and delta>raw/25000'],
 'proportional tolerance': ['delta>400 and delta>raw/25000', 'delta>400 and delta>=raw/25000'],
 'quiet quorum': ['quiet>=2: dst[1]=1', 'quiet>2: dst[1]=1'],
 'cheapest quiet': ['raw<least: least=raw', 'raw>least: least=raw'],
 'dearest adjusted': ['cost>most: most=cost', 'cost<most: most=cost'],
 'reading past': ['cost>1000000: dst[9]', 'cost>=1000000: dst[9]'],
 'raw crossing': ['if raw>1000000:', 'if raw>=1000000:'],
 'unread': ['cost<=1000000: dst[4]+=1', 'cost>1000000: dst[4]+=1'],
 'selected allowance': ['at: 13,value: allowance', 'at: 13,value: cost'],
 'raw resolution': ['else: dst[3]=1\n\t\tif lb_cost_witness', 'else: dst[3]=0\n\t\tif lb_cost_witness'],
 'selected cost': ['at: 11,value: cost', 'at: 11,value: raw'],
 'crossing count': ['dst[15]+=1', 'dst[15]+=2']}
def check():
    from run import compiler_pin,commands
    from bounds_integration import audit,bypass,capable
    target=Path(name,"evidence.json")
    target.unlink(missing_ok=True)
    pin=compiler_pin()
    counts,data=record(name)
    if capable():raw,stats=collect(data,16)
    else:
        import hashlib
        raw=lzma.decompress(fixture.read_bytes())
        stats=dict(sha256=hashlib.sha256(raw).hexdigest(),harvest="committed macOS arm64 vectors")
    del data
    assert raw==lzma.decompress(fixture.read_bytes())
    stats["recorded_suite"]=counts
    stats.update(validate(name,program(),raw,16,changes))
    extra=int(capable())
    result,link=native(name,[["shaper","dispatch_shape"],["geometry","lb_new_metrics"]],counts,extra)
    result["rung2"]=stats
    details=result["rung3"]
    cases={}
    parts=re.split(rb"(?m)^test ([\w:]+) \.\.\. ",(tmp/"parity-block.log").read_bytes())
    for test,log in zip(parts[1::2],parts[2::2]):
        calls=Counter(x.decode() for x in re.findall(rb"lb-bounds (\w+)",log))
        if calls:cases[test.decode()]=dict(calls)
    details["cases"]=cases
    if capable():
        costs=audit(link)
        details["costs"]=costs
        for filename in ["checks","endings"]:
            import os
            path=Path(os.environ["RUST_TREE"])/"layout/block/tests/bounded_runs"/(filename+".rs")
            names=re.findall(r"#\[test\]\s*fn (\w+)",path.read_text())
            assert len(names)==(7 if filename=="checks" else 3)
            for n in names:
                key=filename+"::"+n
                assert stats["by_case"][key],key
                if filename=="checks":assert costs[key]
                else:assert cases[key]["dispatch_shape"]
        details["bypasses"]=refuse(link,bypass)
    from traces import compare
    details["checkpoints"]=compare(link)
    from acceptances import compare as acceptances
    details["acceptances"]=acceptances(link)
    assert compiler_pin()==pin
    result["commands"]=commands
    target.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
    print("Wrote",target)
if __name__=="__main__":main(sys.argv[1] if len(sys.argv)>1 else "check")
