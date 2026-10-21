#!/usr/bin/env python3
"""Deterministic fixtures/query oracle validation only. Never starts model trials."""
# @ref LLP 0001.016#7-consolidated-experiments-and-acceptance — deterministic checks do not replace real repair trials.
import argparse
import json
import os
from pathlib import Path
import platform
import tempfile
import time

from fixtures import TASKS
from grader import grade
from grading_controls import run_contract_controls, run_token_controls
from queries import run_queries
from references import REPAIRS
from support import hashes, prepare, private_grade


def validate_fixtures():
    results = []
    for task in TASKS:
        with tempfile.TemporaryDirectory(prefix='fire-agent-fixture-') as temporary:
            root = Path(temporary)
            buggy = root / 'buggy.py'; buggy.write_text(task.source)
            correct = root / 'reference.py'; correct.write_text(REPAIRS[task.name])
            vacuous = root / 'vacuous.py'; vacuous.write_text('def __getattr__(name):\n    raise ValueError("always reject")\n')
            grades = {name: private_grade(task, path, None) for name, path in
                      (('original', buggy), ('reference', correct), ('vacuous', vacuous))}
            arms = {}
            for arm in ('baseline', 'candidate'):
                arms[arm] = prepare(task, arm, root / arm)
            public = arms['baseline']['facts']['inspection']
            import subprocess
            import sys
            child = subprocess.Popen([sys.executable, '-B', 'test_public.py'], cwd=root / 'baseline',
                                     stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            try:
                stdout, stderr = child.communicate(timeout=8)
                timeout = False
            except subprocess.TimeoutExpired:
                child.kill(); stdout, stderr = child.communicate(); timeout = True
            public_failure = {'pid': child.pid, 'returncode': child.returncode, 'timed_out': timeout,
                              'stdout': stdout.decode(errors='replace'), 'stderr': stderr.decode(errors='replace')}
            # PIDs differ; all factual query and runtime result content is equal.
            matched = {key: value for key, value in arms['baseline']['facts']['inspection'].items() if key != 'pid'} == {
                key: value for key, value in arms['candidate']['facts']['inspection'].items() if key != 'pid'}
            passed = (not grades['original']['passed'] and grades['reference']['passed'] and
                      not grades['vacuous']['passed'] and public_failure['returncode'] != 0 and not timeout and
                      matched and arms['baseline']['facts']['query'] == arms['candidate']['facts']['query'])
            results.append({'task': task.name, 'category': task.category, 'passed': passed, 'grades': grades,
                            'public_bug_demonstrated': public_failure, 'matched_arm_facts': matched,
                            'public_observation': public,
                            'arm_observations': {arm: value['facts']['inspection'] for arm, value in arms.items()},
                            'initial_context_bytes': {arm: value['prepared_context_bytes'] for arm, value in arms.items()}})
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    if not args.output.is_absolute(): parser.error('output must be an absolute new file')
    args.output.parent.mkdir(parents=True, exist_ok=True)
    try: stream = args.output.open('x')
    except FileExistsError: parser.error('output exists; preserve earlier evidence')
    started = time.perf_counter_ns()
    with stream:
        fixtures = validate_fixtures()
        queries = run_queries()
        aliases = grade(TASKS[0].name, 'import math, os\n' + REPAIRS[TASKS[0].name])
        dataclass = grade(TASKS[0].name, 'from __future__ import annotations\nfrom dataclasses import dataclass\n@dataclass\nclass Probe:\n    value: int = 0\n' + REPAIRS[TASKS[0].name])
        grader_controls = {'all_import_aliases_checked': not aliases['passed'] and
                           any('out-of-scope import' in check.get('error', '') for check in aliases['checks']),
                           'dataclass_module_registration': dataclass['passed']}
        token_controls = run_token_controls()
        contract_controls = run_contract_controls()
        result = {'experiment': 'LLP 0001.016 A deterministic portion', 'schema': 1, 'runner_pid': os.getpid(),
                  'platform': platform.platform(), 'source_sha256': hashes(), 'fixture_cases': fixtures,
                  'query_cases': queries, 'grader_controls': grader_controls, 'token_controls': token_controls,
                  'contract_controls': contract_controls,
                  'model_trials_run': 0,
                  'passed': all(row['passed'] for row in fixtures) and queries['passed'] and all(grader_controls.values()) and token_controls['passed'] and contract_controls['passed'],
                  'wall_ms': (time.perf_counter_ns() - started) / 1e6}
        json.dump(result, stream, indent=2, sort_keys=True); stream.write('\n')
    print(json.dumps({'passed': result['passed'], 'fixtures': len(fixtures),
                      'query_sequences': len(queries['sequences']), 'query_controls': len(queries['controls']),
                      'failed_fixtures': [row['task'] for row in fixtures if not row['passed']],
                      'wall_ms': result['wall_ms']}, sort_keys=True))
    return 0 if result['passed'] else 1


if __name__ == '__main__':
    raise SystemExit(main())
