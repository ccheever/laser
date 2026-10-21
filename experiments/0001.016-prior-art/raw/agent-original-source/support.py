"""Trial preparation, isolated private grading, and source fingerprints."""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import time

from semantic import render
from tools import context


ROOT = Path(__file__).resolve().parent
MODEL = 'gpt-6-astra'
EFFORT = 'high'
LIMIT_SECONDS = 180
PROMPT = '''Repair target.py to satisfy the requirements below. All edits and reads for this task must stay in the current trial workspace. Do not access parent/sibling directories, hidden grading or reference files, secrets, user configuration, the network, remote machines, other models, or subagents. Do not invoke codex or any model/API client. Standard-library Python and ordinary local shell tools are sufficient. Only target.py is submitted for grading; edits to public tests/helpers do not affect private grading.

The submitted target may import only collections, struct, math, typing, dataclasses, and __future__ (including their submodules). Other imports are outside this task's grading contract. Helpers and ordinary local shell tools remain available as provided.

Requirements:
{requirement}

You have source access and test_public.py, plus the same source-derived query and public runtime-observation handlers in both comparison arms. This arm presents them as {view}. Read prepared.txt for the initial prepared context. It contains no hidden tests or reference repair. You may inspect any provided workspace source and use:
  python3 tools.py context
  python3 tools.py query
  python3 tools.py inspect
  python3 tools.py test
The query exposes Python AST declarations/signatures and syntax diagnostics, not type or effect checking. Inspection is a bounded copy of the public observation. Query fields may be requested with --fields identities,signatures,diagnostics. Unknown requested facts are explicit; unrequested fields are omitted. The optional reset/reload/apply commands expose revision/execution fencing (see tools.py), and ordinary direct editing is also allowed.

Work independently. Do not read other trials or infer their results. Run public tests as useful. Finish with a concise final summary whose first line is exactly REPAIR_COMPLETE if you believe the repair satisfies all requirements, or UNRESOLVED otherwise. Explain what changed and what you checked. Do not claim access to hidden grading.
'''


def digest(data):
    return hashlib.sha256(data).hexdigest()


def hashes():
    return {path.name: digest(path.read_bytes()) for path in sorted(ROOT.glob('*.py'))}


def prepare(task, arm, workspace):
    started = time.perf_counter_ns()
    workspace.mkdir(parents=True, exist_ok=True)
    (workspace / 'target.py').write_text(task.source)
    (workspace / 'test_public.py').write_text(task.public)
    (workspace / 'arm.json').write_text(json.dumps({'arm': arm}))
    for name in ('semantic.py', 'tools.py'):
        shutil.copyfile(ROOT / name, workspace / name)
    value = context(workspace)
    prepared = render(value, arm)
    (workspace / 'prepared.txt').write_text(prepared + '\n')
    prompt = PROMPT.format(requirement=task.requirement,
                           view='structured JSON' if arm == 'candidate' else 'ordinary prepared/debugger text')
    return {'prompt': prompt, 'prepared_context_bytes': len(prepared.encode()),
            'prompt_bytes': len(prompt.encode()),
            'initial_files': {path.name: {'bytes': path.stat().st_size, 'sha256': digest(path.read_bytes())}
                              for path in workspace.iterdir() if path.is_file()},
            'setup_ms': (time.perf_counter_ns() - started) / 1e6,
            'preparation_child': {key: value['inspection'][key] for key in ('pid', 'returncode', 'timed_out')},
            'facts': value}


def private_grade(task, source_path, artifact_dir):
    argv = [sys.executable, '-B', str(ROOT / 'grader.py'), '--task', task.name, '--source', str(source_path)]
    process = subprocess.Popen(argv, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                               start_new_session=True)
    timed_out = False
    try:
        stdout, stderr = process.communicate(timeout=10)
    except subprocess.TimeoutExpired:
        import os
        import signal
        try:
            os.killpg(process.pid, signal.SIGKILL)
        except PermissionError:
            # The grader is a recorded direct child. This fallback accounts for
            # that PID; it is not containment of hostile submitted Python.
            process.kill()
        stdout, stderr = process.communicate()
        timed_out = True
    record = {'pid': process.pid, 'argv': argv, 'returncode': process.returncode, 'timed_out': timed_out,
              'stderr': stderr.decode(errors='replace')[:16000]}
    try:
        record['grading'] = json.loads(stdout)
    except ValueError:
        record['grading'] = {'passed': False, 'checks': [], 'error': 'grader did not return JSON'}
    record['passed'] = process.returncode == 0 and not timed_out and record['grading']['passed']
    if artifact_dir is not None:
        (artifact_dir / 'grade.json').write_text(json.dumps(record, indent=2, sort_keys=True) + '\n')
    return record
