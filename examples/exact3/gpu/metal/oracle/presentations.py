"""Install the allocator, writer and reader together after both group overlays."""
from pathlib import Path

from overlay_tools import binding, replace, section


def install(tree):
    pacing = tree/"metal/src/pacing.rs"
    surface = tree/"metal/src/surface.rs"
    fragment = Path("shared/adapter/history.rs").read_text()
    replace(pacing, "impl Shared {", binding("history")+fragment+"\nimpl Shared {")
    replace(pacing, "VecDeque::with_capacity(owner::gm_pacing_capacity()", "History::with_capacity(owner::gm_pacing_capacity()")
    replace(pacing, """p.lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .iter()
                    .cloned()
                    .collect()""", "p.lock().unwrap_or_else(|e| e.into_inner()).snapshot()")
    replace(surface, "Mutex<VecDeque<pacing::Presented>>", "Mutex<pacing::History>")
    # gm_history_push calls gm_surfaces_log on the actual header. Retire
    # the old deque operation and its temporary count projection together.
    section(surface, "                    let mut row=gm_surface_slots::GmPresentationLog {",
            "                    let shown=shown.map(", "")
    replace(surface, "log.push_back(pacing::Presented{", "log.push(pacing::Presented{")


def adapter_probe(work, root, run):
    import os
    import shutil
    # Use the same private Rust types and the same adapter as the overlay.
    # Exercise both publication and readback with a changed K implementation.
    generated = (work/"history.rs").read_text()
    header = generated[:generated.index("fn record(")]
    adapter = Path("shared/adapter/history.rs").read_text()
    code = header[:header.rindex("}")]+adapter+"""
    mod gm_history { include!("gm_history.rs"); }

    pub fn compare(alternate: bool, control: &str) {
        let mut ring = History::with_capacity(INSTRUMENT_FRAMES);
        let mut queue = super::VecDeque::with_capacity(INSTRUMENT_FRAMES);
        for i in 0..1205u64 {
            let shown = match i%3 {
                0 => Err(format!("Ω\\0{i}")),
                1 => Err(String::new()),
                _ => Ok((usize::MAX-i as usize, f64::from_bits((1u64<<63)+i))),
            };
            let item = Presented { submission: SubmissionId(u64::MAX-i), shown };
            super::record(&mut queue, item.submission, item.shown.clone());
            ring.push(item);
            if !matches!(i,0|1|598|599|600|1198|1199|1204) { continue; }
            let mut actual = ring.snapshot();
            let mut expected: Vec<_> = queue.iter().cloned().collect();
            if alternate {
                for item in &mut expected { item.submission = SubmissionId(7); }
                expected.reverse();
            }
            if control=="publish" {
                for (n,item) in actual.iter_mut().enumerate() {
                    item.submission = queue[queue.len()-1-n].submission;
                }
            }
            if control=="snapshot" { actual.reverse(); }
            assert_eq!(actual, expected, "stock result: {control}");
            for (a,b) in actual.iter().zip(&expected) {
                if let (Ok((_,x)),Ok((_,y))) = (&a.shown,&b.shown) {
                    assert_eq!(x.to_bits(), y.to_bits());
                }
            }
        }
    }
}
""" + generated[generated.index("fn record("):generated.index("fn main()")] + """
fn main() {
    let key = std::env::args().nth(1).unwrap();
    pacing::compare(key!="ordinary", &key);
}
"""
    source=work/"history_probe.rs"
    source.write_text(code)
    shutil.copyfile(root/"abi/gm_history.rs",work/"gm_history.rs")
    module = work/"gm_history.lsrk"
    original = module.read_text()
    changed = original
    for a,b in [("row.submission=entry.submission","row.submission=7"),
                ("(log.head+i)%600","(log.head+log.count-1-i)%600")]:
        assert changed.count(a)==1
        changed=changed.replace(a,b)
    alternate = work/"alternate.lsrk"
    alternate.write_text(changed)
    run([os.environ["LASER"],"build",alternate,"--release","--lean","--static-lib",work/"libalternate.a"],
        "history-alternate.log")
    exe=work/"history_probe"
    for label,lib,directory in [("ordinary","gm_joined",root),("alternate","alternate",work)]:
        run(["rustc","--edition=2024","-Awarnings",source,"-L",directory,"-lstatic="+lib,"-o",exe],
            "history-compile-"+label+".log")
        run([exe,label],"history-adapter-"+label+".log")
    checks=["publish","snapshot"]
    for name in checks:
        out=run([exe,name],"history-stock-"+name+".log",expected_failure=True)
        assert "stock result: "+name in out
    return checks


def verify(root, run):
    import importlib.util
    spec=importlib.util.spec_from_file_location("metal_history","shared/history.py")
    history=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(history)
    work=root/"history"
    work.mkdir(exist_ok=True)
    assert history.observe(work,run)==history.vectors.read_text()
    result=history.replay(work,run)
    result["stock_refused"]=adapter_probe(work,root,run)
    from history_proof import verify as sweep
    result["sweep"]=sweep(history)
    return result
