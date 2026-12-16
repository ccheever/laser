#!/usr/bin/env python3
"""Forward the original CLI invocation, then sample its read-only journal."""
import json, os, subprocess, sys

exe = os.environ["HISTORY_CLI"]
args = sys.argv[1:]
status = subprocess.call([exe,*args])
if status==0 and args[0] in ("scroll","press","clock","answer","type","reopen"):
    packet = subprocess.check_output([exe,"record","--since","--json"])
    data = json.loads(packet)
    assert data["verdict"]=="pass",data
    with open(os.environ["HISTORY_TRACE"],"a") as out:
        print(json.dumps([args,data["result"]],sort_keys=True,ensure_ascii=False),file=out)
sys.exit(status)
