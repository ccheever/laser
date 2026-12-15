from packets import *
from build_reuse import source
import sys
name="reuse"
fixture=Path("reuse/oracle/stock.bin.xz")
def program():return source()+Path("reuse/oracle/test.lsrk").read_text()
from packets import record as capture
def hourly(label,link):
    from run import suite
    stats,data=suite(label,"block",link,["--test","end_to_end_reuse_and_receipts"],expect_failure=True,harness=["--ignored"])
    assert b"assertion `left == right` failed: uncached seed 1" in data
    assert stats["failed"]==1
    mismatch=re.search(rb"  left: CanonicalTree .*?\n right: CanonicalTree .*?\n",data)
    assert mismatch
    stats["failure"]=hashlib.sha256(mismatch.group()).hexdigest()
    return stats,data
def record(name):
    counts,data=capture(name)
    n,tail=hourly("reference",tmp/"collector")
    counts["hourly"]=n
    return counts,data+tail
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

changes={'plain': ['a<=LA_ALIGN_SELF_STRETCH', 'a<LA_ALIGN_SELF_STRETCH'],
 'maximum': ['r[14]!=0x7fffffff', 'r[14]==0x7fffffff'],
 'child': ['r[2]==LA_POSITION_STATIC and lb_ru_box', 'r[2]!=LA_POSITION_STATIC and lb_ru_box'],
 'extent': ['bottom<=as_i64(as_i32(r[10]))', 'bottom<as_i64(as_i32(r[10]))'],
 'overflow': ['if w<=0 or h<=0:\n\t\tfor i in 0..<4:', 'if w>0 or h<=0:\n\t\tfor i in 0..<4:'],
 'cold gate': ['r[4]<2)', 'r[4]<1)'],
 'transient': ['(r[3]+1)*7', '(r[3]+1)*8'],
 'children': ['r[30]!=0 or r[24]==0', 'r[30]!=0 or r[24]!=0'],
 'required': ['r[2]>=d[0]', 'r[2]>d[0]'],
 'walk': ['r[1]>=r[2]: return', 'r[1]>r[2]: return'],
 'mixed': ['r[2]==0 and r[3]!=LA_POSITION_STATIC', 'r[2]!=0 and r[3]!=LA_POSITION_STATIC'],
 'baseline': ['if r[6]!=0 and (not present', 'if r[6]==0 and (not present'],
 'scan': ['if n>32: limit=16', 'if n>32: limit=15'],
 'prefix': ['lb_ru_put(c: as_i64(as_i32(r[8]))+as_i64(as_i32(r[9]))',
            'lb_ru_put(c: as_i64(as_i32(r[8]))-as_i64(as_i32(r[9]))'],
 'strut': ['d[6]=d[0]', 'd[6]=0'],
 'offset': ['if r[9]==0: d[1]', 'if r[9]!=0: d[1]'],
 'advance': ['d[4]=r[9]+1', 'd[4]=r[9]'],
 'finish': ['bottom+as_i64(lb_sum(s: tail))', 'bottom-as_i64(lb_sum(s: tail))'],
 'resume': ['r[1]>r[2] or r[3]==0', 'r[1]>=r[2] or r[3]==0'],
 'edit': ['if r[1]<r[3]: return 3', 'if r[1]<=r[3]: return 3'],
 'omission': ['r[1]==0 and r[2]==0)', 'r[1]!=0 and r[2]==0)'],
 'abort': ['d[6]=r[4]', 'd[6]=0'],
 'slide': ['if patch and r[12]<3', 'if patch and r[12]<=3'],
 'serial': ['r[12]!=0: d[1]=2', 'r[12]!=0: d[1]=1'],
 'nest': ['d[1]=r[8]+1', 'd[1]=r[8]'],
 'decline': ['r[3]<12 and r[4]==0', 'r[3]<=12 and r[4]==0'],
 'retain': ['if r[5]!=0: d[1]=3', 'if r[5]==0: d[1]=3'],
 'initial': ['let adjoins=r[3]==0 and r[4]==0', 'let adjoins=r[3]!=0 and r[4]==0'],
 'fold': ['if r[13]!=0: d[6]=r[21]', 'if r[13]==0: d[6]=r[21]'],
 'end': ['r[5]!=0 or r[6]==0) and r[7]==0', 'r[5]!=0 or r[6]!=0) and r[7]==0'],
 'proof': ['r[17]==r[18] and r[19]!=0', 'r[17]!=r[18] and r[19]!=0'],
 'edge': ['b: as_i32(r[3])),b: as_i32(r[4])))', 'b: as_i32(r[3])),b: 0))'],
 'content': ['if sizing==LA_BOX_SIZING_BORDER_BOX: n=', 'if sizing!=LA_BOX_SIZING_BORDER_BOX: n='],
 'remeasure': ['if d[1]!=r[9]:', 'if d[1]==r[9]:'],
 'baseline inset': ['b: as_i32(r[7])),b: as_i32(r[8])))', 'b: as_i32(r[7])),b: 0))'],
 'empty': ['if r[5]!=0: d[3]=r[6]', 'if r[5]==0: d[3]=r[6]'],
 'depth': ['if r[1]>=12', 'if r[1]>12'],
 'gutter': ['r[30]==0 and r[31]==0', 'r[30]!=0 and r[31]==0'],
 'fill': ['let fill=lb_max(a: lu_sub(a: lu_sub(a: free', 'let fill=lb_min(a: lu_sub(a: lu_sub(a: free'],
 'end inset': ['let edge=lu_sub(a: end', 'let edge=lu_add(a: end'],
 'epoch': ['style>fragment', 'style>=fragment'],
 'range': ['last-first>=16', 'last-first>16'],
 'credit': ['if n>32: n=32', 'if n>32: n=31'],
 'charge': ['n: r[1],extra: 3', 'n: r[1],extra: 2'],
 'patch': ['r[2]>=16', 'r[2]>16'],
 'cache': ['r[4]!=0 and r[5]==0 and r[6]==0', 'r[4]==0 and r[5]==0 and r[6]==0'],
 'leaf': ['r[5]!=LA_LEAF_SIZING_BLOCK and', 'r[5]==LA_LEAF_SIZING_BLOCK and'],
 'release': ['r[2]>=5: d[0]=3', 'r[2]>5: d[0]=3']}
