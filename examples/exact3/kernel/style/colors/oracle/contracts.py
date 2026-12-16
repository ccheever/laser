"""Check malformed authored table calls against the native contract boundary."""
from pathlib import Path
import os,subprocess
def probe(abi,work):
    path=Path(__file__).with_name("contracts.inc")
    out=work/"contracts"
    subprocess.run(["rustc","--edition=2021",path,"--extern","style="+str(abi/"liblaser_style.rlib"),"-o",out],check=True)
    subprocess.run([out],check=True)
    print("Near-limit arithmetic passed and malformed table loans were rejected",flush=True)

if __name__=="__main__":
    work=Path(os.environ["CARGO_TARGET_DIR"])/"ks-build"
    probe(work/"abi",work)
