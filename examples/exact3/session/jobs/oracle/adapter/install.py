"""Install K owners in a scratch session, keeping host operations and all tests."""
from pathlib import Path


def handles(src):
    # The inline test builds a Work with finished: None. Keep that field
    # only in test builds. Real completion timestamps live in K rows.
    work=src[:src.index("struct Wait {")].replace("    collections::BTreeMap,\n","")
    work=work.replace("    finished: Option<Instant>,","    #[cfg(test)]\n    #[allow(dead_code)]\n    finished: Option<Instant>,")
    blocked=src[src.index("impl Handles {"):src.index("    pub fn blocked_host")]
    spawn=Path("oracle/adapter/workers.rs").read_text()
    tests=src[src.index("#[cfg(test)]\nmod tests {"):]
    return work+Path("oracle/adapter/registry.rs").read_text()+blocked+"}\n"+spawn+tests


def paint(src):
    prelude=src[:src.index("const PREPARING:")]
    prelude=prelude.replace("        atomic::{AtomicU8, Ordering},\n","").replace("Arc, Mutex, Weak","Arc, Mutex")
    types=src[src.index("pub(crate) enum Edit"):src.index("#[derive(Default)]\nstruct Queue")]
    declaration=Path("oracle/adapter/design.rs").read_text()
    ingress=src[src.index("/// Ingress orders"):src.index("                if let Some(prior)")]
    ingress=ingress.replace("app.map(Path::to_path_buf)","app.map(app_copy)")
    posts="""                let permit = Permit::issue(&mut queue);
                queue.record(&host, target, &permit);
"""
    return (prelude+types+Path("oracle/adapter/record.rs").read_text()+"\n"+Path("oracle/adapter/queue.rs").read_text()+"\n"
            +declaration+"\n"+ingress+posts+src[src.index("                return actor.send(Msg::Edit"):])

def install(tree):
    for name,overlay in [("handles",handles),("paint_requests",paint)]:
        path=tree/f"session/src/{name}.rs"
        original=path.read_text()
        src=overlay(original)
        assert src.endswith(original[original.index("#[cfg(test)]\nmod tests {"):])
        path.write_text(src)
