"""Build the stock implementation into a separate example crate."""
from pathlib import Path
import re
import shutil


def generated(svg, rust, run):
    out = svg/"examples/generated"
    if out.exists():
        shutil.rmtree(out)
    shutil.copytree(rust/"host/svg-file/src",out)
    (out/"lib.rs").rename(out/"main.rs")
    with (out/"main.rs").open("a") as f:
        f.write("\n"+Path("oracle/generated.rs").read_text())
    log = run("cargo","run","--offline","--locked","-p","exact-svg-file",
              "--config","profile.dev.package.exact-svg-file.opt-level=2",
              "--example","generated",cwd=svg)
    count=int(re.search(r"compared (\d+)",log)[1])
    assert count>=1_000_000
    shutil.rmtree(out)
    return count


def calls(svg,run,skip=False):
    # Independent assertions, including a hand-built Document so that a
    # failed parse cannot hide an untested islands method.
    src=svg/"src"
    test=svg/"tests/calls.rs"
    shutil.copy("oracle/calls.rs",test)
    replacements = {
        "lib":dict(sniff="false",natural="None",size="(0.,0.)",read="Self::default()",
                   fmt="Ok(())",parse='Err(Error::at(1,"".to_owned()))',islands="false"),
        "xml":dict(decode="Ok(String::new())",root_tag="None",
                   tokenize='Err(Error::at(1,"".to_owned()))'),
    }
    before = {}
    try:
        if skip:
            for file,changes in replacements.items():
                path=src/(file+".rs")
                body=before[path]=path.read_text()
                for name,reply in changes.items():
                    pos=body.index("{",body.index("fn "+name+"("))+1
                    body=body[:pos]+" return "+reply+";"+body[pos:]
                path.write_text(body)
        log=run("cargo","test","--offline","--locked","-p","exact-svg-file",
                "--test","calls",cwd=svg,reject=skip)
        status="FAILED" if skip else "ok"
        actual=sorted(re.findall(r"^test call_(\w+) \.\.\. "+status+"$",log,re.M))
        assert actual==sorted(k for changes in replacements.values() for k in changes), log[-900:]
        return actual
    finally:
        test.unlink()
        for path,body in before.items():
            path.write_text(body)


def trace_calls(svg, run, stock=False):
    """Record successful ABI returns by test thread, including all XML modes."""
    bindings = svg/"src/bindings.rs"
    saved = None
    if not stock:
        saved = bindings.read_text()
        # Instrument the binding after the external call and its status check.
        pattern = r"(let st = unsafe \{ laser_(svg_\w+)\(.*?\n    LaserError::from_status\(st\)\?;)"
        def marker(m):
            label = m[2] + ("-{mode}" if m[2]=="svg_xml" else "")
            return m[1]+f'\n    eprintln!("K_RETURN {{}} {label}", std::thread::current().name().unwrap());'
        bindings.write_text(re.sub(pattern, marker, saved))
    log = []
    def observe(*args, **kwargs):
        log.append(run(*args,"--","--show-output",**kwargs))
        return log[-1]
    try:
        names = calls(svg, observe)
    finally:
        if saved is not None:
            bindings.write_text(saved)
    seen = set(re.findall(r"K_RETURN call_(\w+) svg_([\w-]+)",log[0]))
    required = {name:{name} for name in names}
    required.update(read={"read_attr"},fmt={"display"},decode={"xml-2"},root_tag={"xml-1"},tokenize={"xml-0"},
                    parse={"parse","sheet","cascade","presentation","attribute","families"})
    missing = {name:sorted(symbols-{s for n,s in seen if n==name})
               for name,symbols in required.items()}
    if stock:
        assert not seen and all(missing.values()), missing
        return sorted(missing)
    assert not any(missing.values()), missing
    return {name:sorted(s for n,s in seen if n==name) for name in names}
