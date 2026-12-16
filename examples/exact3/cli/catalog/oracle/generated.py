"""Run the original typed TOML reader and JSON constructor in process."""
import json
from pathlib import Path
from tables import fixtures


def stage(work,oracle,tree):
    (work/'minimum.toml').write_bytes(next(raw for name,raw,_ in fixtures(b'') if name=='minimum'))
    src=(tree/'cli/build.rs').read_text()
    generation=src[src.index('    let mut global ='):src.index('    let out = PathBuf')]
    unit='mod pinned {\n'+src+'''
    pub fn span(text: &str) -> Option<std::ops::Range<usize>> {
        toml::from_str::<Table>(text).err().unwrap().span()
    }

    pub fn answer(text: &str) -> (usize, String) {
        let table: Table=match toml::from_str(text) {
            Ok(t)=>t,
            Err(e)=>return (1,format!("error: tables/operations.toml does not parse: {e}\\n")),
        };
''' + generation + '''
        (0,generated)
    }
}
''' + (oracle/'generated.rs').read_text()
    (work/'generated.rs').write_text(unit)


def compare(run,oracle):
    stage(run.work,oracle,run.tree)
    run.link(run.work/'generated.rs','generated','-L','.','-lstatic=manual')
    result=json.loads(run.run(run.work/'generated'))
    assert len(result)==3 and all(sum(r)>=1_000_000 and min(r)>0 for r in result)
    return dict(zip(['table','output','git_text'],result))
