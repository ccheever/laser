"""Invoke the runner and collect separately labelled fresh-process latency."""
import json
import os
from pathlib import Path
import random
import subprocess
import time

root = Path(__file__).resolve().parents[1]
os.chdir(root)
raw = root/'raw'
raw.mkdir(exist_ok=True)
runner = root/'target/release/fire-portable-experiment'
with (raw/'runner.jsonl').open('w') as output:
    process = subprocess.Popen([str(runner)], stdout=output)
    (raw/'runner.pid').write_text(str(process.pid)+'\n')
    if process.wait() != 0:
        raise RuntimeError('correctness or measurement runner failed')
rng = random.Random(1007)
with (raw/'startup.jsonl').open('w') as output:
    for sample in range(30):
        arms = ['native', 'wasmi', 'wasmi-clang', 'bytecode', 'quickjs']
        rng.shuffle(arms)
        for position, arm in enumerate(arms):
            start = time.perf_counter_ns()
            process = subprocess.Popen([str(runner), arm], stdout=subprocess.PIPE)
            with (raw/'startup-pids.txt').open('a') as pids:
                pids.write(f'{process.pid}\n')
            stdout, _ = process.communicate()
            duration = time.perf_counter_ns()-start
            if process.returncode != 0:
                raise RuntimeError(f'{arm} startup failed')
            record = json.loads(stdout)
            record.update(type='startup', sample=sample, position=position,
                          process_wall_ns=duration)
            output.write(json.dumps(record)+'\n')
print('wrote runner.jsonl and startup.jsonl')
