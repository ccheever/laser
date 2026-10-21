#!/usr/bin/env python3
"""Real loopback libcurl reentry; independently specified ordered-state oracle."""
import argparse
import hashlib
import http.server
import json
import os
from pathlib import Path
import platform
import shlex
import subprocess
import sys
import threading
import time

ROOT = Path(__file__).resolve().parent
PAYLOAD = bytes(range(256)) * 2 + b'\x00reentry\xff'
SCHEDULES = ('unchanged', 'edit', 'edit_undo', 'close', 'close_reopen', 'stale_pending', 'callback_refuse')
CONTROLS = (
    ('check_before_only', 'edit', 'revision_fence'),
    ('value_only', 'edit_undo', 'revision_fence'),
    ('missing_close', 'close', 'closed_fence'),
    ('missing_generation', 'close_reopen', 'registration_fence'),
    ('queue_value_callback', 'callback_refuse',
     ['callback_decision_return', 'exact_payload', 'synchronous_host_refusal', 'synchronous_value_return']),
)
STATE_KEYS = ('value', 'revision', 'open', 'generation', 'published',
              'published_value', 'published_revision', 'published_generation')


class Processes:
    def __init__(self):
        self.records = []

    def run(self, command, timeout=30):
        process = subprocess.Popen([str(x) for x in command], cwd=ROOT,
                                   stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        record = {'command': [str(x) for x in command], 'pid': process.pid,
                  'timed_out': False, 'killed': False, 'reaped': False}
        self.records.append(record)
        started = time.perf_counter()
        try:
            out, err = process.communicate(timeout=timeout)
        except subprocess.TimeoutExpired:
            record.update(timed_out=True, killed=True)
            process.kill()  # Recorded child only, always followed by reap.
            out, err = process.communicate()
        except BaseException:
            process.kill()
            out, err = process.communicate()
            record.update(killed=True, reaped=True, returncode=process.returncode,
                          stdout=out.decode(errors='replace'), stderr=err.decode(errors='replace'))
            raise
        record.update(returncode=process.returncode, reaped=True,
                      elapsed_ms=(time.perf_counter() - started) * 1000,
                      stdout=out.decode(errors='replace'), stderr=err.decode(errors='replace'))
        return record

    def checked(self, command):
        record = self.run(command)
        if record['returncode'] or record['timed_out']:
            raise RuntimeError(f'command failed: {record["command"]}; PID {record["pid"]}')
        return record['stdout'].strip()


class Handler(http.server.BaseHTTPRequestHandler):
    protocol_version = 'HTTP/1.1'

    def log_message(self, *_):
        pass

    def do_GET(self):
        if self.path != '/fixture':
            self.send_error(404)
            return
        self.send_response(200)
        self.send_header('Content-Length', str(len(PAYLOAD)))
        self.send_header('Content-Type', 'application/octet-stream')
        self.send_header('Connection', 'close')
        self.end_headers()
        self.wfile.write(PAYLOAD)
        self.wfile.flush()
        self.close_connection = True


def oracle(observation, actual, schedule):
    """Never consult a native 'passed' verdict; derive state and boundary obligations."""
    failures = set()

    def check(ok, name):
        if not ok:
            failures.add(name)

    check(actual == (b'' if schedule == 'callback_refuse' else PAYLOAD), 'exact_payload')
    check(observation['accepted_bytes'] == len(actual), 'accepted_count')
    check(not observation['overflow'], 'no_overflow')
    immediate, completion = observation['unpause_code'], observation['completion_code']
    # curl 8.5.0 easy.c returns Curl_client_unpause's replay error directly;
    # later CURLMSG_DONE need not repeat it. Never infer rejection from a
    # generic transport error or treat a later success as clearing this error.
    effective_error = immediate if immediate != 0 else completion
    check(observation['host_visible_error'] == effective_error, 'host_error_projection')
    if schedule == 'callback_refuse':
        check(immediate == 23 and effective_error == 23, 'synchronous_host_refusal')
        check(completion in (0, 23), 'refusal_retirement_status')
    else:
        check(immediate == 0 and completion == 0 and effective_error == 0, 'host_success')
    check(observation['replay_matches'], 'pause_replay_bytes')
    check(0 < observation['paused_bytes'] <= len(PAYLOAD), 'pause_count')
    events = observation['events']
    names = [event['event'] for event in events]
    required_once = ('expected_captured', 'write_pause_return', 'paused_bytes_replayed',
                     'precheck', 'foreign_enter', 'foreign_return', 'application_enter',
                     'application_return', 'publication_attempt', 'host_completion',
                     'cleanup_backing_alive', 'public_final')
    check(all(names.count(name) == 1 for name in required_once), 'required_named_events')
    check(names.count('published') + names.count('refused') == 1, 'one_publication_outcome')
    check(names[0] == 'expected_captured' and names[-1] == 'public_final', 'trace_endpoints')
    if failures & {'required_named_events', 'one_publication_outcome', 'trace_endpoints'}:
        return sorted(failures)
    index = {name: names.index(name) for name in required_once}
    chain = ('expected_captured', 'write_pause_return', 'precheck', 'foreign_enter',
             'paused_bytes_replayed', 'foreign_return', 'publication_attempt',
             'host_completion', 'cleanup_backing_alive', 'public_final')
    check(all(index[a] < index[b] for a, b in zip(chain, chain[1:])), 'named_boundary_order')
    check(index['foreign_enter'] < index['application_enter'] < index['application_return'] <
          index['foreign_return'], 'synchronous_value_return')
    mutation_names = {
        'unchanged': [], 'callback_refuse': [], 'edit': ['edit'], 'edit_undo': ['edit', 'edit'],
        'close': ['close'], 'close_reopen': ['close', 'reopen_same_slot'],
        'stale_pending': ['pending_completion_delayed', 'edit'],
    }[schedule]
    check([name for name in names if name in ('edit', 'close', 'reopen_same_slot',
                                             'pending_completion_delayed')] == mutation_names,
          'schedule_mutations')
    state = dict(value=7, revision=41, open=True, generation=101, published=False,
                 published_value=-1, published_revision=-1, published_generation=-1)
    inside = False
    write_n = None
    app_n = None
    accepted = 0
    edits = 0
    application_active = False
    allowed = set(required_once) | {'write_enter', 'write_return', 'edit', 'close',
        'reopen_same_slot', 'pending_completion_delayed', 'queued_value_callback', 'published', 'refused'}
    for position, event in enumerate(events):
        name = event['event']
        check(name in allowed, 'known_event')
        if name == 'foreign_enter':
            check(not inside, 'non_nested_foreign')
            inside = True
        check(event['inside_foreign'] == inside, 'foreign_stack_flag')
        if name == 'write_enter':
            check(write_n is None and event['n'] > 0, 'write_callback_nesting')
            write_n = event['n']
        elif name == 'write_pause_return':
            check(not inside and event['n'] == write_n and event['returned'] == 0x10000001,
                  'real_pause_return')
            check(event['n'] == observation['paused_bytes'], 'paused_count_matches')
            write_n = None
        elif name == 'write_return':
            check(event['n'] == write_n, 'exact_write_count')
            check(event['returned'] == (0 if schedule == 'callback_refuse' else write_n),
                  'callback_decision_return')
            accepted += event['returned']
            write_n = None
        elif name == 'application_enter':
            check(not application_active, 'one_active_application')
            application_active = True
            app_n = event['n']
            check(inside and app_n == write_n, 'synchronous_value_return')
            check(state['open'] and state['generation'] == 101, 'application_entry_fenced')
        elif name == 'application_return':
            check(application_active and event['n'] == app_n and
                  event['returned'] == (0 if schedule == 'callback_refuse' else app_n),
                  'application_return_count')
            check(inside, 'synchronous_value_return')
            application_active = False
        elif name == 'edit':
            edits += 1
            state['value'] = 7 if schedule == 'edit_undo' and edits == 2 else 9
            state['revision'] += 1
        elif name == 'close':
            state['open'] = False
        elif name == 'reopen_same_slot':
            state.update(open=True, generation=102, revision=41, value=7)
        elif name == 'published':
            check(state['revision'] == 41, 'revision_fence')
            check(state['open'], 'closed_fence')
            check(state['generation'] == 101, 'registration_fence')
            state.update(published=True, published_value=70,
                         published_revision=41, published_generation=101)
        elif name == 'refused':
            check(schedule == 'callback_refuse' or
                  not (state['revision'] == 41 and state['open'] and state['generation'] == 101),
                  'fresh_publication_must_succeed')
        elif name == 'foreign_return':
            check(write_n is None and not application_active and
                  event['returned'] in ((0, 23) if schedule == 'callback_refuse' else (0,)),
                  'foreign_call_return')
            check(event['returned'] == immediate, 'unpause_code_projection')
            inside = False
        elif name == 'host_completion':
            check(event['returned'] == completion, 'completion_code_projection')
        elif name == 'publication_attempt':
            check(not inside and not application_active and write_n is None, 'publication_after_return')
        if name in ('edit', 'close', 'reopen_same_slot'):
            if schedule == 'stale_pending':
                check(index['write_pause_return'] < position < index['precheck'], 'stale_pending_order')
            else:
                check(index['application_enter'] < position < index['application_return'],
                      'mutation_in_application_callback')
        check(all(event[key] == state[key] for key in STATE_KEYS), 'public_state_projection')
        check(event['accepted'] == accepted, 'accepted_offset_projection')
    check(not inside and write_n is None and not application_active, 'balanced_callbacks')
    check(accepted == len(actual), 'returned_bytes_match_file')
    return sorted(failures)


def run_case(processes, binary, server, build, mode, schedule, designated=None):
    name = f'{mode}__{schedule}'
    accepted_file = build / f'{name}.accepted'
    record = processes.run([binary, f'http://127.0.0.1:{server.server_port}/fixture',
                            mode, schedule, accepted_file], timeout=20)
    result = {'name': name, 'kind': 'candidate' if designated is None else 'negative_control',
              'pid': record['pid'], 'designated_violation': designated, 'passed': False}
    if record['returncode'] or record['timed_out'] or record['stderr']:
        result['instrument_error'] = 'child exit, timeout, or stderr; not semantic control evidence'
        return result
    try:
        observation = json.loads(record['stdout'])
        if (observation['pid'] != record['pid'] or observation['mode'] != mode or
                observation['schedule'] != schedule):
            raise ValueError('native observation identity differs from launched child')
        actual = accepted_file.read_bytes()
        violations = oracle(observation, actual, schedule)
        result.update(violations=violations, actual_sha256=hashlib.sha256(actual).hexdigest(),
                      event_count=len(observation['events']), final=observation['events'][-1],
                      host_outcome={key: observation[key] for key in
                                    ('unpause_code', 'completion_code', 'host_visible_error')})
        # Full native observation appears once, as the recorded child stdout.
        result['passed'] = not violations if designated is None else violations == sorted(designated if isinstance(designated, list) else [designated])
        result['detected'] = designated is not None and result['passed']
    except Exception as error:
        result['instrument_error'] = repr(error)
    return result


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--output', required=True, type=Path,
                        help='absolute new JSON path; refuses overwrite')
    args = parser.parse_args()
    if not args.output.is_absolute():
        parser.error('--output must be absolute')
    args.output.parent.mkdir(parents=True, exist_ok=True)
    # Reserve before launching any children, and preserve evidence even on error.
    with args.output.open('x') as output:
        processes = Processes()
        result = {'schema': 'fire-reentrant-publication-v1', 'candidate_pass': False,
                  'all_controls_detected': False, 'passed': False, 'runner_pid': os.getpid(),
                  'commands': processes.records, 'cases': [],
                  'host': {'platform': platform.platform(), 'python': sys.version,
                           'cpu_count': os.cpu_count(), 'load_average': os.getloadavg()},
                  'source_sha256': {name: hashlib.sha256((ROOT / name).read_bytes()).hexdigest()
                                    for name in ('publication.cpp', 'run.py', 'README.md', '.gitignore')},
                  'fixture_bytes': len(PAYLOAD), 'fixture_sha256': hashlib.sha256(PAYLOAD).hexdigest(),
                  'timings_are_descriptive': True,
                  'observation_relation': 'ordered-reentrant-publication-v2',
                  'serialization': 'one native thread; callback-free validation/install; no concurrent writers'}
        server = thread = None
        started = time.perf_counter()
        try:
            build = ROOT / 'build'
            build.mkdir(exist_ok=True)
            compiler = shlex.split(os.environ.get('CXX', 'clang++'))
            result['compiler_version'] = processes.checked(compiler + ['--version'])
            result['curl_config_version'] = processes.checked(['curl-config', '--version'])
            cflags = shlex.split(processes.checked(['curl-config', '--cflags']))
            libs = shlex.split(processes.checked(['curl-config', '--libs']))
            binary = build / 'publication'
            flags = ['-std=c++17', '-O1', '-g', '-Wall', '-Wextra', '-Werror',
                     '-fsanitize=address,undefined', '-fno-sanitize-recover=all',
                     '-fno-omit-frame-pointer']
            result['sanitizers'] = ['address', 'undefined']
            processes.checked(compiler + flags + cflags + [ROOT / 'publication.cpp', '-o', binary] + libs)
            server = http.server.HTTPServer(('127.0.0.1', 0), Handler)
            server.timeout = 1
            thread = threading.Thread(target=server.serve_forever,
                                      kwargs={'poll_interval': 0.05}, name='loopback-http')
            thread.start()
            result['loopback'] = {'address': '127.0.0.1', 'ephemeral_port': server.server_port,
                                  'server_in_runner_process': True}
            for schedule in SCHEDULES:
                result['cases'].append(run_case(processes, binary, server, build, 'candidate', schedule))
            for mode, schedule, designated in CONTROLS:
                result['cases'].append(run_case(processes, binary, server, build, mode, schedule, designated))
            result['candidate_pass'] = all(case['passed'] for case in result['cases']
                                           if case['kind'] == 'candidate')
            result['all_controls_detected'] = all(case['passed'] for case in result['cases']
                                                  if case['kind'] == 'negative_control')
        except Exception as error:
            result['error'] = repr(error)
        finally:
            if server is not None:
                if thread is not None:
                    server.shutdown()
                    thread.join(timeout=5)
                server.server_close()
            result['server_thread_stopped'] = thread is None or not thread.is_alive()
            result['all_children_reaped'] = all(record['reaped'] for record in processes.records)
            result['passed'] = (result['candidate_pass'] and result['all_controls_detected'] and
                                result['server_thread_stopped'] and result['all_children_reaped'])
            result['total_elapsed_ms'] = (time.perf_counter() - started) * 1000
            json.dump(result, output, indent=2)
            output.write('\n')
    print(json.dumps({'candidate_pass': result['candidate_pass'],
                      'all_controls_detected': result['all_controls_detected'],
                      'passed': result['passed'], 'output': str(args.output),
                      'cases': len(result['cases'])}))
    return 0 if result['passed'] else 1


if __name__ == '__main__':
    raise SystemExit(main())
