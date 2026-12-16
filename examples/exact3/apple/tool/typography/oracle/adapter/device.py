"""Run the non-simulator byte ratchet on the private linked workspace."""
import json, os, subprocess
from pathlib import Path
from linked import work, folder, overlay, group

os.environ["AT_WORK"]=str(folder)
assert (overlay.tool/"src/at_bridge.rs").exists()
installed=subprocess.check_output(["rustup","target","list","--installed"],text=True).splitlines()
case="typography::line_height_device_bytes"
args=["cargo","test","--offline","--locked","-p","exact-apple-tool","--test","text_styles",
      "--","--ignored","--exact",case,"--test-threads=1","--nocapture"]
env=overlay.isolated()
env["TMPDIR"]=os.environ["AT_TEST_TMPDIR"]
log=work/"device.log"
with log.open("w") as out:
    result=subprocess.run(args,cwd=overlay.tree,env=env,stdout=out,stderr=subprocess.STDOUT)
text=log.read_text()
assert "running 1 test" in text and case in text, text[-800:]
diagnostics=[line.replace(str(work),"$WORK").replace(str(Path.home()),"$HOME")[:1000]
             for line in text.splitlines() if "Error:" in line or "error[" in line
             or "test result:" in line or "line-height fixture:" in line]
data=dict(command=" ".join(args),installed=installed,exit=result.returncode,
          calls=text.count("K returned"),diagnostics=diagnostics)
(group/"oracle/device.json").write_text(json.dumps(data,indent=2)+"\n")
print(data)
raise SystemExit(result.returncode)
