import shutil


def generate(run,build,tree):
    for name,path,first,last in [
        ("checkpoint","session/api/src/lib.rs","pub fn checkpoint(","/// Write one record"),
        ("digest","session/src/lib.rs","pub(crate) fn digest(","pub enum Started"),
    ]:
        body=(tree/path).read_text()
        start=body.index(first)
        (build/(name+".rs")).write_text(body[start:body.index(last,start)])
    shutil.copy("oracle/generated.rs",build)
    run("rustc","--edition=2021","-O","generated.rs","-L.","-lstatic=hosting")
    n,names,accepted,found=map(int,run("./generated").split())
    assert n==1000000 and 0<names<n and 0<accepted<n and 0<found<n
    return dict(registry_steps=10000,cases_per_operation=n,names=names,accepted_checkpoint_prefixes=accepted,found_samples=found)
