from pathlib import Path
import shutil

base=Path('sun/oracle').resolve()
def harvest(run,work,src,flags,update):
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,base/'reference.rs','-o','sun_stock')
    raw=run('./sun_stock',binary=True)
    path=base/'rooms.hex'
    if update: path.write_text(raw.hex()+'\n')
    assert raw==bytes.fromhex(path.read_text())

def cases(info,literal):
    raw=bytes.fromhex((base/'rooms.hex').read_text())
    assert len(raw)==208
    info['vectors']={'room':(len(raw)-16)//12}
    return literal('G3_SUN_CASES',raw)+(base/'tests.lsrk').read_text()

mutations=[('let gap: f32=3.25','let gap: f32=3.0'),('if shadows.quality==0','if shadows.quality==1')]
