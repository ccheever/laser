"""Runtime controls for both standalone and Cargo-compiled directory adapters."""
from pathlib import Path
import re
import shutil


def instrument(bindings):
    # Only successful K calls reach Ok(out_ret) in the generated wrappers.
    def inject(match):
        name=match[1]
        change=("choice.contained = !choice.contained;" if name=="ses_transport_root_step"
                else "dst[0] ^= 1;")
        return match[0].replace("Ok(out_ret)",f'if super::watch::take("{name}") {{ {change} }}\n    Ok(out_ret)')
    names=set(re.findall(r'"(ses_\w+)"',Path("oracle/witness.rs").read_text()))
    pattern=r"^pub fn ("+"|".join(sorted(names))+r")\(.*?^    Ok\(out_ret\)"
    code,count=re.subn(pattern,inject,bindings,flags=re.M|re.S)
    assert count==len(names)>0
    return code+"\n"+Path("oracle/watch.rs").read_text()


def entries(code):
    return re.findall(r"^pub(?:\(super\))? fn (\w+)\(",code,re.M)


def bypasses(code):
    # This second executable can return the original Rust answer before
    # or after each adapter body. Also exercise the all-Rust replacement.
    def replace(match):
        header,name,params,body=match.groups()
        args=", ".join(x.split(":")[0].strip() for x in params.split(","))
        function={"canonical_destination":"destination","under_session_root":"under",
                  "ignore_session_root":"ignore"}.get(name,name)
        module="std::path" if name=="absolute" else "exact_session"
        stock=f"{module}::{function}({args})"
        # Reproduce the original file contents as well as the Ok value.
        reset='std::fs::remove_file(root.join(".gitignore")).unwrap();' if name=="ignore_session_root" else ""
        return header+'''
    let fault=std::env::args().nth(2).unwrap_or_default();
    if fault=="skip_NAME" { return STOCK; }
    let result=(|| {BODY
    })();
    if fault=="replace_NAME" { RESET STOCK } else { result }
}'''.replace("RESET",reset).replace("NAME",name).replace("STOCK",stock).replace("BODY",body)
    changed,n=re.subn(r"^(pub(?:\(super\))? fn (\w+)\(([^)]*)\)[^\n]*\{)(.*?)^\}",replace,code,flags=re.M|re.S)
    assert n==len(entries(code))>0
    return changed


def original_adapter(dest, standalone):
    original=(dest/"directories.rs").read_text()
    if standalone:
        digest=(dest/"reference.rs").read_text().split("\n",1)[1].split("\n}",1)[0]+"\n}"
        original=original.replace("use super::digest;",digest)
    original+="\npub(super) fn absolute(p: &Path) -> io::Result<PathBuf> { std::path::absolute(p) }\n"
    assert "ses_" not in original
    return original


def prove(run,exe,stock,code,dest):
    names=entries(code)
    observed=run(exe,"proof",cwd=dest).stdout
    assert sorted(re.findall("^observed (\\w+)$",observed,re.M))==sorted(names)
    rejected=[]
    for name in names:
        for mode in ("skip","replace"):
            seed=mode+"_"+name
            p=run(exe,"proof",seed,cwd=dest,check=False)
            assert p.returncode and "bypassed "+name in p.stderr,(seed,p.stderr[-500:])
            rejected.append(seed)
    for mode in ("host","generated"):
        p=run(stock,mode,cwd=dest,check=False)
        assert p.returncode and "bypassed socket" in p.stderr,(mode,p.stderr[-500:])
        rejected.append(mode+"_all")
    print(len(names),"directory entries observed,",len(rejected),"Rust substitutions rejected",flush=True)
    return dict(entries=names,rejected=rejected)


def installed(run,work,dest):
    # Separate test-only compilation after the untouched suites have run.
    root=work/"session"
    source=root/"src/directories.rs"
    binding=root/"ses_bindings/lib.rs"
    code=source.read_text()
    original=binding.read_text()
    test=root/"src/directories/transport_witness"
    test.mkdir(parents=True)
    try:
        # Keep the original module including its private visibility boundary.
        shutil.copyfile(dest/"directories.rs",test/"directories.rs")
        shutil.copyfile(dest/"reference.rs",test/"mod.rs")
        binding.write_text(instrument(original))
        extra=('''
#[cfg(test)]
mod transport_witness {
    use crate::directories as adapted;
    #[path = "mod.rs"]
    mod reference;
    #[test]
    fn depends_on_k() { compare(); }
'''+
                          Path("oracle/witness.rs").read_text()+"\n}\n")
        source.write_text(code+extra)
        case="directories::transport_witness::depends_on_k"
        p=run("cargo","test","--offline","--locked","-p","exact-session","--lib","--",case,
              "--exact","--nocapture","--test-threads=1",cwd=work)
        seen=re.findall(r"observed (\w+)",p.stdout)
        assert sorted(seen)==sorted(entries(code)) and "1 passed; 0 failed" in p.stdout,p.stdout[-1000:]
        source.write_text(original_adapter(dest,False)+extra)
        negative=run("cargo","test","--offline","--locked","-p","exact-session","--lib","--",case,
                     "--exact","--nocapture","--test-threads=1",cwd=work,check=False)
        assert negative.returncode==101 and "bypassed socket" in negative.stdout+negative.stderr
        assert "0 passed; 1 failed" in negative.stdout
        print("Installed directory entries observed",len(seen),"Rust-only replacement rejected",flush=True)
        return dict(entries=seen,stock_rejected=True)
    finally:
        binding.write_text(original)
        source.write_text(code)
        shutil.rmtree(test)
