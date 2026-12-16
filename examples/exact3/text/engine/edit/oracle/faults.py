"""Balance and revision traces through the public dependent API."""
from pathlib import Path
import hashlib
import os
import re
from run import scratch
from runtime_calls import verify

def check(run, commands, staged, flags):
    traces=[]
    for work in [scratch/"stock",staged]:
        example=work/"text/balance/tests/edit_transactions.rs"
        example.parent.mkdir(exist_ok=True)
        example.write_bytes(Path(__file__).with_name("transactions.rs").read_bytes())
        try:
            env=dict(os.environ, **(flags if work==staged else {}))
            log=run("cargo","test","--locked","--offline","-p","exact-text-balance",
                    "--test","edit_transactions","--","--nocapture",env=env,cwd=work)
            traces.append(re.findall(r"^EDIT .+$",log,re.M))
        finally:
            example.unlink()
    assert len(traces[0])==18 and traces[0]==traces[1]
    observed={p.name for p in (scratch/"called").iterdir()}
    verify({"te_edit_cache_balance","te_edit_cache_policy"},observed)
    return dict(transactions=len(traces[0]),sha256=hashlib.sha256("\n".join(traces[0]).encode()).hexdigest())
