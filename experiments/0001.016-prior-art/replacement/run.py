#!/usr/bin/env python3
"""Bounded interfaces/replacement host probe; no Fire compiler dependency."""
import argparse
from collections import Counter
import copy
from datetime import datetime, timezone
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import shutil
import statistics
import subprocess
import sys
import time

from cache import run as run_cache
from fixtures import corpus, encoded, identity
from termination import check as check_termination


def process(command, payload, timeout):
    child = None
    start = time.perf_counter_ns()
    stdout, stderr, failure, signals = b'', b'', None, []
    try:
        child = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        try:
            stdout, stderr = child.communicate(payload, timeout=timeout)
        except subprocess.TimeoutExpired:
            failure = 'deadline exceeded; not a control counterexample'
            signals.append({'pid': child.pid, 'signal': 'SIGTERM'})
            child.terminate()
            try:
                stdout, stderr = child.communicate(timeout=3)
            except subprocess.TimeoutExpired:
                signals.append({'pid': child.pid, 'signal': 'SIGKILL'})
                child.kill()
                stdout, stderr = child.communicate()
    except Exception as error:
        failure = '%s: %s' % (type(error).__name__, error)
    finally:
        if child is not None:
            if child.poll() is None:
                signals.append({'pid': child.pid, 'signal': 'SIGTERM'})
                child.terminate()
                try:
                    child.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    signals.append({'pid': child.pid, 'signal': 'SIGKILL'})
                    child.kill()
                    child.wait()
            child.wait()
            for stream in [child.stdin, child.stdout, child.stderr]:
                if stream is not None:
                    stream.close()
    try:
        observation = json.loads(stdout)
    except (ValueError, UnicodeDecodeError) as error:
        observation = None
        failure = failure or 'invalid JSON: %s' % error
    return {'command': command, 'pid': child.pid if child else None, 'exit_status': child.returncode if child else None,
            'wall_ns': time.perf_counter_ns() - start, 'signals': signals, 'process_failure': failure,
            'stderr': stderr.decode(errors='replace'), 'observation': observation}


def distribution(values):
    values = sorted(values)
    if not values:
        return None
    return {'samples': len(values), 'median': statistics.median(values), 'p95': values[math.ceil(.95 * len(values)) - 1]}


