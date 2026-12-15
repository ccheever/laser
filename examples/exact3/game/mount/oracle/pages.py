"""Compare real multi-page polls in scratch copies of the drive harness."""
from pathlib import Path
import os, shutil, subprocess as sp, sys, tempfile
import build, contacts, native, workspace

def run(abi):
    assert (abi/'api.lsrk').read_text()==build.api()
    work=Path(tempfile.mkdtemp(prefix='pages-',dir=abi))
    print(work,flush=True)
    (work/'abi').symlink_to(abi/'abi')
    stock=workspace.stock(work)
    adapter=workspace.prepare(work)
    messages=sp.check_output(['cargo','build','--offline','--locked','--message-format=json',
                              '-p','exact-game-mount'],cwd=stock,text=True)
    flags=native.artifact_flags(messages)
    base=contacts.dependencies(flags)
    lib=work/'libexact_game_mount.rlib'
    sp.run(['rustc','--edition=2021','--crate-type=rlib','--crate-name','exact_game_mount',
            adapter/'mount/src/lib.rs','-o',lib,*base],check=True)
    tests=work/'mount/tests'
    (work/'host').symlink_to(stock/'host')
    shutil.copytree(stock/'mount/tests',tests)
    with (tests/'scheduling/confirmation.rs').open('a') as f:
        f.write('\n'+Path('oracle/pages.rs').read_text())
    outputs=[]
    for label,links in [('reference',flags),('adapted',[*base,'--extern','exact_game_mount='+str(lib),
                                                       '-Lnative='+str(abi),'-lstatic=mount'])]:
        sp.run(['rustc','--edition=2021','--test',tests/'drive.rs','-o',work/label,*links],check=True)
        out=sp.run([work/label,'across_reply_pages','--nocapture'],stdout=sp.PIPE)
        (work/(label+'.out')).write_bytes(out.stdout)
        out.check_returncode()
        lines=[row for row in out.stdout.splitlines() if row.startswith(b'pages ')]
        assert len(lines)==28 and b'1 passed' in out.stdout
        outputs.append(lines)
    assert outputs[0]==outputs[1]
    print(len(outputs[0]),'identical multi-page poll transcripts')

if __name__=='__main__':
    run(Path(sys.argv[1]).resolve())
