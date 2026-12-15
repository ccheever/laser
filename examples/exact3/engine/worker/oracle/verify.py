from pathlib import Path
from collections import Counter
import json
import shutil
import pack


def source():
    # Snapshot 006 shares numeric records. Only the joined program drops
    # the import and makes its single declaration local.
    blocks=[]
    for n in Path('order').read_text().splitlines():
        text=Path(n).read_text()
        if n.endswith('/base/number.lsrk'):
            declaration, text=text.split('\n',1)
            assert declaration=='from "fields.lsrk" import base_Decimal, base_Width'
        if n.endswith('/base/fields.lsrk'):
            text=text.replace('pub record ', 'record ')
        blocks.append(text+'\n')
    return ''.join(blocks)


def verify(work, laser, run):
    program = work / 'worker.lsrk'
    program.write_text(source())
    proof = json.loads(run(laser, 'verify', program, '--lean', '--json'))
    assert proof['ok'] and proof['lean_certify_ok']
    print(run(laser, 'build', program, '--lean', '--release', '--emit-abi',work/'abi',
              '--static-lib',work/'libworker.a').splitlines()[0])
    counts={k:proof[k] for k in ('verified_fns','total_fns','lean_approved_sites','lean_total_sites')}
    residuals=proof['lean_residuals']
    assert len(residuals)==counts['lean_total_sites']-counts['lean_approved_sites']
    counts['runtime_checks']={group:dict(Counter(row['site_kind'] for row in residuals
        if row['fn'].startswith('ew_')==(group=='worker'))) for group in ('worker','vendor')}
    return counts


def native(work, laser, run):
    program=work/'replay.lsrk'
    program.write_text(source()+Path('oracle/replay.lsrk').read_text())
    print(run(laser,'build',program,'--lean','--release','--emit-abi',work/'abi',
              '--static-lib',work/'libreplay.a').splitlines()[0])
    shutil.copy('oracle/compare.rs',work)
    run('rustc','--edition=2021',work/'compare.rs','-L',work,'-l','static=replay','-o',work/'compare')
    return pack.native(pack.load(),work,run)


def scalars(work, run):
    shutil.copy('oracle/scalars.rs', work)
    run('rustc', '--edition=2021', '-O', work/'scalars.rs', '-L', work,
        '-l', 'static=worker', '-o', work/'scalars')
    mappings, readings = map(int, run(work/'scalars').split())
    assert mappings > 2_000_000 and readings > 1_000_000
    print('Unicode mappings', mappings, 'clock readings', readings, flush=True)
    return dict(case_mappings=mappings, clock_readings=readings)
