"""One independent source substitution per run. Require a value mismatch
on the selected stock trace. Compiler and driver failures do not count."""
from pathlib import Path
import os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
w=Path(os.environ["W"])
src="\n".join(Path(p).read_text() for p in Path("modules").read_text().split())
replay=Path("oracle/replay.lsrk").read_text()
vectors=(w/"vectors.lsrk").read_text().splitlines(keepends=True)
seeds=[
 (10,"guard and mag>=","false and mag>="),
 (31,"if cmp==0: return c","if cmp==0: return GI_NONE"),
 (27,'b"key"','b"xyz"'),
 (30,"at most 128","at most 129"),
 (0,"mag>limit","mag>0x7f7fffff"),
 (34,"if check and not gi_valid_target","if false and not gi_valid_target"),
 (55,"p=p*10+","p=p*11+"),
 (56,"return c+20","return c+19"),
 (108,"GI_ORDER[x]<GI_ORDER[y]","GI_ORDER[x]>GI_ORDER[y]"),
 (69,"let _=gi_delete_row(edit h:,i: at)","let _=gi_count(h)"),
 (39,"if fault==2: return 0","if fault==1: return 0"),
 (39,"ambiguous binding for p","ambiguous binding at p"),
 (35,"too few tokens","too many tokens"),
 (75,"mask=mask|1\n","mask=mask|0\n"),
 (84,"if h[GI_FAULT]==9:","if h[GI_FAULT]==0:"),
 (96,"at<last and","at+%10<last and"),
 (134,"if h[32+p]==k+1: score=0","if h[32+p]==k+1: score=3"),
 (134,"h[a+2]=p\n","h[a+2]=p+1\n"),
 (116,"mode==2 and h[GI_FAULT]==3","mode==2 and h[GI_FAULT]==0"),
 (82,"if h[GI_FAULT]==10: return true","if h[GI_FAULT]==0: return true"),
 (155,"h[GI_FAULT]==13 or","h[GI_FAULT]==0 or"),
 (136,"if h[GI_FAULT]==15:\n\t\t\t\t\tlet pos=x-h[6]","if h[GI_FAULT]==0:\n\t\t\t\t\tlet pos=x-h[6]"),
 (144,"h[k+4]=0","h[k+4]=1"),
 (91,"return x>y or","return x<y or"),
 (99,"if fault==6: dz=0.0","if fault==0: dz=0.0"),
 (99,"if fault==5: return","if fault==0: return"),
 (152,"h[GI_FAULT]!=14","h[GI_FAULT]!=0"),
 (149,"h[x+5]=3","h[x+5]=2"),
 (168,"h[GI_VISITS]+=1","h[GI_VISITS]+=2"),
 (172,"if (h[target+3]&0x7fffffff)!=0: return","if (h[target+3]&0x7fffffff)==0: return"),
 (47,"y: -f32_from_bits(b)","y: f32_from_bits(b)"),
 (47,"let right=gi_clamp(bits: h[x+9]","let right=gi_clamp(bits: h[x+8]"),
 (47,"if silent: hit=h[x+2]==p","if silent: hit=h[x+2]!=p"),
 # Audit A1, A4–A8, A10–A14, A16. For A6 allow the pulse to wrap
 # by bypassing its new refusal and wrapping the second tick.
 (180,"if n>128:", "if n>=128:"),
 (209,"for k in 0..<6:", "for k in 0..<5:"),
 (184,"if base_whitespace(scalar):","if scalar!=160 and base_whitespace(scalar):"),
 (201,"if at==0xffffffffffffffff: return GI_OVERFLOW","if false: return GI_OVERFLOW"),
 (199,"if phase!=0: return","if phase>1: return"),
 ("shape_boundary","if m<=dz or","if m<dz or"),
 (207,"if score<rank:", "if score<=rank:"),
 (193,"(now and not gi_before", "(true and not gi_before"),
 (182,"c<=13)", "c<=12)"),
 (210,"if c==GI_NONE: return false\n\tif h[GI_FAULT]==10: return true","if h[GI_FAULT]==10: return true\n\tif c==GI_NONE: return false"),
 (174,"if h[mid]<=key:", "if h[mid]==key: return mid\n\t\tif h[mid]<=key:"),
 (194," and cfg.dz!=0x80000000",""),
 # Losing the list kind or the name tie-break regresses F3 or F1.
 (196,"axis: h[i]%2,active: true","axis: 0,active: true"),
 (178,"if h[at-2]==key and gi_by_name(a: h,r: h[at-1],b: h,t: r)<=0:", "if h[at-2]==key:"),
 (174,"if gi_matches(h:,r: h[x+1],p:,s:): return true","if gi_matches(h:,r: h[pair+1],p:,s:): return true"),
 ("delivery_seed","if seed: return 0","if not seed: return 0"),
 ("abi_handles","if i==1: return 18","if i==1: return 17"),
 ("abi_handles","if group==6: return as_u64(GI_NONE)","if group==6: return as_u64(0)"),
 ("abi_handles","if kind>2 or not gi_utf8(s) or gi_put","if kind>3 or not gi_utf8(s) or gi_put"),
 ("abi_handles","return (as_u64(cfg.scale)<<32)","return (as_u64(cfg.dz)<<32)"),
 ("abi_handles","(r-GI_HEADER)%GI_ROW!=0","(r-GI_HEADER)%GI_ROW==0"),
 # Round 2. Preserve the mixed target, device and clock observations.
 (213,"if not active or axis!=0:", "if true:"),
 (214,"active=(x&0x7fffffff)!=0","active=((x|y)&0x7fffffff)!=0"),
 (219,"h[32+p]=3\n\tlet r=gi_binding","let _=gi_count(h)\n\tlet r=gi_binding"),
 (217,"if h[x]!=h[pair]: break\n\t\tif gi_matches","if false: break\n\t\tif gi_matches"),
 (226,"and h[x+2]==2 and h[x+3]<256","and h[x+2]==2"),
 (221,"if pair==GI_NONE: return t!=GI_NONE","if pair==GI_NONE: return false"),
 (225,"if not relative or at<gi_load(h:,at: GI_CLOCK):","if not relative:"),
 (223,"if h[x]!=h[pair]: break\n\t\tif not gi_same_row","if i!=0: break\n\t\tif not gi_same_row"),
 (201,"let _=gi_store(edit h:,at: GI_CLOCK,v: at)\n\th[32+p]=3","let _=gi_store(edit h:,at: GI_CLOCK,v: 0)\n\th[32+p]=3"),
 # Third audit. Signed-zero wheel, literal dead zone, no-op rebind and contact ownership.
 (236,"if (h[target+3]&0x7fffffff)!=0: return","if h[target+3]!=0: return"),
 (230,"if i!=6 or ((h[r+i]|b[t+i])&0x7fffffff)!=0: return false","return false"),
 (229,"var same=count==gi_count(b) and h[GI_FAULT]!=10","var same=false"),
 (227,"and h[y+3]!=0 and h[y+4]==view","and h[y+4]==view"),
 ("tag_loans","if s.len<4: return 0x200000000","if s.len<=4: return 0x200000000"),
 ("tag_loans","for i in 0..<4:\n\t\td[i]=as_u8(ordinal","for i in 0..<3:\n\t\td[i]=as_u8(ordinal"),
]
failed=[]
def run_seed(i):
    idx,a,b=seeds[i]
    if sys.argv[1:] and str(i) not in sys.argv[1:]: return
    assert src.count(a)==1,(a,src.count(a))
    if isinstance(idx,int):
        test="".join(vectors[2*idx:2*idx+2])
        name=f"test_gi_trace_{idx}"
    else:
        test=Path("tests/tags.lsrk" if idx=="tag_loans" else "tests/audit.lsrk").read_text()
        name=f"test_gi_{idx}"
    changed=src.replace(a,b)
    if a.endswith("return GI_OVERFLOW"):
        assert changed.count("at: at+1,")==1
        changed=changed.replace("at: at+1,", "at: at+%1,")
    path=w/f"mutant_{i}.lsrk"
    path.write_text(changed+"\n"+replay+"\n"+test)
    run=subprocess.run([os.environ["LASER"],"test",path,"--target=native64"],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (w/f"mutant-{i}.log").write_text(run.stdout)
    if not run.returncode or f"FAIL {name}: pilot=Ok(0)" not in run.stdout or run.stdout.count(f"{name} 0 0")!=2:
        failed.append(i)
        print("SURVIVED OR ERROR",i,run.stdout[:300],flush=True)
    else: print("refused",i,idx,a.strip(),flush=True)
with ThreadPoolExecutor(2) as pool:
    list(pool.map(run_seed,range(len(seeds))))
if failed: sys.exit(str(failed))

if not sys.argv[1:]: print("tested",len(seeds))
