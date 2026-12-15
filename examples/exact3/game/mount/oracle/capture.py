import gzip, os, re, shutil, subprocess as sp
from pathlib import Path

def capture(tmp, flags, which, contacts=False):
    root=Path.cwd()
    game=Path(os.environ['RUST_TREE'])/'game'
    dst=tmp/('capture-'+which)
    dst.mkdir()
    (dst/"host").symlink_to(game/"host")
    tests=dst/'mount/tests'
    shutil.copytree(game/'mount/tests',tests)
    script=tests/'script/mod.rs'
    s=script.read_text()
    for needle,log in [
        ('self.recorder.submit(id, f);','"submit {id:?} {:?}",f.commands'),
        ('trace.replies);','"poll {replies:?}"'),
        ('t.deadlines.push(deadline);','"deadline {deadline:?} {} {}",t.now,t.asking'),
        ('self.trace.borrow_mut().asking = enabled;', '"updates {enabled}"'),
        ('t.expiry_requests.push(id);','"expires {id:?} {began}"'),
        ('self.trace.borrow_mut().registers.push(d.generation());','"register {} {b:?}",d.generation()'),
        ('t.rate.push(hz.get());','"rate {surface:?} {hz}"'),
        ('t.sizes.push(p);','"attach {surface:?} {p:?}"'),
        ('self.trace.borrow_mut().sizes.push(p);','"resize {p:?}"'),
        ('t.log.push("detach");','"detach"'),
        ('fn output(&mut self, v: Output) {','"output {v:?}"'),
        ('fn view(&mut self, f: ViewFacts) -> Result<[u32; 2], Refusal> {','"view {f:?}"'),
        ('self.trace.borrow_mut().clocks.push(c);','"frame {c:?}"'),
        ('t.events.push(e);','"event {e:?} {w:?}"'),
        ('fn replies(&mut self, r: &[Reply]) {','"reply {r:?}"'),
        ('self.trace.borrow_mut().saves.push(w);','"save {w:?}"'),
        ('self.trace.borrow_mut().log.push("world dropped");','"world dropped"'),
        ('self.trace.borrow_mut().log.push("device dropped");','"device dropped"'),
        ('self.0.borrow_mut().bindings_released += 1;', '"release"'),
        ('fn envelope(&mut self, b: &[u8], aside: Option<&Refusal>) -> Result<(), Refusal> {','"envelope {aside:?} {b:?}"'),
        ('fn admit(&mut self, i: Input<\'_, E>) -> Result<(), Refusal> {','"admit {i:?}"'),
    ]:
        assert s.count(needle)==1,needle
        s=s.replace(needle,needle+'\n        capture(format_args!('+log+'));')
    s=s.replace("        Ok(answer)",'        capture(format_args!("answer {answer:?}"));\n        Ok(answer)')
    script.write_text(s+(root/'oracle/capture.rs').read_text())
    cmd=["rustc","--edition=2021","--test",tests/"drive.rs","-o",dst/"driver",*flags]
    if contacts: cmd+=["--cfg","exact_game_two_contacts"]
    sp.run(cmd,check=True,cwd=dst)
    data=dst/"observed"
    run=sp.run([dst/"driver","--test-threads=1"],env=dict(os.environ,GM_TRACE=str(data)),cwd=dst,text=True,stdout=sp.PIPE)
    (dst/'log').write_text(run.stdout)
    run.check_returncode()
    rows=data.read_bytes()
    return rows

def upload(rows):
    name=b"scheduling::both_command_only_uploads_are_submitted_and_polled "
    tokens=['register','view','attach','output FreshPresses','updates true','deadline','frame','submit','release','poll','reply','rate','output RecordReady','expires','updates false','detach','event Hide','event Detach','world dropped']
    result=[]
    for line in rows.splitlines():
        if not line.startswith(name): continue
        call=line[len(name):].decode()
        if call.startswith("answer ") or call=="device dropped": continue
        result.append(next(i for i,t in enumerate(tokens,1) if call.startswith(t)))
    assert len(result)>20
    return bytes(result).hex()+'\n'

def drive_case(root):
    expected=(root/'oracle/upload.txt').read_text().strip()
    data=''.join('\\x%02x'%v for v in bytes.fromhex(expected))
    return (root/'oracle/drive.lsrk').read_text()+f'\npub fn test_gm_upload() -> bool:\n\tfacets fuel\n\treturn gm_drive(b"{data}")\n'
