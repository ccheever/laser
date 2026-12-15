from pathlib import Path
import os,subprocess
def api():
    return '\n'.join(Path(line+'.lsrk').read_text() for line in Path('order').read_text().splitlines())
if __name__=="__main__":
    tmp=Path(os.environ["TMPDIR"])
    (tmp/"api.lsrk").write_text(api())
    subprocess.run([os.environ["LASER"],"build","api.lsrk","--lean","--release","--emit-abi","abi","--static-lib","libmount.a"],cwd=tmp,check=True)
