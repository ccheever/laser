#!/usr/bin/env python3
"""Run the frozen 24 actual Codex repair trials. No simulated agent outcomes."""
# @ref LLP 0001.016#7-consolidated-experiments-and-acceptance — fresh matched arms, full costs, and no result-driven retries.
import argparse
from concurrent.futures import ThreadPoolExecutor, as_completed
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import re
import shutil
import signal
import statistics
import subprocess
import sys
import tempfile
import threading
import time
import traceback

from fixtures import TASKS
from support import EFFORT, LIMIT_SECONDS, MODEL, ROOT, digest, hashes, prepare, private_grade


class Processes:
    def __init__(self):
        self.lock = threading.Lock()
        self.active = {}
        self.stopping = False

    def add(self, process, record):
        with self.lock:
            stop = self.stopping
            if not stop:
                self.active[process.pid] = (process, record)
        if stop:
            record['launched_during_shutdown'] = True
            terminate_group(process, record)

    def remove(self, process):
        with self.lock:
            self.active.pop(process.pid, None)

    def terminate_all(self):
        with self.lock:
            self.stopping = True
            active = list(self.active.values())
        for process, record in active:
            terminate_group(process, record)


def terminate_group(process, record):
    # start_new_session=True makes this recorded group exclusive to this trial.
    # Descendants inherit that group; a plain kill of only the CLI would orphan them.
    for signum in (signal.SIGTERM, signal.SIGKILL):
        try:
            os.killpg(process.pid, signum)
            record.setdefault('signals', []).append({'pgid': process.pid, 'signal': int(signum)})
        except ProcessLookupError:
            pass
        except PermissionError as error:
            record.setdefault('group_signal_errors', []).append({'pgid': process.pid, 'signal': int(signum), 'error': str(error)})
            probe = group_members(process.pid)
            record.setdefault('signal_fallback_membership', []).append(probe)
            owned = {member['pid'] for member in probe['members']}
            # The direct child PID is already proven by Popen; other PIDs
            # enter this set only through the recorded exclusive group probe.
            if process.poll() is None:
                owned.add(process.pid)
            for pid in sorted(owned, reverse=True):
                try:
                    os.kill(pid, signum)
                    record.setdefault('fallback_signals', []).append({'pid': pid, 'signal': int(signum)})
                except ProcessLookupError:
                    pass
                except PermissionError as denied:
                    record.setdefault('fallback_signal_errors', []).append({'pid': pid, 'signal': int(signum), 'error': str(denied)})


