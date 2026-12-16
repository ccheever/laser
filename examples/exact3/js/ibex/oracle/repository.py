"""Capture the repository gate. Only a deadline allows the documented retry."""
from pathlib import Path
import os
import shlex
import subprocess

PARTS = [
    ["node", "scripts/caps.mjs"],
    ["node", "scripts/caps.test.mjs"],
    ["node", "scripts/issue.mjs", "check"],
    ["python3", "ref-check"],
]


def check(work):
    root = Path(__file__).resolve().parents[5]
    env = dict(os.environ, npm_config_offline="true", npm_config_update_notifier="false",
               npm_config_cache=str(work / "npm"))
    commands = []

    def invoke(args):
        print("(repository)", shlex.join(args), flush=True)
        proc = subprocess.run(args, cwd=root, env=env, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, text=True)
        log = proc.stdout.replace(str(root), "$REPOSITORY").replace(str(work), "$WORK")
        (work / f"repository-{len(commands)}.log").write_text(log)
        commands.append(dict(command=shlex.join(args), exit=proc.returncode,
                             summary=[line for line in log.splitlines() if line][-4:]))
        print(log[-600:], flush=True)
        return proc.returncode, log

    code, output = invoke(["npm", "run", "check"])
    if code:
        timeout = "Gate exceeded its 60-second budget." in output or "ETIMEDOUT" in output
        if not timeout or code != 1:
            raise RuntimeError(output[-2000:])
        for part in PARTS:
            result, log = invoke(part)
            if result:
                raise RuntimeError(log[-2000:])
    return dict(passed=True, timeout_fallback=bool(code), runs=commands)
