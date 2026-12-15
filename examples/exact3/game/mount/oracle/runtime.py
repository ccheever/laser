"""Audit completed calls in the generated, disposable test bindings."""
from pathlib import Path
import json, os, re, subprocess as sp

def instrument(src):
    # No counters in production K. One file per completed binding per
    # test binary, written only after the native call returned success.
    path=src/'api.rs'
    def marker(match):
        name=match[1]
        extra=''
        if name=='gm_forecast':
            extra="""
    if let Some(dir) = std::env::var_os("GM_OPERATIONS") {
        std::fs::write(std::path::Path::new(&dir).join(op.to_string()), b"ok").unwrap();
    }"""
        return match[0]+extra+'''
    static SEEN: std::sync::Once = std::sync::Once::new();
    SEEN.call_once(|| {
        if let Some(dir) = std::env::var_os("GM_CALLS") {
            std::fs::write(std::path::Path::new(&dir).join("'''+name+'''"), b"ok").unwrap();
        }
    });'''
    code=path.read_text()
    text=re.sub(r'pub fn (gm_\w+|gh_pixels)\([^\n]+\{\n(?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;',marker,code)
    needed=set(re.findall(r'^pub fn (gm_\w+|gh_pixels)\(',code,re.M))
    assert needed and text.count('static SEEN:')==len(needed)
    path.write_text(text)
    return needed

def check(tmp,expected):
    observed={n.name for n in (tmp/'calls').iterdir() if n.read_bytes()==b'ok'}
    assert observed==expected,("missing completed calls",sorted(expected-observed))
    (tmp/'bindings.json').write_text(json.dumps(sorted(observed)))
    print(len(observed),"verified bindings",flush=True)

def limits(tmp,flags,name):
    binary=tmp/("limits-"+name)
    cmd=["rustc","--edition=2021","oracle/limits.rs","-o",binary,*flags]
    if name=="adapter": cmd.append("-lstatic=mount")
    sp.run(cmd,check=True)
    env=os.environ.copy()
    if name=="adapter":
        (tmp/'operations').mkdir()
        env["GM_OPERATIONS"]=str(tmp/'operations')
        if tmp.name!='inline':
            (tmp/'limits-calls/calls').mkdir(parents=True)
            env['GM_CALLS']=str(tmp/'limits-calls/calls')
    data=sp.check_output([binary],env=env)
    (tmp/(name+"-limits.txt")).write_bytes(data)
    assert data==Path('oracle/limits.txt').read_bytes(),data
    if name=="adapter" and tmp.name!='inline':
        check(tmp/'limits-calls',{'gh_pixels','gm_windows','gm_offer','gm_channel','gm_forecast','gm_wall','gm_cap','gm_replace','gm_record','gm_completion'})
        forecast(tmp/'operations')
        for marker in (tmp/'limits-calls/calls').iterdir():
            (tmp/'calls'/marker.name).write_bytes(marker.read_bytes())

# The dedicated public driver calls every Forecast operation, including
# poll_by. Requiring the binding alone would accept an inlined poll_by.
def forecast(path):
    seen={int(p.name) for p in path.iterdir() if p.read_bytes()==b'ok'}
    needed=set(range(15))
    assert seen==needed,("missing forecast operations",sorted(needed-seen))
    return sorted(seen)

def alternate(game,tmp,flags):
    """Two output-equivalent substitutions in a disposable adapter."""
    import contacts,shutil
    copy=tmp/'inline'
    shutil.copytree(game/'mount/src',copy)
    src=copy/'forecast.rs'
    text=src.read_text()
    for old,new in [
        ('gm_wall(self.epoch.0, self.now().0).unwrap()', 'self.epoch.0.saturating_add(self.now().0)'),
        ('(gm_forecast(0, d.has_replies() as u64).unwrap() != 0)', 'd.has_replies()')]:
        assert text.count(old)==1, old
        text=text.replace(old,new)
    src.write_text(text)
    base=contacts.dependencies(flags)
    lib=copy/'libexact_game_mount.rlib'
    sp.run(['rustc','--edition=2021','-Awarnings','--crate-type=rlib','--crate-name','exact_game_mount',copy/'lib.rs','-o',lib,*base],check=True)
    (copy/'calls').mkdir()
    os.environ['GM_CALLS']=str(copy/'calls')
    limits(copy,[*base,'--extern','exact_game_mount='+str(lib)],'adapter')
    del os.environ['GM_CALLS']
    expected=set(json.loads((tmp/'limits-calls/bindings.json').read_text()))
    for test,want in [(lambda:check(copy,expected),('missing completed calls',['gm_wall'])),
                      (lambda:forecast(copy/'operations'),('missing forecast operations',[0]))]:
        try:
            test()
        except AssertionError as e:
            assert e.args[0]==want,e
        else:
            raise AssertionError(('accepted bypass',want))
    (tmp/'inline.json').write_text(json.dumps(['gm_wall','gm_forecast(0)']))
