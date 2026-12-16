"""A negative control on the Rust side of every exported store operation."""
import re
import shlex
import subprocess as sp


def instrument(d,env):
    # Keep compiler output intact. Only the test crate enables the switch.
    # EXACT_WEB_TEST_SKIP_K=1 skips every export; any other value skips
    # the exports whose names begin with it.
    stub="""
    #[cfg(test)]
    {
        static SKIP:std::sync::OnceLock<Option<String>>=std::sync::OnceLock::new();
        if let Some(skip)=SKIP.get_or_init(||std::env::var("EXACT_WEB_TEST_SKIP_K").ok()){
            if skip=="1" || NAME.starts_with(skip.as_str()){
                return Ok(Default::default());
            }
        }
    }
"""
    text=(d/"web.rs").read_text()
    guarded,n=re.subn(r"(?m)^pub fn (sw_\w+)\([^\n]*?\) -> Result<[^\n]*?\{",
                      lambda m:m[0]+stub.replace("NAME",'"'+m[1]+'"'),text)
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
    rows=[]
    # A complete row's own exports, skipped alone, fail a test that passes
    # with them: the Rust left in the row cannot answer without K.
    for row,prefix,test in ROWS:
        args=["cargo","test","--release","--offline","--locked","-p","exact-store-web","--","--exact",test]
        q=sp.run(args,text=True,cwd=tree,env=dict(env,EXACT_WEB_TEST_SKIP_K=prefix),
                 stdout=sp.PIPE,stderr=sp.STDOUT)
        assert q.returncode and f"test {test} ... FAILED" in q.stdout,q.stdout[-1800:]
        assert f"test {test} ... ok" in (d/"integrated.log").read_text()
        rows.append(dict(row=row,command=f"EXACT_WEB_TEST_SKIP_K={prefix} "+shlex.join(args),
                         rejected=test,exit_status=q.returncode))
    return dict(command="EXACT_WEB_TEST_SKIP_K=1 "+shlex.join(args),entries=n,
                rejected=name,exit_status=p.returncode,rows=rows)


# values.rs: with only its gather turn answered by the stub, the host
# has no operation to perform and stops.
ROWS=[("store/web/src/native/runs/values.rs","sw_value_gather",
       "native::runs::values::advice_tests::values_checks_file_length_before_allocating_value_buffers")]
