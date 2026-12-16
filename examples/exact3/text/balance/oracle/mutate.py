"""Compile one source mutation at a time. Only a runtime mismatch counts."""
import os, subprocess, pathlib
d = pathlib.Path.cwd()
source = (d / "balance.lsrk").read_text()
replay = (d / "replay.lsrk").read_text()
runner = pathlib.Path(__file__).with_name("wasm.cjs")
edits=[
    ("offer+0.015625", "offer+0.0"),
    ("s.chunk=256", "s.chunk=255"),
    ("s.spent=s.spent+1", "s.spent=s.spent+0"),
    ("s.measuring and not answered", "s.measuring and not answered and s.spent==123456"),
    ("s.end!=i+1", "s.end!=i"),
    ("cost<costs[next+cell]", "cost<=costs[next+cell]"),
    ("costs[prev+prior]+slack*slack", "costs[prev+prior]+slack+slack"),
    ("ends[k-1]=k+at", "ends[k-1]=k"),
    ("ends[i]=words[i]", "ends[i]=0"),
    ("greedy.len<=limit", "greedy.len<limit"),
    ("greedy[i]<=last", "greedy[i]<last"),
    ("slot>=as_u64(words.len)", "slot+1>=as_u64(words.len)"),
    ("widths[s.end]-widths[s.start]", "widths[s.end]+widths[s.start]"),
    ("used=widths[as_u32(slot)]", "used=0.0"),
    ("s.remaining=s.remaining-1", "s.remaining=s.remaining-0"),
    ("s.start=i+1\n\t\t\t\t\t\t\tcontinue", "s.start=i+2\n\t\t\t\t\t\t\tcontinue"),
    ("if count==0", "if count==5"),
    ("s.columns=columns", "s.columns=0"),
    ("words.len<greedy.len","words.len+1<greedy.len"),
    ("columns>costs.len/2","columns>costs.len"),
    ("ends.len<n","ends.len+1<n"),
    ("s.end>=widths.len","s.end>widths.len"),
    ("as_u64(s.start)*as_u64(s.lines+s.columns)+as_u64(s.end)","as_u64(s.end)*as_u64(s.lines+s.columns)+as_u64(s.start)"),
    ("if s.status==BALANCE_INVALID: return s","if s.status==99: return s"),
    ("slot>=as_u64(widths.len)","slot>as_u64(widths.len)"),
    ("costs.len/2<w","costs.len<w"),
    ("s.status==BALANCE_INIT_SPACE or","s.status==99 or"),
    ("ends[i]=greedy[i]","ends[i]=0"),
    ("greedy.len>BALANCE_MAX/(columns+1)","greedy.len>BALANCE_MAX"),
    ("greedy[i]<=greedy[i-1]","greedy[i]<greedy[i-1]"),
    ("i>0 and greedy[i]<=last","i>1 and greedy[i]<=last"),
    ("last!=count-1","last>count-1"),
    ("columns>BALANCE_MAX/2","columns>BALANCE_MAX"),
    ("stride==0 or not balance_finite(x: costs[base+stride-1])","stride==0"),
    ("greedy.len<count","greedy.len<=count"),
]
print("planned",len(edits),flush=True)
assert len(edits)<=40
for i,(before,after) in enumerate(edits,1):
    assert source.count(before)==1, before
    p=d/"changed.lsrk"
    p.write_text(replay.replace(before,after,1))
    trace=d/f"replay-mutant-{i}.log"
    with trace.open("w") as log:
        subprocess.run([os.environ["LASER"], "build", p, "--target=wasm32", "--dev", "--lean", "-o", "changed.wasm"], stdout=log, stderr=log, check=True)
        r=subprocess.run(["node",runner,"changed.wasm"],stdout=log,stderr=log,timeout=10)
    if r.returncode:
        assert "Error: laser_test_balance_" in trace.read_text(), before
        print("rejected",i,"replay",flush=True)
        continue
    # These guards must fail in K even without the native comparator.
    assert not (19<=i<=26 or i>=30), before
    p.write_text(source.replace(before,after))
    with (d/f"mutant-{i}.log").open("w") as log:
        subprocess.run([os.environ["LASER"],"build",p,"--release","--lean","--target=native64","--emit-abi",d/"mut","--static-lib",d/"mut/libchanged.a"],stdout=log,stderr=log,check=True)
        (d/"src/main.rs").touch()
        subprocess.run(["cargo","rustc","--offline","--locked","--release","--bin","balance-oracle","--","-Lnative="+str(d/"mut"),"-lstatic=changed"],stdout=log,stderr=log,check=True)
        run=subprocess.run([os.environ["CARGO_TARGET_DIR"]+"/release/balance-oracle"],stdout=log,stderr=log,timeout=10)
    assert run.returncode!=0 and "panicked" in (d/f"mutant-{i}.log").read_text(),before
    print("rejected",i,"native",flush=True)
