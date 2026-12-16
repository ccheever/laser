"""Fingerprint a frozen kmutate worktree, including all replay inputs."""
from pathlib import Path
import hashlib,json,os,sys
def sha(data): return hashlib.sha256(data).hexdigest()
def encode(value): return json.dumps(value,sort_keys=True,separators=(",",":")).encode()
def key(root,files,mode,pin):
    def digest(paths):
        return sha(encode({str(p.relative_to(root)):sha(p.read_bytes()) for p in paths if p.is_file()}))
    oracle=root/"oracle"
    # The replay uses the committed observations. The native stress
    # generators and Cargo harness do not take part in these Wasm runs.
    inputs=dict(compiler=pin,command="./check.sh "+mode,
        source={name:sha((root/name).read_bytes()) for name in files},
        modules=digest(root.glob("*.lsrk")),
        vendor=digest((root/"vendor").rglob("*")),
        vectors=digest(oracle.glob("*.txt")),
        tests=digest(list(oracle.glob("*.lsrk"))+list(oracle.glob("*.mjs"))+
            [root/"check.sh",root/"assemble.py"]+
            [oracle/(name+".py") for name in ("native","sweep","meta","builds","replay","ownership","harvest","check","generated")]))
    if mode.startswith("shared-sweep"):
        inputs["shared"]=digest(list((root/"shared").glob("*.lsrk"))+
            [oracle/"core_shapes.py",oracle/"published.py"])
    return dict(inputs,sha256=sha(encode(inputs)))
if __name__=="__main__":
    print(json.dumps(key(Path.cwd(),sys.argv[2:],sys.argv[1],os.environ["K_PIN"]),indent=2))