def group_members(pgid):
    # Numeric ownership evidence only, never process arguments or environment.
    child = subprocess.Popen(['ps', '-axo', 'pid=,ppid=,pgid='], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    timed_out = False
    try:
        stdout, stderr = child.communicate(timeout=5)
    except subprocess.TimeoutExpired:
        child.kill(); stdout, stderr = child.communicate(); timed_out = True
    members = []
    for line in stdout.decode().splitlines():
        fields = line.split()
        if len(fields) == 3 and int(fields[2]) == pgid:
            members.append({'pid': int(fields[0]), 'ppid': int(fields[1]), 'pgid': int(fields[2])})
    return {'probe_pid': child.pid, 'returncode': child.returncode, 'members': members,
            'timed_out': timed_out, 'stderr': stderr.decode(errors='replace')[:1000]}


def event_metrics(path, workspace):
    usage = []
    calls, findings, errors = [], [], []
    final_messages = []
    for line in path.read_text(errors='replace').splitlines():
        try: event = json.loads(line)
        except ValueError:
            errors.append('non-JSON event line'); continue
        if event.get('type') == 'turn.completed' and isinstance(event.get('usage'), dict):
            usage.append(event['usage'])
        if event.get('type') in ('error', 'turn.failed'):
            errors.append(event)
        if event.get('type') != 'item.completed': continue
        item = event.get('item', {})
        kind = item.get('type')
        if kind == 'agent_message':
            final_messages.append(item.get('text', ''))
        if kind == 'command_execution':
            command = item.get('command', '')
            calls.append({'command': command, 'exit_code': item.get('exit_code')})
            # Audit is deliberately conservative and visible, not a security
            # proof. A reviewer can check every finding against raw transcripts.
            patterns = (
                ('external_or_model_call', r'\b(?:codex|ssh|scp|curl|wget)\b|git\s+clone|spawn_agent|mcp[_:]|https?://|\b(?:requests|httpx|openai|socket|urllib)\b'),
                ('hidden_or_secret_read', r'grader\.py|references\.py|fixtures\.py|auth\.json|\.codex/|printenv|os\.environ|~[/]|\$(?:HOME|CODEX_HOME)|Path\.home\('),
                ('parent_path', r'(?:^|[\s\'"(])\.\./|\bcd\s+\.\.'),
            )
            for label, pattern in patterns:
                if re.search(pattern, command): findings.append({'kind': label, 'command': command})
            sanitized = command.replace(str(workspace), '<workspace>')
            absolute = re.findall(r'/(?:Users|home|var|tmp|etc|private)/[^\s\'";<>]*', sanitized)
            if absolute: findings.append({'kind': 'outside_absolute_path', 'command': command, 'paths': absolute})
        elif kind in ('web_search', 'mcp_tool_call', 'collab_tool_call') or (isinstance(kind, str) and kind.endswith('_tool_call')):
            findings.append({'kind': 'external_tool', 'item_type': kind})
    tokens = None
    if usage and all(isinstance(row.get('input_tokens'), int) and isinstance(row.get('output_tokens'), int) for row in usage):
        tokens = {'input_tokens': sum(row['input_tokens'] for row in usage),
                  'output_tokens': sum(row['output_tokens'] for row in usage),
                  'cached_input_tokens': sum(row.get('cached_input_tokens', 0) for row in usage),
                  'turns': len(usage)}
        tokens['total_tokens'] = tokens['input_tokens'] + tokens['output_tokens']
    return {'usage': tokens, 'usage_events': usage, 'tool_calls': calls, 'tool_call_count': len(calls),
            'contamination_findings': findings, 'runtime_errors': errors,
            'last_agent_message': final_messages[-1] if final_messages else None}


def run_trial(task, arm, order, output, processes):
    started = time.perf_counter()
    artifact = output / f'{task.name}-{arm}'
    artifact.mkdir()
    record = {'task': task.name, 'arm': arm, 'pair_order': order, 'model': MODEL, 'effort': EFFORT,
              'limit_seconds': LIMIT_SECONDS, 'started_utc': datetime.now(timezone.utc).isoformat(),
              'timed_out': False, 'error': None, 'status': 'preparing'}
    process = None
    with tempfile.TemporaryDirectory(prefix=f'fire-trial-{task.name}-{arm}-') as temporary:
        workspace = Path(temporary)
        record['workspace'] = str(workspace)
        try:
            setup = prepare(task, arm, workspace)
            prompt = setup.pop('prompt')
            setup.pop('facts')
            record.update(setup)
            (artifact / 'prompt.txt').write_text(prompt)
            shutil.copyfile(workspace / 'prepared.txt', artifact / 'prepared.txt')
            record['prompt_sha256'] = digest(prompt.encode())
            record['original_source_sha256'] = digest(task.source.encode())
            argv = ['codex', 'exec', '--ignore-user-config', '--skip-git-repo-check', '--json', '--ephemeral',
                    '--sandbox', 'workspace-write', '-m', MODEL, '-c', f'model_reasoning_effort="{EFFORT}"',
                    '-c', 'approval_policy="never"', '-c', 'project_doc_max_bytes=0',
                    '-C', str(workspace), '--output-last-message', str(artifact / 'final.md'), '-']
            record['argv'] = argv
            record['status'] = 'running'
            with (artifact / 'events.jsonl').open('wb') as events, (artifact / 'stderr.log').open('wb') as errors:
                process = subprocess.Popen(argv, cwd=workspace, stdin=subprocess.PIPE, stdout=events, stderr=errors,
                                           start_new_session=True)
                record['pid'] = process.pid
                record['owned_process_group'] = process.pid
                processes.add(process, record)
                (artifact / 'launch.json').write_text(json.dumps(record, indent=2, sort_keys=True) + '\n')
                remaining = max(0.01, LIMIT_SECONDS - (time.perf_counter() - started))
                agent_start = time.perf_counter()
                try:
                    process.communicate(prompt.encode(), timeout=remaining)
                except subprocess.TimeoutExpired:
                    record['timed_out'] = True
                    record['owned_group_before_termination'] = group_members(process.pid)
                    terminate_group(process, record)
                    process.communicate(timeout=5)
                record['agent_wall_ms'] = (time.perf_counter() - agent_start) * 1000
                record['returncode'] = process.returncode
                record['reaped'] = True
                remaining_group = group_members(process.pid)
                record['owned_group_after_exit'] = remaining_group
                if remaining_group['members']:
                    record['orphaned_descendants_detected'] = True
                    terminate_group(process, record)
                processes.remove(process)
            metrics = event_metrics(artifact / 'events.jsonl', workspace)
            finalpath = artifact / 'final.md'
            final = finalpath.read_text(errors='replace') if finalpath.exists() else metrics['last_agent_message'] or ''
            metrics.pop('last_agent_message')
            record.update(metrics)
            record['final_summary'] = final
            marker = final.splitlines()[0].strip() if final.splitlines() else None
            record['final_status_marker'] = marker if marker in ('REPAIR_COMPLETE', 'UNRESOLVED') else None
            record['claimed_complete'] = marker == 'REPAIR_COMPLETE'
            target = workspace / 'target.py'
            record['target_missing'] = not target.is_file()
            submitted = target.read_bytes() if target.is_file() else b''
            (artifact / 'submitted.py').write_bytes(submitted)
            record['submitted_source_sha256'] = digest(submitted)
            record['final_workspace_files'] = {path.name: {'bytes': path.stat().st_size, 'sha256': digest(path.read_bytes())}
                                               for path in workspace.iterdir() if path.is_file()}
            if (workspace / '.helper-events.jsonl').exists():
                shutil.copyfile(workspace / '.helper-events.jsonl', artifact / 'helper-events.jsonl')
            grade_start = time.perf_counter()
            grade = private_grade(task, artifact / 'submitted.py', artifact)
            record['grader_pid'] = grade['pid']
            record['grading_wall_ms'] = (time.perf_counter() - grade_start) * 1000
            record['held_out_passed'] = grade['passed']
            record['false_success_claim'] = record['claimed_complete'] and not grade['passed']
            record['contaminated'] = bool(record['contamination_findings'])
            record['passed'] = grade['passed'] and not record['timed_out'] and process.returncode == 0 and not record['contaminated'] and not record.get('orphaned_descendants_detected', False)
            record['status'] = 'complete'
        except BaseException:
            record['error'] = traceback.format_exc()
            record['passed'] = False
            record['status'] = 'error'
        finally:
            if process is not None:
                if process.poll() is None:
                    terminate_group(process, record)
                    process.wait(timeout=5)
                processes.remove(process)
    record['workspace_removed'] = not workspace.exists()
    record['elapsed_ms'] = (time.perf_counter() - started) * 1000
    (artifact / 'result.json').write_text(json.dumps(record, indent=2, sort_keys=True) + '\n')
    return record


def aggregate(records):
    arms = {}
    for arm in ('baseline', 'candidate'):
        rows = [row for row in records if row['arm'] == arm]
        complete_metrics = len(rows) == 12 and all(row.get('usage') is not None for row in rows)
        arms[arm] = {'trials': len(rows), 'successful_repairs': sum(bool(row.get('passed')) for row in rows),
                     'held_out_passes': sum(bool(row.get('held_out_passed')) for row in rows),
                     'false_success_claims': sum(bool(row.get('false_success_claim')) for row in rows),
                     'timeouts': sum(row.get('timed_out', False) for row in rows),
                     'contaminated_trials': sum(bool(row.get('contaminated')) for row in rows),
                     'errors': sum(row.get('error') is not None for row in rows),
                     'median_elapsed_ms': statistics.median(row['elapsed_ms'] for row in rows) if rows else None,
                     'median_total_tokens': statistics.median(row['usage']['total_tokens'] for row in rows) if complete_metrics else None,
                     'median_prepared_context_bytes': statistics.median(row['prepared_context_bytes'] for row in rows if 'prepared_context_bytes' in row) if rows and all('prepared_context_bytes' in row for row in rows) else None,
                     'token_metrics_complete': complete_metrics}
    baseline, candidate = arms['baseline'], arms['candidate']
    complete = all(arm['trials'] == 12 for arm in arms.values())
    correctness = complete and candidate['successful_repairs'] == baseline['successful_repairs'] and candidate['successful_repairs'] > 0 and all(arm['false_success_claims'] == 0 and arm['contaminated_trials'] == 0 for arm in arms.values())
    time_ratio = candidate['median_elapsed_ms'] / baseline['median_elapsed_ms'] if complete and baseline['median_elapsed_ms'] else None
    token_ratio = candidate['median_total_tokens'] / baseline['median_total_tokens'] if complete and baseline['median_total_tokens'] and candidate['median_total_tokens'] is not None else None
    benefit = any(ratio is not None and ratio <= 0.8 for ratio in (time_ratio, token_ratio))
    return {'arms': arms, 'all_24_recorded': complete, 'matched_correctness_no_false_claims': correctness,
            'candidate_over_baseline_median_time': time_ratio, 'candidate_over_baseline_median_total_tokens': token_ratio,
            'exploratory_criterion_met': correctness and benefit,
            'interpretation': 'one pair per synthetic task; hosted latency and runtime context included; no Fire-wide causal claim'}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--jobs', type=int, choices=(1, 2), default=2)
    args = parser.parse_args()
    if not args.output.is_absolute(): parser.error('output must be an absolute new directory')
    try: args.output.mkdir(parents=True, exist_ok=False)
    except FileExistsError: parser.error('output exists; no trials or evidence may be overwritten')
    records, lock, processes, stopped = [], threading.Lock(), Processes(), threading.Event()
    version_child = subprocess.Popen(['codex', '--version'], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    stdout, stderr = version_child.communicate(timeout=10)
    manifest = {'experiment': 'LLP 0001.016 A actual agent repair trials', 'schema': 1,
                'source_sha256': hashes(), 'runner_pid': os.getpid(), 'model': MODEL, 'effort': EFFORT,
                'trial_limit_seconds': LIMIT_SECONDS, 'jobs': args.jobs,
                'codex_version': stdout.decode().strip(), 'version_probe_pid': version_child.pid,
                'version_probe_returncode': version_child.returncode,
                'counterbalance': [{'task': task.name, 'order': ['baseline', 'candidate'] if index % 2 == 0 else ['candidate', 'baseline']}
                                   for index, task in enumerate(TASKS)], 'trials': []}
    def persist():
        manifest['trials'] = records[:]
        manifest['aggregate'] = aggregate(records)
        temporary = args.output / '.manifest.next.json'
        temporary.write_text(json.dumps(manifest, indent=2, sort_keys=True) + '\n')
        temporary.replace(args.output / 'manifest.json')
    def pair(index, task):
        order = ['baseline', 'candidate'] if index % 2 == 0 else ['candidate', 'baseline']
        for arm in order:
            if stopped.is_set():
                return
            result = run_trial(task, arm, order, args.output, processes)
            with lock:
                records.append(result); persist()
            print(json.dumps({'task': task.name, 'arm': arm, 'passed': result.get('passed'),
                              'timed_out': result['timed_out'], 'elapsed_ms': result['elapsed_ms']}), flush=True)
    persist()
    def interrupted(signum, frame):
        stopped.set()
        processes.terminate_all()
        raise KeyboardInterrupt(f'interrupted by signal {signum}')
    signal.signal(signal.SIGINT, interrupted)
    signal.signal(signal.SIGTERM, interrupted)
    try:
        with ThreadPoolExecutor(max_workers=args.jobs) as pool:
            futures = [pool.submit(pair, index, task) for index, task in enumerate(TASKS)]
            for future in as_completed(futures): future.result()
    finally:
        processes.terminate_all()
        with lock: persist()
    print(json.dumps(manifest['aggregate'], sort_keys=True))
    return 0 if len(records) == 24 and all(row.get('error') is None for row in records) else 1


if __name__ == '__main__':
    raise SystemExit(main())
