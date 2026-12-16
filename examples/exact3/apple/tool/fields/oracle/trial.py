from pathlib import Path
import subprocess,os
part=Path("part.lsrk").read_text()
program=Path("before").read_text()+"\n"+"\n".join(line for line in part.splitlines() if not line.startswith('from "'))+"\n"+Path("after").read_text()
Path("trial.lsrk").write_text(program)
subprocess.run([os.environ["LASER"],"build","trial.lsrk","--lean","--dev","--target=wasm32","-o","fields.wasm"],check=True)
subprocess.run(["node","wasm.js",str(program.count("pub fn test_at_fields_"))],check=True)
