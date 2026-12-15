"""Run individual source mutations against only their relevant replay groups."""
from pathlib import Path
import os,re,subprocess
src = Path("production.lsrk").read_text()
replay=Path(__file__).with_name("replay.lsrk").read_text()
tests=Path("replay.lsrk").read_text().split("pub fn ")[1:]
for old,new,test in [
    ("0x100000001b3","0x100000001b5","format"),
    ("scale=100.0","scale=99.0","format"),
    ("if i!=0:","if i>1:","event"),
    ("if m>SW_EVENT_MAX","if m>=1","event"),
    ("if (word>>24)!=0","if (word>>24)>1","style"),
    ("if w.mode==1 and n>cap","if w.mode==1 and n>=5","codec"),
    ("if src[4]!=1","if src[4]!=2","codec"),
    ("or s.frames>=256","or s.frames>=255","stream"),
    ("s.pings=wire_add(a: s.pings, b: 1)","s.pings=wire_add(a: s.pings, b: 2)","stream"),
    ("if op==7: return sw_pow(x:, y:)","if op==7: return x","graph"),
    ("v[2+2*cell]=staged[i]","v[2+2*cell]=staged[0]","graph"),
    ("if series: return sw_graph_error(edit g:, code: 11)","if series: return sw_graph_error(edit g:, code: 4)","graph"),
    ("if state.depth>12","if state.depth>14","math"),
    ("if src.len<14 or not sw_eq","if src.len<35 or not sw_eq","math"),
    ("let pad=f*gap_ratio","let pad=f*stroke_ratio","math"),
    ("scale=1.08","scale=1.09","math"),
    ("if field==0: return sw_lookup(t: SW_SURFACE","if field==0: return sw_lookup(t: SW_ALIGN","style"),
    ("if g.ops>=4096","if g.ops>=8192","graph"),
    ("pairs[i*3+3]=state[i*2+2]","pairs[i*3+3]=state[i*2+1]","graph"),
    ("output_words[runs*2+1]=sw_pt(f)","output_words[runs*2+1]=sw_pt(root)","math"),
]:
    assert src.count(old)==1,old
    cases="".join("pub fn "+t for t in tests if t.startswith("test_sw_"+test+"_"))
    Path("mut.lsrk").write_text(src.replace(old,new)+"\n"+replay+"\n"+cases)
    p=subprocess.run([os.environ["LASER"],"test","mut.lsrk"],capture_output=True,text=True)
    assert p.returncode and "FAIL test_sw_"+test in p.stdout+p.stderr, (old,(p.stdout+p.stderr)[-800:])
    print("refused",old,"->",new,flush=True)
