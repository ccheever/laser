"""Install K owners in a scratch session, keeping host operations and all tests."""
from pathlib import Path


def handles(src):
    # The inline test builds a Work with finished: None. Keep that field
    # only in test builds. Real completion timestamps live in K rows.
    work=src[:src.index("struct Wait {")].replace("    collections::BTreeMap,\n","")
    work=work.replace("    finished: Option<Instant>,","    #[cfg(test)]\n    #[allow(dead_code)]\n    finished: Option<Instant>,")
    blocked=src[src.index("impl Handles {"):src.index("    pub fn blocked_host")]
    start=src[src.index("    pub fn start("):src.index("        let mut parts =")]
    start+="        if !k::ses_handle_valid(host.as_bytes()).unwrap() {\n"
    start+=src[src.index("            return Err(Refused::new("):src.index("    pub fn finish(")]
    start=start.replace('format!("{session}/open-{}", self.work.len() + 1)','self.work.key(&session, false)')
    verify=src[src.index("    pub fn verify("):src.index("    pub fn list(")]
    verify=verify.replace('format!("{name}/verify-{n}")','self.work.key(&name, true)')
    spawn=(start+verify).replace("finished: None,","#[cfg(test)] finished: None,")
    join=src[src.index("    pub fn join("):src.index("impl Drop for Handles")]
    tests=src[src.index("#[cfg(test)]\nmod tests {"):]
    return work+Path("oracle/adapter/registry.rs").read_text()+blocked+spawn+join+tests


def paint(src):
    prelude=src[:src.index("const PREPARING:")]
    types=src[src.index("pub(crate) enum Edit"):src.index("#[derive(Default)]\nstruct Queue")]
    declaration=src[src.index("    fn declaration("):src.index("    fn barrier(")]
    ingress=src[src.index("/// Ingress orders"):src.index("                if let Some(prior)")]
    posts="""                let permit = Arc::new(Permit::default());
                queue.record(&host, target, &permit);
"""
    return (prelude+types+Path("oracle/adapter/queue.rs").read_text()+"\nimpl Queue {\n"
            +declaration+"}\n"+ingress+posts+src[src.index("                return actor.send(Msg::Edit"):])

def install(tree):
    for name,overlay in [("handles",handles),("paint_requests",paint)]:
        path=tree/f"session/src/{name}.rs"
        original=path.read_text()
        src=overlay(original)
        assert src.endswith(original[original.index("#[cfg(test)]\nmod tests {"):])
        path.write_text(src)
