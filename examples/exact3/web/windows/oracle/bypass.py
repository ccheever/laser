"""Early-return mutants in the generated bindings. Production stays unchanged."""
import os,re,subprocess
def check(run,work,stage):
    names=[]
    def stop(m):
        name=m.group(1)
        names.append(name)
        return m[0]+'\n    if std::env::var("BYPASS").as_deref()==Ok("'+name+'") {return Ok(Default::default())}'
    code=(work/'windows.rs').read_text()
    changed=re.sub(r'(?m)^pub fn (web_(?:resource_navigation_shell|window|grouped|margin|height|transition|list_window|reach)\w*|motion_transitions_parse)\(.*\) -> Result<.*\{',stop,code)
    assert names and len(names)==len(set(names))
    observer=work/'checked.rs'
    observer.write_text(changed)
    os.environ['CHECKED_BINDINGS']=str(observer)
    exe=work/'bypass'
    run('rustc','--edition=2021','-O','oracle/bypass.rs','-L',work,'-lstatic=windows','-o',exe)
    run(exe)
    stage['early_return_command']='BYPASS=<symbol> $TMPDIR/bypass'
    for name in names:
        result=subprocess.run([exe],env=dict(os.environ,BYPASS=name),capture_output=True)
        assert result.returncode!=0 and b'panicked' in result.stderr,name
    stage['early_return_refused']=names
