"""A negative control on the Rust side of every exported store operation."""
import re
import shlex
import subprocess as sp


def instrument(d,env):
    # Keep compiler output intact. Only the test crate enables the switch.
    stub="""
    #[cfg(test)]
    {
        static SKIP:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        if *SKIP.get_or_init(||std::env::var_os("EXACT_WEB_TEST_SKIP_K").is_some()){
            return Ok(Default::default());
        }
    }
"""
    text=(d/"web.rs").read_text()
    guarded,n=re.subn(r"(?m)^pub fn sw_\w+\([^\n]*?\) -> Result<[^\n]*?\{",
                      lambda m:m[0]+stub,text)
    assert n==text.count("pub fn sw_")>0
    (d/"guarded.rs").write_text(guarded)
    env.pop("EXACT_WEB_TEST_SKIP_K",None)
    env["SW_BINDINGS"]=str(d/"guarded.rs")
    return n


def negative(tree,d,env,n):
    name="native::crc_tests::crc32_forms_agree_at_every_length_and_alignment"
    args=["cargo","test","--release","--offline","--locked","-p","exact-store-web",
          "-p","exact-store-web-host","--","--exact",name]
    p=sp.run(args,text=True,cwd=tree,env=dict(env,EXACT_WEB_TEST_SKIP_K="1"),
             stdout=sp.PIPE,stderr=sp.STDOUT)
    (d/"negative.log").write_text(p.stdout)
    assert p.returncode and f"test {name} ... FAILED" in p.stdout,p.stdout[-1800:]
    assert f"test {name} ... ok" in (d/"integrated.log").read_text()
    return dict(command="EXACT_WEB_TEST_SKIP_K=1 "+shlex.join(args),entries=n,
                rejected=name,exit_status=p.returncode)
