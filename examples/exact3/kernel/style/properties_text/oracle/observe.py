from pathlib import Path
import shutil

def install(root,integrated):
    p=Path(__file__).with_name('pack.inc')
    shutil.copy(p,root/'examples/pt_pack.inc')
    if integrated:shutil.copy(p,root/'src/pt_pack.inc')
    shutil.copy(p.with_name('fields.inc'),root/'examples/pt_fields.inc')