def runtime_oracle(report):
    # Independent specification: no runtime case objects or candidate transition functions imported.
    expected = {
        'live-callback': (1, 8, 13, 'unchanged'),
        'declared-state': (2, 8, 0, 'preserve'),
        'reset': (2, 2, 0, 'reset'),
        'migrate': (2, 8, 0, 'migrated'),
        'reject-import': (1, 8, 13, 'refused'),
        'reject-state': (1, 8, 13, 'refused'),
        'construction-isolated': (1, 8, 13, 'isolated-old-resumed'),
        'migration-isolated': (1, 8, 13, 'isolated-old-resumed'),
        'construction-shared-restart': (2, 2, 0, 'shared-restarted'),
        'migration-shared-restart': (2, 2, 0, 'shared-restarted'),
        'broken-shared-construction': (2, 2, 0, 'shared-restarted'),
        'broken-shared-migration': (2, 2, 0, 'shared-restarted'),
        'broken-stale-entry': (2, 8, 0, 'preserve'),
        'broken-early-retirement': (2, 8, 0, 'preserve'),
        'broken-duplicate-delivery': (1, 8, 13, 'unchanged'),
        'broken-incompatible-activation': (1, 8, 13, 'refused'),
    }
    checks = []
    for result in report['cases']:
        errors = []
        def require(condition, message):
            if not condition:
                errors.append(message)
        name = result['case']
        if name not in expected:
            checks.append({'case': name, 'failures': ['unexpected case']})
            continue
        generation, value, total, outcome = expected[name]
        final = result['final']
        state = final.get('result', {}).get('state', {})
        require(final.get('ok') is True, 'final domain must answer')
        require(final.get('result', {}).get('generation') == generation, 'wrong active generation')
        require(state.get('total' if name == 'migrate' else 'count') == value, 'wrong retained/reset/migrated value')
        require(state.get('sum') == total, 'payload missing or delivered more than once')
        require(state.get('salt') == 17, 'designated salt lost')
        expected_state = {'total' if name == 'migrate' else 'count': value, 'sum': total, 'salt': 17}
        require(state == expected_state, 'state fields differ from independent literal oracle')
        require(result['outcome'] == outcome, 'wrong activation/refusal/restart outcome')
        trace = result['trace']
        events = Counter(item['event'] for item in trace)
        require(events['host-callback'] == 2, 'real producer must emit both callback records')
        require(events['delivered'] == (1 if generation == 1 else 0), 'wrong admitted callback count')
        require(events['duplicate-rejected'] == 1, 'duplicate must be fenced')
        require(events['stale-rejected'] == (1 if generation == 2 else 0), 'old callback generation must be fenced')
        require(events['completion-metadata-disposed'] == 0, 'completion metadata retired before callback')
        require(events['producer-drained'] == 1, 'producer must make progress and drain')
        require(events['release'] == 1 and events['pending'] == 1, 'missing deterministic callback barrier')
        pending = next((t['index'] for t in trace if t['event'] == 'pending'), -1)
        release = next((t['index'] for t in trace if t['event'] == 'release'), -1)
        callback = next((t['index'] for t in trace if t['event'] == 'host-callback'), -1)
        require(0 <= pending < release < callback, 'callback did not remain pending across replacement')
        for item in trace:
            if item['event'] == 'entry':
                require(item['result'].get('ok') is True, 'entry failed')
                require(not item['damaged'] and not item['retired'], 'entry through damaged or retired domain')
                if item['source'] == 'callback':
                    require(item['generation'] == generation, 'stale code entered')
                    require(item['payload'] == 13, 'wrong payload at executable boundary')
            if item['event'] == 'retired':
                require(item['pending'] == 0, 'old code retired while OS callback pending')
            if item['event'] == 'published':
                require(item['import_identity'] == 'host-api-1', 'incompatible import activated')
            if item['event'] == 'host-callback':
                require(item['packet'] == {'operation': 'op-1', 'payload': 13}, 'host bytes changed')
        compatibility = [t for t in trace if t['event'] == 'compatibility']
        require(len(compatibility) == 1, 'missing compatibility observations')
        if name == 'reject-import':
            require(compatibility and compatibility[0]['errors'] == ['import-identity'], 'import mismatch not checked')
        if name == 'reject-state':
            require(compatibility and compatibility[0]['errors'] == ['state-schema'], 'state mismatch not checked')
        if name.endswith('isolated'):
            traps = [t for t in trace if t['event'] == 'candidate-trap']
            require(len(traps) == 1 and traps[0]['isolation'] == 'process', 'trap not isolated')
            require(traps and traps[0]['observation'].get('ok') is False, 'missing actual construction/migration exception')
            mutated = traps[0]['observation'].get('mutated_state') if traps else None
            require(isinstance(mutated, dict) and mutated.get('count') == 999,
                    'isolated trap lacks exact count mutation evidence')
            if name == 'migration-isolated':
                require(isinstance(mutated, dict) and mutated.get('total') == 6,
                        'migration trap lacks copied total initialization evidence')
            require(result['copied_state_bytes'] > 0, 'no designated state copy counted')
            active_pids = [t['pid'] for t in trace if t['event'] == 'domain']
            require(len(active_pids) == len(set(active_pids)) == 2, 'candidate must have separate OS process')
        require(result['before_release']['pending_callbacks'] == 1, 'callback retired before release')
        require(result['before_release']['retained_generations'] == ([1] if generation == 1 else [1, 2]),
                'wrong generations pinned while callback pending')
        require(result['after_callbacks']['pending_callbacks'] == 0, 'callback ownership did not drain')
        require(result['after_callbacks']['completion_metadata'] is False, 'completion closure retained after drain')
        require(len(result['after_callbacks']['live_domain_pids']) == 1, 'old generation not retired after drain')
        require(result['after_callbacks']['retained_generations'] == [generation], 'wrong post-callback generation retained')
        require(result['post_drain']['live_domain_pids'] == [], 'domain process leaked')
        require(result['post_drain']['producer_exited'] is True, 'producer not reaped')
        checks.append({'case': name, 'repetition': result['repetition'], 'failures': sorted(set(errors))})
    actual = Counter((item['case'], item['repetition']) for item in checks)
    missing = [(name, repetition) for name in expected for repetition in range(3) if actual[name, repetition] != 1]
    processes_ok = (report.get('post_drain_owned_children') == 0 and
                    all(p.get('exit_status') == 0 and p.get('signal') is None for p in report['processes']))
    candidates = [check for check in checks if not check['case'].startswith('broken-')]
    controls = [check for check in checks if check['case'].startswith('broken-')]
    return {'candidate_pass': bool(candidates) and all(not c['failures'] for c in candidates) and not missing and processes_ok,
            'all_controls_detected': bool(controls) and all(c['failures'] for c in controls) and not missing and processes_ok,
            'missing_or_duplicate_cases': missing, 'owned_processes_reaped': processes_ok, 'checks': checks,
            'pause_ns': {name: distribution([r['pause_ns'] for r in report['cases'] if r['case'] == name])
                         for name in expected if not name.startswith('broken-')}}


