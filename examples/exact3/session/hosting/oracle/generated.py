from pathlib import Path
import shutil


def generate(run,build,tree,n=1_000_000):
    for name,path,first,last in [
        ("checkpoint","session/api/src/lib.rs","pub fn checkpoint(","/// Write one record"),
        ("digest","session/src/lib.rs","pub(crate) fn digest(","pub enum Started"),
    ]:
        body=(tree/path).read_text()
        start=body.index(first)
        (build/(name+".rs")).write_text(body[start:body.index(last,start)])
    def item(path,start):
        src=(tree/path).read_text()
        i=src.index(start)
        return src[i:src.index("\n}",i)+2]+"\n"
    work=item("engine/api/src/lib.rs","pub struct Work<C>").replace("#[serde(default)]","")
    same=item("session/host/src/lib.rs","pub fn same_request<")
    hosts=(tree/"session/src/hosts.rs").read_text()
    start=hosts.index("    fn truncate_journal(")
    truncate=hosts[start:hosts.index("    fn note_answers(",start)]
    splice=item("session/src/hosts/undo.rs","pub(super) fn argument_splice(")
    (build/"edit_reference.rs").write_text(splice+"impl Held {\n"+truncate+"}\n")
    refs=hosts[hosts.index("fn remember_releases"):hosts.index("#[cfg(test)]\n#[derive(Default)]\nstruct ReleaseProbe")]
    (build/"reference_tables.rs").write_text("#[derive(Debug,Clone)]\n"+work+same+refs)
    request=Path("oracle/adapter/tables.rs").read_text().split("fn restored(")[0]
    (build/"request.rs").write_text(request.replace("fn same_request(","pub fn same_request("))
    shutil.copy("oracle/generated_tables.rs",build)
    shutil.copy("oracle/generated.rs",build)
    run("rustc","--edition=2021","-O","generated.rs","-L.","-lstatic=hosting")
    cases,names,accepted,found,steps,matched,subjects=map(int,run("./generated",str(n)).split())
    assert cases==n and steps==n
    assert all(0<x<n for x in (names,accepted,found,matched,subjects))
    return dict(registry_steps=steps,cases_per_operation=cases,names=names,accepted_checkpoint_prefixes=accepted,
                found_samples=found,same_requests=matched,build_subjects=subjects)
