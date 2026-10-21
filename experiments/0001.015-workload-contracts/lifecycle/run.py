#!/usr/bin/env python3
"""Bounded native curl + modeled host lifecycle experiment; stdlib only."""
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

from host_model import run_models

ROOT = Path(__file__).resolve().parent


class Processes:
    def __init__(self):
        self.records = []

    def run(self, command, timeout=30):
        started = time.perf_counter()
        process = subprocess.Popen(command, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        record = {'command': [str(x) for x in command], 'pid': process.pid}
        self.records.append(record)
        try:
            out, err = process.communicate(timeout=timeout)
        except BaseException:
            process.kill()  # Only this recorded child PID; never kill by process name.
            process.communicate()
            record.update(returncode=process.returncode, interrupted=True)
            raise
        record.update(returncode=process.returncode, elapsed_ms=(time.perf_counter() - started) * 1000)
        if process.returncode:
            record['stderr'] = err.decode(errors='replace')[-8000:]
            raise RuntimeError(f'child {process.pid} exited {process.returncode}: {record["stderr"]}')
        return out.decode(), err.decode()


def fixtures():
    # This Python-owned fixture is the oracle. C++ receives only HTTP bytes,
    # never this expected value, a digest, or expected fixture length.
    return {'empty': b'', 'one_byte': b'\xa7',
            'boundary_4097': bytes(range(256)) * 16 + b'\x7f',
            'binary_65810': bytes(range(256)) * 257 + b'\x00lifecycle\xff\r\nEOF!\x00'}


def handler_for(payloads):
    class Handler(http.server.BaseHTTPRequestHandler):
        protocol_version = 'HTTP/1.1'

        def log_message(self, *_):
            pass

        def do_GET(self):
            payload = payloads.get(self.path.removeprefix('/'))
            if payload is None:
                self.send_error(404)
                return
            self.send_response(200)
            self.send_header('Content-Length', str(len(payload)))
            self.send_header('Content-Type', 'application/octet-stream')
            self.send_header('Connection', 'close')
            self.end_headers()
            try:
                self.wfile.write(payload)
                self.wfile.flush()
            except (BrokenPipeError, ConnectionResetError):
                # Expected when a client deliberately closes a paused transfer.
                pass
            self.close_connection = True
    return Handler


def curl_case(processes, binary, server, payloads, name, fixture, mode):
    output = ROOT / 'build' / f'{name}.accepted'
    payload = payloads[fixture]
    url = f'http://127.0.0.1:{server.server_port}/{fixture}'
    stdout, stderr = processes.run([str(binary), url, mode, str(output)], timeout=20)
    observation = json.loads(stdout)
    actual = output.read_bytes()
    checks = {
        'output_count_matches': len(actual) == observation['accepted_bytes'],
        'no_backing_overflow': not observation['overflow'],
        'explicit_detach': observation['detached'],
        'no_callback_after_detach_through_cleanup': observation['callbacks_after_detach_through_cleanup'] == 0,
        'storage_retained_across_close': observation['retained_before_close'] == observation['retained_after_close'] > 0,
        'storage_retained_until_cleanup': observation['retained_until_cleanup'] == observation['retained_before_close'],
        'storage_released_after_cleanup': observation['retained_after_cleanup'] == 0,
    }
    if mode in ('resume', 'broken_accept_pause'):
        checks.update(completion_success=observation['completion_seen'] and observation['completion_code'] == 0,
                      exact_payload=actual == payload,
                      pause_once=observation['pauses'] == bool(payload),
                      redelivery=not payload or (observation['redeliveries'] == 1 and observation['redelivery_matches']))
    elif mode == 'cancel_paused':
        checks.update(no_application_delivery=actual == b'' and observation['application_calls'] == 0,
                      paused_cancel=observation['pauses'] == 1 and not observation['completion_seen'])
    elif mode == 'closed_unpause':
        checks.update(no_application_delivery=actual == b'' and observation['application_calls'] == 0,
                      closed_foreign_callback_suppressed=observation['suppressed_closed_calls'] >= 1,
                      write_aborted=observation['completion_seen'] and observation['completion_code'] == 23)
    else:
        checks.update(exact_prefix=actual == payload[:len(actual)] and len(actual) >= observation['paused_bytes'],
                      one_application_invocation=observation['application_calls'] == 1,
                      redelivery=observation['redeliveries'] == 1 and observation['redelivery_matches'],
                      write_aborted=observation['completion_seen'] and observation['completion_code'] == 23)
    failures = [key for key, ok in checks.items() if not ok]
    control = mode == 'broken_accept_pause'
    # Only a byte mismatch detects this control; a crash or unrelated assertion
    # failure cannot accidentally make the negative-control check pass.
    passed = failures == ['exact_payload'] if control else not failures
    return {'name': name, 'kind': 'negative_control' if control else 'candidate',
            'passed': passed, 'detected': control and passed, 'fixture': fixture,
            'fixture_bytes': len(payload), 'expected_sha256': hashlib.sha256(payload).hexdigest(),
            'actual_sha256': hashlib.sha256(actual).hexdigest(),
            'assertions': checks, 'failed_assertions': failures,
            'observation': observation, 'stderr': stderr[-2000:]}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--output', type=Path, default=ROOT / 'raw.json')
    parser.add_argument('--no-sanitize', action='store_true', help='explicitly disable default ASan/UBSan')
    args = parser.parse_args()
    processes = Processes()
    results = {'schema': 'fire-lifecycle-surrogate-v1', 'passed': False,
               'runner_pid': os.getpid(), 'commands': processes.records,
               'host': {'platform': platform.platform(), 'python': sys.version,
                        'cpu_count': os.cpu_count(), 'load_average': os.getloadavg()},
               'source_sha256': {p: hashlib.sha256((ROOT / p).read_bytes()).hexdigest()
                                 for p in ['curl_lifecycle.cpp', 'run.py', 'host_model.py', 'README.md']},
               'timings_are_descriptive': True, 'curl_cases': [], 'model_cases': []}
    server = thread = None
    started = time.perf_counter()
    try:
        (ROOT / 'build').mkdir(exist_ok=True)
        compiler = shlex.split(os.environ.get('CXX', 'clang++'))
        results['compiler_version'] = processes.run(compiler + ['--version'])[0]
        results['curl_config_version'] = processes.run(['curl-config', '--version'])[0].strip()
        cflags = shlex.split(processes.run(['curl-config', '--cflags'])[0])
        libs = shlex.split(processes.run(['curl-config', '--libs'])[0])
        flags = ['-std=c++17', '-Wall', '-Wextra', '-Werror']
        if args.no_sanitize:
            flags += ['-O2']
            results['sanitizers'] = []
        else:
            flags += ['-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all', '-fno-omit-frame-pointer']
            results['sanitizers'] = ['address', 'undefined']
        binary = ROOT / 'build' / 'curl_lifecycle'
        processes.run(compiler + flags + cflags + [str(ROOT / 'curl_lifecycle.cpp'), '-o', str(binary)] + libs)
        payloads = fixtures()
        server = http.server.HTTPServer(('127.0.0.1', 0), handler_for(payloads))
        thread = threading.Thread(target=server.serve_forever, kwargs={'poll_interval': 0.05}, name='loopback-http')
        thread.start()
        results['loopback'] = {'address': '127.0.0.1', 'ephemeral_port': server.server_port,
                               'server_in_runner_process': True}
        cases = [('empty_resume', 'empty', 'resume'), ('one_byte_resume', 'one_byte', 'resume'),
                 ('boundary_resume', 'boundary_4097', 'resume'), ('binary_resume', 'binary_65810', 'resume'),
                 ('cancel_while_paused', 'binary_65810', 'cancel_paused'),
                 ('close_then_unpause', 'binary_65810', 'closed_unpause'),
                 ('close_during_unpause', 'binary_65810', 'close_during_unpause'),
                 ('accept_before_pause_control', 'binary_65810', 'broken_accept_pause')]
        for name, fixture, mode in cases:
            try:
                case = curl_case(processes, binary, server, payloads, name, fixture, mode)
            except Exception as exc:
                case = {'name': name, 'passed': False, 'error': repr(exc)}
            results['curl_cases'].append(case)
        results['model_cases'] = run_models()
        results['passed'] = all(x['passed'] for x in results['curl_cases'] + results['model_cases'])
    except Exception as exc:
        results['error'] = repr(exc)
    finally:
        if server is not None:
            if thread is not None:
                server.shutdown()
                thread.join(timeout=5)
            server.server_close()
        results['server_thread_stopped'] = thread is None or not thread.is_alive()
        results['passed'] = results['passed'] and results['server_thread_stopped']
        results['total_elapsed_ms'] = (time.perf_counter() - started) * 1000
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(json.dumps(results, indent=2) + '\n')
    print(json.dumps({'passed': results['passed'], 'output': str(args.output.resolve()),
                      'curl_cases': len(results['curl_cases']), 'model_cases': len(results['model_cases']),
                      'child_pids': [x['pid'] for x in processes.records]}))
    return 0 if results['passed'] else 1


if __name__ == '__main__':
    raise SystemExit(main())
