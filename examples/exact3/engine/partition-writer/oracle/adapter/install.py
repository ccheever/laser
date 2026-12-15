"""Install complete adapters. Preserve every test and fixture from the pin."""
from pathlib import Path
import shutil

def install(crate):
    adapter=Path(__file__).parent
    shutil.copyfile(adapter/'build.rs',crate/'build.rs')
    shutil.copytree(adapter/'src',crate/'src',dirs_exist_ok=True)
    shutil.copytree(adapter/'examples',crate/'examples',dirs_exist_ok=True)
