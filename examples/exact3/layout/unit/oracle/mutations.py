"""A mutant only counts when compiled tests actually return false."""
import json,os,subprocess,struct
from collections import Counter
from pathlib import Path
d=Path(os.environ["LANE_ROOT"])/"scratch/u"
# A compact selection of captured calls supplements the original K cases.
data=(d/"arithmetic.bin").read_bytes()
p=0
counts=Counter()
sample=bytearray()
while p<len(data):
    op,n=struct.unpack_from("<BI",data,p)
    end=p+5+8*n
    if (counts[op]<12 and n<100) or (op==21 and n==3) or (op in (19,20) and n<=16 and counts[op]<30):
        sample.extend(data[p:end])
        counts[op]+=1
    p=end
compact=(d/"check.lsrk").read_text()+Path("oracle/replay.lsrk").read_text()
compact+='fn test_lu_recorded_edges() -> bool:\n\tfacets no_gc, fuel\n\treturn lu_replay(b"'+''.join('\\x%02x'%x for x in sample)+'")\n'
audit=(d/"audit_compact.lsrk").read_text()
cases=[
("fit tolerance","used<=offer+LU_FIT_ALLOWANCE","used<offer"),
("unit constructor","fn lu_from_raw(raw: i32) -> i32:\n\treturn raw","fn lu_from_raw(raw: i32) -> i32:\n\treturn raw+%1"),
("unit access","fn lu_raw(value: i32) -> i32:\n\treturn value","fn lu_raw(value: i32) -> i32:\n\treturn value-%1"),
("position","fn lu_pos_from_raw(raw: i64) -> i64:\n\treturn raw","fn lu_pos_from_raw(raw: i64) -> i64:\n\treturn raw+%1"),
("sum","fn lu_sum_raw(value: i64) -> i64:\n\treturn value","fn lu_sum_raw(value: i64) -> i64:\n\treturn value+%1"),
("pixels","i32_to_f64(raw)*LU_FIT_ALLOWANCE","i32_to_f64(raw)*0.125"),
("percent","*f32_to_f64(fraction)","+f32_to_f64(fraction)"),
("add","as_i64(a)+%as_i64(b)","as_i64(a)-%as_i64(b)"),
("sub","as_i64(a)-%as_i64(b)","as_i64(a)+%as_i64(b)"),
("saturation","value>2147483647: return LU_MAX","value>2147483647: return LU_MIN"),
("wide subtraction","if subtract: step=","if not subtract: step="),
("nan","diagnostic: LU_NAN_INPUT","diagnostic: LU_SATURATED"),
("clamping","if r.diagnostic==LU_SATURATED","if r.diagnostic==LU_NAN_INPUT"),
("floor","mode==LU_FLOOR and rem<0.0","mode==LU_FLOOR and rem>0.0"),
("ceil","mode==LU_CEIL and rem>0.0","mode==LU_CEIL and rem<0.0"),
("nearest tie","rem<=-0.5","rem<-0.5"),
("zero denominator","diagnostic: LU_EMPTY_DENOMINATOR","diagnostic: LU_SATURATED"),
("wide quotient","let negative=(raw<0)","let negative=(raw>0)"),
("device ties","mode: LU_DEVICE","mode: LU_NEAREST"),
("edge composition","let end=raw+%as_i64(delta)","let end=raw-%as_i64(delta)"),
("conversion text",'b"authored length"','b"authored length!"'),
("available","kind: LuAvailability.Definite, raw:","kind: LuAvailability.MinContent, raw:"),
("factor clamp","clamped: f!=0.0","clamped: false"),
("distribution order","stop-%assigned)","stop+%assigned)"),
("flex minimum","if value<item.lower: value=item.lower","if value<item.lower: value=item.upper"),
("scaled shrink","b: as_u64(item.base)","b: as_u64(1)"),
("partial factor","factors.lo<LU_ONE_FACTOR","factors.lo<1"),
("freeze","if violations.hi>=LU_SIGN","if violations.hi<LU_SIGN"),
("short destination","if dst.len!=n: return LU_INVALID_BUFFER","if dst.len!=n: return LU_NO_SPACE"),
("seeded example","gap*i64_to_f64(n)","gap*0.0"),
]
audit_cases=[
("alias closure",'w: b"c_double"','w: b"c_float"'),
("test filtering","if test and not keep:","if test and keep:"),
("gate","if lu_at(s:,p: a,end:,w: b\"#[ignore\")","if false"),
("type boundary","s[p]==102","s[p]==103"),
("operation","and (e.floating or first): return 5","and (e.floating or first): return 6"),
("table","if entry.class_id==6: return false","if entry.class_id==5: return false"),
("counts","or counts[base+%k]!=0","or counts[base+%k]==0"),
("verdict","if (compiled or k<2)","if (compiled and k<2)"),
("report","b\"arithmetic\")\n\tif k==4","b\"addition\")\n\tif k==4")
]
results={}
path=d/"mutant.lsrk"
for src,edits in [(compact,cases),(audit,audit_cases)]:
    for name,old,new in [("control",None,None)]+edits:
        if old and old not in src:
            print("missing",name)
            results[name]=False
            continue
        path.write_text(src.replace(old,new,1) if old else src)
        r=subprocess.run([os.environ['LASER'],"test",str(path),"--target=native64","--json"],capture_output=True,text=True)
        try:
            outcome=json.loads(r.stdout)
        except ValueError:
            print(name,r.stdout[:300],r.stderr[:300])
            outcome={}
        if not old:
            assert outcome.get('ok'),r
            continue
        results[name]=r.returncode!=0 and outcome.get("failed",0)>0
        print(name,results[name],outcome.get('failed'),flush=True)
(d/"mutations.json").write_text(json.dumps(results,indent=2))
assert all(results.values()),[k for k,v in results.items() if not v]