def mutation_evidence_checks(report):
    actual = runtime_oracle(report)
    checks = []
    for name, field, message in [
            ('construction-isolated', 'count', 'isolated trap lacks exact count mutation evidence'),
            ('migration-isolated', 'count', 'isolated trap lacks exact count mutation evidence'),
            ('migration-isolated', 'total', 'migration trap lacks copied total initialization evidence')]:
        for repetition in range(3):
            altered = copy.deepcopy(report)
            target = next(case for case in altered['cases']
                          if case['case'] == name and case['repetition'] == repetition)
            trap = next(item for item in target['trace'] if item['event'] == 'candidate-trap')
            trap['observation']['mutated_state'].pop(field, None)
            verdict = runtime_oracle(altered)
            failed_candidates = [check for check in verdict['checks']
                                 if not check['case'].startswith('broken-') and check['failures']]
            expected = [{'case': name, 'repetition': repetition, 'failures': [message]}]
            detected = (not verdict['candidate_pass'] and verdict['all_controls_detected']
                        and failed_candidates == expected)
            checks.append({'case': name, 'repetition': repetition, 'removed_field': field,
                           'detected': detected, 'candidate_failures': failed_candidates})
    return {'actual_candidate_pass': actual['candidate_pass'], 'negative_check_count': len(checks),
            'checks': checks, 'contract_pass': actual['candidate_pass'] and len(checks) == 9
            and all(check['detected'] for check in checks)}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--child-timeout-seconds', type=float, default=30)
    args = parser.parse_args()
    if not args.output.is_absolute():
        parser.error('--output must be absolute')
    if not 0 < args.child_timeout_seconds <= 60:
        parser.error('child timeout must be greater than zero and at most 60')
    root = Path(__file__).resolve().parent
    node = shutil.which('node')
    if node is None:
        parser.error('system Node.js is required; no packages are installed')
    args.output.parent.mkdir(parents=True, exist_ok=True)
    fixture_path = args.output.with_name(args.output.stem + '.fixtures.json')
    # Exclusive output reservation occurs before fixture creation or any measured work.
    try:
        output = args.output.open('x')
    except FileExistsError:
        parser.error('refusing to overwrite existing output: %s' % args.output)
    result = {'schema': 'fire-interfaces-replacement-v1', 'runner_pid': os.getpid(), 'failures': []}
    try:
        sequences = corpus()
        with fixture_path.open('xb') as fixture:
            fixture.write(encoded(sequences))
        result.update({'started_utc': datetime.now(timezone.utc).isoformat(), 'fixture_path': str(fixture_path),
            'fixture_sha256': identity(sequences), 'sequence_count': len(sequences),
            'revisions_per_sequence': 7, 'revision_count': sum(len(s['revisions']) for s in sequences),
            'modules_per_revision': 8, 'fixture_frozen_before_measurement': True,
            'host': {'hostname': platform.node(), 'platform': platform.platform(), 'python': sys.version,
                     'cpus': os.cpu_count(), 'load': os.getloadavg()},
            'source_sha256': {path.name: hashlib.sha256(path.read_bytes()).hexdigest()
                              for path in sorted(root.iterdir()) if path.suffix in {'.py', '.mjs', '.md'}}})
        fresh = process([node, str(root / 'fresh.mjs')], encoded(sequences), args.child_timeout_seconds)
        result['fresh_oracle'] = fresh
        if fresh['process_failure'] or fresh['exit_status'] != 0 or fresh['observation'] is None:
            result['failures'].append('independent fresh oracle failed; cache comparison unavailable')
        else:
            expected = {(r['sequence'], r['revision']): r['answers'] for r in fresh['observation']['records']}
            variants = ['candidate', 'omit-interface', 'omit-body', 'omit-layout', 'omit-dispatch', 'omit-test', 'omit-state']
            caches = [run_cache(sequences, variant, expected) for variant in variants]
            result['cache'] = caches
            for report in caches:
                if (report['variant'] == 'candidate') != report['contract_pass']:
                    result['failures'].append('unexpected cache oracle verdict: ' + report['variant'])
                if report['post_drain']['live_entry_objects'] or report['post_drain']['entries']:
                    result['failures'].append('cache post-drain retention: ' + report['variant'])
            candidate = caches[0]
            result['cache_summary'] = {'warm_wall_ns': distribution([r['wall_ns'] for r in candidate['observations']]),
                'warm_cpu_ns': distribution([r['cpu_ns'] for r in candidate['observations']]),
                'cold_wall_ns': distribution([r['wall_ns'] for r in candidate['cold']]),
                'cold_cpu_ns': distribution([r['cpu_ns'] for r in candidate['cold']]),
                'fresh_node_wall_ns': distribution([r['wall_ns'] for r in fresh['observation']['records']]),
                'fresh_node_cpu_ns': distribution([r['cpu_ns'] for r in fresh['observation']['records']]),
                'cold_recomputed': {kind: sum(r['recomputed'][kind] for r in candidate['cold'])
                                    for kind in candidate['recomputed']},
                'warm_recomputed': candidate['recomputed'], 'warm_reused': candidate['reused'],
                'maximum_entries': max(r['entries'] for r in candidate['observations']),
                'maximum_serialized_artifact_bytes': max(r['serialized_artifact_bytes'] for r in candidate['observations'])}
        runtime = process([node, str(root / 'runtime.mjs')], b'', args.child_timeout_seconds)
        result['runtime'] = runtime
        if runtime['process_failure'] or runtime['exit_status'] != 0 or runtime['observation'] is None:
            result['failures'].append('runtime process failed; crash/timeout is not an oracle counterexample')
        else:
            verdict = runtime_oracle(runtime['observation'])
            result['runtime_oracle'] = verdict
            if not verdict['candidate_pass']:
                result['failures'].append('runtime candidate oracle failed')
            if not verdict['all_controls_detected']:
                result['failures'].append('runtime broken control not detected')
            result['mutation_evidence_checks'] = mutation_evidence_checks(runtime['observation'])
            if not result['mutation_evidence_checks']['contract_pass']:
                result['failures'].append('runtime mutation evidence oracle checks failed')
        executable = (runtime['observation'] or {}).get('exec_path')
        # Signal the Node process itself, not a version-manager launcher that may fork it.
        result['termination_check'] = (check_termination(executable, root, args.child_timeout_seconds)
            if executable else {'contract_pass': False, 'failures': ['runtime executable identity unavailable']})
        if not result['termination_check']['contract_pass']:
            result['failures'].append('runtime termination ownership check failed')
        result['contract_pass'] = not result['failures']
    except Exception as error:
        result['failures'].append('%s: %s' % (type(error).__name__, error))
        result['contract_pass'] = False
    finally:
        result['finished_utc'] = datetime.now(timezone.utc).isoformat()
        json.dump(result, output, indent=2, sort_keys=True)
        output.write('\n')
        output.close()
    print(json.dumps({'output': str(args.output), 'contract_pass': result['contract_pass'], 'failures': result['failures'],
                      'runner_pid': os.getpid()}))
    return 0 if result['contract_pass'] else 1


if __name__ == '__main__':
    raise SystemExit(main())
