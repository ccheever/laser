"""Run just the original native replay for the staged provider and its callers."""
import os
from pathlib import Path
import native_report

folder=Path.cwd()
source=Path("providers").read_text()+"\n".join(Path(s).read_text() for s in Path("order").read_text().splitlines())
tests=Path("tests").read_text()
(folder/"suite.lsrk").write_text(source+"\n"+tests)
env=dict(os.environ)
if env.get("AT_SDKROOT"):
    env["SDKROOT"]=env["AT_SDKROOT"]
native_report.run(folder,env,"suite.lsrk",tests.count("pub fn test_at_"))
