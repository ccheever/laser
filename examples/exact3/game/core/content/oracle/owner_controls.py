"""Bypass one generated host method at a time and require a failed observation."""
import os,re,subprocess
from pathlib import Path
src=Path('abi/sealed.rs').read_text()
methods=[]
def trace(m):
    name=m[2]
    if name in {"destroy","restart"}: return m[0]
    methods.append(name)
    answer="Err(Error::Trap)" if name in {"new","create"} else "Ok(Default::default())"
    return m[1]+f'''
        if std::env::var("CONTENT_OWNER_SKIP").as_deref()==Ok("{name}") {{
            eprintln!("skipped {name}");
            return {answer};
        }}
        let result= (|| {{ {m[3]}
        }})();
        if result.is_ok() && std::env::var("CONTENT_OWNER_REPLACE").as_deref()==Ok("{name}") {{
            eprintln!("replaced {name}");
            return {answer};
        }}
        result
    }}'''
traced=re.sub(r'^(    pub fn (?:r#)?(\w+)\(.*\{)\n((?:        .*\n|\n)*)    }',trace,src,flags=re.M)
assert set(methods)==set("new create begin admit seal capture restore inspect read release".split())
Path("abi/controls.rs").write_text(traced)
subprocess.run(["rustc","--edition=2021","-O","-Lnative=.","-lstatic=sealed",
                Path(os.environ["GROUP"])/"oracle/owner.rs","-o","controls"],
               env=dict(os.environ,SEALED_ABI=str(Path('abi/controls.rs').resolve())),check=True)
assert subprocess.check_output(['./controls'])==Path("owner.count").read_bytes()
for mode, verb in [('SKIP','skipped'), ('REPLACE','replaced')]:
    for name in methods:
        env = dict(os.environ, **{f'CONTENT_OWNER_{mode}': name})
        result=subprocess.run(['./controls'],env=env,capture_output=True,timeout=10)
        assert result.returncode and f'{verb} {name}'.encode() in result.stderr, name
        Path(f'{verb}-{name}.log').write_bytes(result.stderr)
    Path(verb).write_text('\n'.join(methods)+'\n')
    print('Owner',verb,'calls detected',*methods)
