"""Install complete adapters. Preserve every test and fixture from the pin."""
from pathlib import Path
import os,shutil

def install(crate,base):
    adapter=Path(__file__).parent
    os.environ['PW_BUILD']=str(base)
    shutil.copyfile(adapter/'build.rs',crate/'build.rs')
    shutil.copytree(adapter/'src',crate/'src',dirs_exist_ok=True)
    shutil.copytree(adapter/'examples',crate/'examples',dirs_exist_ok=True)
