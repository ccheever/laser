"""Bypass one generated host method at a time and require a failed observation."""
import os,re,subprocess
from pathlib import Path
src=Path('abi/sealed.rs').read_text()
methods=[]
def trace(m):
    name=m[2]
    if name in {"destroy","restart"}: return m[1]
    methods.append(name)
    answer="Err(Error::Trap)" if name in {"new","create"} else "Ok(Default::default())"
    return m[1]+f'''
        if std::env::var("CONTENT_OWNER_SKIP").as_deref()==Ok("{name}") {{
            eprintln!("skipped {name}");
            return {answer};
        }}'''
traced=re.sub(r'^(    pub fn (?:r#)?(\w+)\(.*\{)$',trace,src,flags=re.M)
assert set(methods)==set("new create begin admit seal capture restore inspect read release".split())
Path("abi/controls.rs").write_text(traced)
subprocess.run(["rustc","--edition=2021","-O","-Lnative=.","-lstatic=sealed",
                Path(os.environ["GROUP"])/"oracle/owner.rs","-o","controls"],
               env=dict(os.environ,SEALED_ABI=str(Path('abi/controls.rs').resolve())),check=True)
assert subprocess.check_output(['./controls'])==Path("owner.count").read_bytes()
for name in methods:
    result=subprocess.run(['./controls'],env=dict(os.environ,CONTENT_OWNER_SKIP=name),capture_output=True,timeout=10)
    assert result.returncode and f'skipped {name}'.encode() in result.stderr, name
    Path(f'{name}.log').write_bytes(result.stderr)
Path('skipped').write_text('\n'.join(methods)+'\n')
print('Owner skipped calls detected',*methods)
