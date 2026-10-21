"""Deterministic SIGTERM check at the pending shared-trap/restart boundary."""
from collections import Counter
import json
import os
import selectors
import subprocess
import time


def check(node, root, timeout):
    command = [node, str(root / 'runtime.mjs'), '--termination-check']
    child = subprocess.Popen(command, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    started = time.perf_counter_ns()
    deadline = time.monotonic() + timeout
    prefix, buffer, stdout, stderr = b'', b'', b'', b''
    boundary, failure, signals = None, None, []
    selector = selectors.DefaultSelector()
    selector.register(child.stderr, selectors.EVENT_READ)
    try:
        while boundary is None:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                failure = 'termination boundary deadline exceeded'
                break
            ready = selector.select(remaining)
            if not ready:
                failure = 'termination boundary deadline exceeded'
                break
            data = os.read(child.stderr.fileno(), 65536)
            if not data:
                failure = 'runtime exited before the termination boundary'
                break
            prefix += data
            buffer += data
            while b'\n' in buffer:
                line, buffer = buffer.split(b'\n', 1)
                event = json.loads(line)
                if event.get('event') == 'termination-boundary':
                    boundary = event
        if child.poll() is None:
            signals.append({'pid': child.pid, 'signal': 'SIGTERM'})
            child.terminate()
        try:
            stdout, stderr = child.communicate(timeout=max(.001, deadline - time.monotonic()))
        except subprocess.TimeoutExpired:
            failure = failure or 'runtime did not drain after task-owned SIGTERM'
            signals.append({'pid': child.pid, 'signal': 'SIGKILL'})
            child.kill()
            stdout, stderr = child.communicate()
    except Exception as error:
        failure = '%s: %s' % (type(error).__name__, error)
    finally:
        selector.close()
        if child.poll() is None:
            signals.append({'pid': child.pid, 'signal': 'SIGTERM'})
            child.terminate()
            try:
                stdout, stderr = child.communicate(timeout=3)
            except subprocess.TimeoutExpired:
                signals.append({'pid': child.pid, 'signal': 'SIGKILL'})
                child.kill()
                stdout, stderr = child.communicate()
        child.wait()
        child.stdout.close()
        child.stderr.close()
    errors = [failure] if failure else []
    try:
        observation = json.loads(stdout)
        events = [json.loads(line) for line in (prefix + stderr).splitlines()]
    except (ValueError, UnicodeDecodeError) as error:
        observation, events = None, []
        errors.append('invalid termination evidence: %s' % error)
    if observation is not None:
        def require(condition, message):
            if not condition:
                errors.append(message)
        spawned = [e for e in events if e.get('event') == 'spawn']
        exited = [e for e in events if e.get('event') == 'exit']
        stops = [i for i, e in enumerate(events) if e.get('event') == 'shutdown-start']
        require(boundary is not None and boundary.get('label') == 'shared-trap-reply-held', 'missing pending-trap barrier')
        require(boundary is not None and boundary.get('host_pid') == child.pid, 'wrong barrier host PID')
        require(child.returncode == 143, 'runtime must exit with its handled SIGTERM status')
        require(signals == [{'pid': child.pid, 'signal': 'SIGTERM'}], 'expected one signal to the owned runtime PID')
        require(observation.get('trial_aborted') is True and observation.get('abort_error') == 'HostStopped',
                'pending trial must abort when shutdown closes its domain')
        require(observation.get('post_drain_owned_children') == 0, 'owned children remain after shutdown')
        require(Counter(e['mode'] for e in spawned) == {'--domain': 1, '--producer': 1},
                'restart or unrelated process spawned at termination boundary')
        require(len(stops) == 1 and not any(e.get('event') == 'spawn' for e in events[stops[0] + 1:]),
                'process spawned after synchronous shutdown fence')
        require(Counter(e['pid'] for e in spawned) == Counter(e['pid'] for e in exited),
                'every registered child must close before runtime exit')
        require(all(p.get('signal') == 'SIGTERM' and p.get('exit_status') is None
                    for p in observation.get('processes', [])), 'unexpected owned child exit accounting')
        require(Counter(p['pid'] for p in observation.get('processes', [])) == Counter(e['pid'] for e in spawned),
                'registered process ledger differs from spawn events')
        require(any(e.get('event') == 'shutdown-complete' and e.get('live_pids') == [] for e in events),
                'shutdown did not await all registered children')
    return {'command': command, 'pid': child.pid, 'exit_status': child.returncode, 'signals': signals,
            'wall_ns': time.perf_counter_ns() - started, 'boundary': boundary, 'observation': observation,
            'stderr': (prefix + stderr).decode(errors='replace'), 'failures': errors, 'contract_pass': not errors}
