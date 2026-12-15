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
 (172,"if h[target+3]!=0: return","if h[target+3]==0: return"),
 (47,"y: -f32_from_bits(b)","y: f32_from_bits(b)"),
 (47,"let right=gi_clamp(bits: h[x+9]","let right=gi_clamp(bits: h[x+8]"),
 (47,"if silent: hit=h[x+2]==p","if silent: hit=h[x+2]!=p"),
]
failed=[]
def run_seed(i):
    idx,a,b=seeds[i]
    if sys.argv[1:] and str(i) not in sys.argv[1:]: return
    assert src.count(a)==1,(a,src.count(a))
    test="".join(vectors[2*idx:2*idx+2])
    path=w/f"mutant_{i}.lsrk"
    path.write_text(src.replace(a,b)+"\n"+replay+"\n"+test)
    run=subprocess.run([os.environ["LASER"],"test",path,"--target=native64"],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (w/f"mutant-{i}.log").write_text(run.stdout)
    if not run.returncode or f"FAIL test_gi_trace_{idx}: pilot=Ok(0)" not in run.stdout or run.stdout.count(f"test_gi_trace_{idx} 0 0")!=2:
        failed.append(i)
        print("SURVIVED OR ERROR",i,run.stdout[:300],flush=True)
    else: print("refused",i,idx,a.strip(),flush=True)
with ThreadPoolExecutor(2) as pool:
    list(pool.map(run_seed,range(len(seeds))))
if failed: sys.exit(str(failed))

