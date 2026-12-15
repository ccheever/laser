from pathlib import Path
import shutil, os
here = Path(__file__).resolve().parent
def overlay(target, tree):
    if target.exists():
        shutil.rmtree(target/'contract/lower')
        shutil.copytree(tree/'contract/lower',target/'contract/lower')
    else:
        shutil.copytree(tree, target, symlinks=True, ignore=shutil.ignore_patterns('.git','target'))
    return target/'contract/lower/src'

def harvest(target,tree):
    src=overlay(target,tree)
    with (src/'lib.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod design_harvest;\n')
    shutil.copyfile(here/'harvest.rs',src/'design_harvest.rs')
