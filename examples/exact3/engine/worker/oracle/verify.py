from pathlib import Path
import json
import shutil
import pack


def source():
    return ''.join(Path(n).read_text()+'\n' for n in Path('order').read_text().splitlines())


def verify(work, laser, run):
    program = work / 'worker.lsrk'
    program.write_text(source())
    proof = json.loads(run(laser, 'verify', program, '--lean', '--json'))
    assert proof['ok'] and proof['lean_certify_ok']
    print(run(laser, 'build', program, '--lean', '--release', '--emit-abi',work/'abi',
              '--static-lib',work/'libworker.a').splitlines()[0])
    return {k:proof[k] for k in ('verified_fns','total_fns','lean_approved_sites','lean_total_sites')}


def native(work, laser, run):
    program=work/'replay.lsrk'
    program.write_text(source()+Path('oracle/replay.lsrk').read_text())
    print(run(laser,'build',program,'--lean','--release','--emit-abi',work/'abi',
              '--static-lib',work/'libreplay.a').splitlines()[0])
    shutil.copy('oracle/compare.rs',work)
    run('rustc','--edition=2021',work/'compare.rs','-L',work,'-l','static=replay','-o',work/'compare')
    return pack.native(pack.load(),work,run)
