"""Instrument provider boundaries only in a disposable copy. Tests are byte identical."""
import collections, json, os, sys
from pathlib import Path

here=Path(__file__).resolve().parent
sys.path.insert(0,str(here.parents[1]/"oracle"))
from workspace import RUST, OUT, mirror, suite, method

def collect():
    work=mirror("jobs_inputs")
    src=work/"layout/api/src"
    log=OUT/"jobs.inputs"
    log.write_text("")
    with (src/"lib.rs").open("a") as f:
        f.write('''
pub(crate) fn jobs_trace(kind:&str, args:&[u64]) {
    use std::io::Write;
    let Ok(path)=std::env::var("LA_TRACE") else {return};
    let mut line=std::thread::current().name().unwrap().to_string();
    line.push(' ');line.push_str(kind);
    for a in args {line.push(' ');line.push_str(&a.to_string());}
    line.push('\\n');
    std::fs::OpenOptions::new().append(true).open(path).unwrap().write_all(line.as_bytes()).unwrap();
}
''')
    path=src/"job.rs"
    s=path.read_text()
    pos=s.index("while budget.remaining > 0 {")
    pre,body=s[:pos],s[pos:]
    body=body.replace("while budget.remaining > 0 {",'''while budget.remaining > 0 {
        let w=self.state.current.as_ref();
        let snapshot=[
            self.state.shaping.as_ref().is_some_and(|s|!s.tables().checking.is_empty()),
            w.is_some(),w.is_some_and(|w|w.batch.is_some()),w.is_some_and(|w|w.posting.is_some()),
            w.is_some_and(|w|w.received<w.requested),w.is_some_and(|w|w.stack.is_empty()),
            w.is_some_and(|w|w.diff.is_some()),
            self.state.reclaim_next && (self.state.arena.has_pending_releases() || !self.state.retired.borrow().is_empty()),
            w.is_some_and(|w|w.root_cold.is_some())];
        let trace=|action:u64| {
            let mut row=snapshot.map(|v|v as u64).to_vec();row.push(action);
            crate::jobs_trace("action",&row);
        };
''',1)
    for token,tag in [
        ("self.check_shape();",1),
        ("let pending = all != 0 || self.applying;",2),
        ("if self.apply_writes(&mut batch.left)",3),
        ("if let Some(batch) = self.post(&mut w)",4),
        ("return Poll::NeedsShaping(ShapeBatch::default());",5),
        ("if let Some(receipt) = diff.step(budget)",6),
        ("self.state.reclaim_next = false;",7),
        ("match self.try_root_cold(&mut w, kind, budget)",8),
        ("let next = self.state.step_frame(&self.tree, budget);",9)]:
        assert token in body
        body=body.replace(token,('if !snapshot[8] {trace(9);}' if tag==9 else f'trace({tag});')+token,1)
    s=pre+body
    s=s.replace("pub trait SolverFrame {","pub trait SolverFrame { fn jobs_provider(&self)->&'static str {core::any::type_name::<Self>()}")
    call="let next = frame.solver.step(&mut ctx, budget);"
    assert s.count(call)==1
    s=s.replace(call,call+"\n"+(here/"record_text.rs").read_text()+(here/"record_nested.rs").read_text())
    s=s.replace("let protected = self.state.cancellations >= 2;",'''let w=self.state.current.as_ref();
        let trace_args=[w.is_some() as u64,w.is_some_and(|w|w.batch.is_some()) as u64,
            w.is_some_and(|w|w.posting.is_some()) as u64,w.map_or(0,|w|w.requested as u64),
            w.map_or(0,|w|w.received as u64),self.state.cancellations as u64];
        let trace=|hold:u64| {let mut row=trace_args.to_vec();row.push(hold);crate::jobs_trace("hold",&row);};
        let protected = self.state.cancellations >= 2;''')
    s=s.replace("return WriteDisposition::Queued;","trace(1);return WriteDisposition::Queued;",1)
    s=s.replace("self.cancel();\n        let mut all","trace(0);self.cancel();\n        let mut all",1)
    s=method(s,"pool_slot","let result={","};crate::jobs_trace(\"pool\",&[solver as u64,result.unwrap_or(3) as u64]);result")
    s=method(s,"factory",'crate::jobs_trace("factory",&[solver as u64]);')
    s=method(s,"charge","let before=*self;let ok=(||{","})();crate::jobs_trace(\"budget\",&[before.remaining as u64,before.spent as u64,units as u64,ok as u64,self.remaining as u64,self.spent as u64]);ok",start=s.index("impl Budget {"))
    path.write_text(s)
    path=src/"job/cold.rs"
    s=method(path.read_text(),"tx_root_cold_ok","let answer={",'''};crate::jobs_trace("cold",&[work.record_observations as u64,q.solver as u64,
            matches!(input,CacheInput::Box(..)) as u64,self.state.patched_live.contains_key(&q.node) as u64,
            self.state.bookmarks.get(&q.node).is_some() as u64,self.tree.style(q.node).display.is_grid_lanes() as u64,
            answer as u64]);answer''')
    path.write_text(s)
    path=src/"shaper.rs"
    s=method(path.read_text(),"accepts_glyph","let answer={",'''};if self.paragraph=="xé水z"{
        crate::jobs_trace("rtl",&[self.target.start as u64,self.target.end as u64,self.level.0 as u64,
            previous.is_some() as u64,previous.unwrap_or(0) as u64,glyph.cluster as u64,answer as u64]);}answer''')
    path.write_text(s)
    for f in (RUST/"layout/api/tests").rglob("*.rs"):
        assert f.read_bytes()==(work/f.relative_to(RUST)).read_bytes()
    result=suite(work,"exact-layout","--test","jobs","--test","frame_stack","--","--test-threads=1",env={"LA_TRACE":str(log)})
    traces=collections.defaultdict(list)
    parent_turns={}
    for line in log.read_text().splitlines():
        case,op=line.split(" ",1)
        if op.startswith("nested "):
            # A new parent has no pending child. Only an actual parent
            # call advances it, independently of the oracle's reply.
            _,node,_,_,child,*_=op.split()
            turn=0
            if int(node)&0xffffffff==0:
                if int(child): turn=parent_turns[case]
                parent_turns[case]=turn+1
            op="nested "+str(turn)+" "+op.split(" ",1)[1]
        traces[case].append(op)
    assert len(traces)==result["passed"], (result,list(traces))
    rows=sorted({op for seq in traces.values() for op in seq})
    lookup={v:i for i,v in enumerate(rows)}
    corpus=dict(rows=rows,cases={k:[lookup[op] for op in v] for k,v in sorted(traces.items())})
    return result,json.dumps(corpus,ensure_ascii=False,sort_keys=True,separators=(",",":"))+"\n"

if __name__=="__main__":
    result,actual=collect()
    (OUT/"jobs-calls.json").write_text(actual)
