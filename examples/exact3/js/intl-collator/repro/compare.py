from pathlib import Path
import os, shutil, subprocess
work = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "k-intl-collator"
src = work / "ref/js/intl-pack"
os.environ["CARGO_TARGET_DIR"] = str(work/"cargo")
os.environ["CARGO_PROFILE_RELEASE_LTO"] = "false"
os.environ["TMPDIR"] = str(work)
os.environ["K_LIB"] = str(work)
shutil.copyfile("repro/bad_index.rs",src/"examples/bad_index.rs")
subprocess.run(["cargo","run","--offline","--locked","--release","--example","bad_index"],cwd=src,check=True)
blob = bytearray((src/"all.blob").read_bytes())
assert blob[46911:46913]==bytes([244,59])
blob[46911] -= 1
code = (work/"jc.lsrk").read_text()+"\n"+Path("repro/typed_index.lsrk").read_text()
code += 'const BAD_BLOB: Slice[u8]=b"'+''.join(f'\\x{x:02x}' for x in blob)+'"\n'
code += Path("repro/diagnostic.lsrk").read_text()
path=work/"diagnostic.lsrk"
path.write_text(code)
for name in ["typed_index","malformed_catalogue","typed_diagnostic"]:
    print(name,flush=True)
    subprocess.run([os.environ["LASER"],"run",path,"--entry",name],check=True)