def check():
    from run import compiler_pin,commands
    from reuse_integration import bypass
    target=Path(name,"evidence.json")
    target.unlink(missing_ok=True)
    pin=compiler_pin()
    counts,data=record(name)
    raw,stats=collect(data,16)
    del data
    assert raw==lzma.decompress(fixture.read_bytes())
    stats["recorded_suite"]=counts
    stats.update(validate(name,program(),raw,16,changes))
    extra=sum(p.read_text().count("#[test]") for p in Path(name,"oracle").glob("*extra.rs"))
    result,link=native(name,[["resume","reuse"],["geometry","lb_new_metrics"]],counts,extra)
    result["rung2"]=stats
    details=result["rung3"]
    cases={}
    log=(tmp/"parity-block.log").read_bytes()
    details["hourly"],tail=hourly("parity",link)
    assert details["hourly"]["failure"]==counts["hourly"]["failure"]
    assert details["hourly"]["passed"]==counts["hourly"]["passed"]>0
    parts=re.split(rb"(?m)^test ([\w:]+) \.\.\. ",log+tail)
    for test,log in zip(parts[1::2],parts[2::2]):
        calls=Counter(x.decode() for x in re.findall(rb"lb-reuse (\w+)",log))
        if calls:cases[test.decode()]=dict(calls)
    missing={}
    for filename in ["src/resume.rs","tests/wave8.rs","tests/end_to_end_reuse_and_receipts.rs"]:
        import os
        code=(Path(os.environ["RUST_TREE"])/"layout/block"/filename).read_text()
        names=re.findall(r"#\[test\]\s*(?:#\[ignore[^\n]+\s*)?fn (\w+)",code)
        assert names
        for n in names:
            k,=[k for k in cases if k.split("::")[-1]==n]
            if k in stats["by_case"]:assert sum(v for i,v in cases[k].items() if i!="lb_new_metrics")
            else:
                assert cases[k]["lb_new_metrics"]
                missing[k]=0
    from cold import cold
    if missing:stats["metrics"]=cold(missing,["wave8","end_to_end_reuse_and_receipts"])
    details["cases"]=cases
    details["bypasses"]=refuse(link,bypass)
    assert compiler_pin()==pin
    result["commands"]=commands
    target.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
    print("Wrote",target)
if __name__=="__main__":main(sys.argv[1] if len(sys.argv)>1 else "check")
