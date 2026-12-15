from pathlib import Path
import shutil,os,subprocess
w=Path(os.environ['CARGO_TARGET_DIR'])/'at_seeds'
tree=w/'tree'
def prepare():
    samples=tree/'apple/tool/examples'
    samples.mkdir(exist_ok=True)
    shutil.copyfile('oracle/harvest.rs',samples/'harvest.rs')
    shutil.copyfile('oracle/adapter/wire.rs',samples/'wire.inc')
    p=samples/'harvest.rs'
    p.write_text(p.read_text().replace('mod wire;', '#[path="wire.inc"] mod wire;'))
if __name__ == '__main__':
    prepare()
    with open(w/'vectors.jsonl','w') as f:
        subprocess.run(['cargo','run','--locked','--offline','-p','exact-apple-tool','--example','harvest'],cwd=tree,stdout=f,check=True)
