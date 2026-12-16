"""Let the aggregate driver schedule integration once all libraries are ready."""
import os


def before_audit():
    # Standalone checks have no parent and always proceed immediately.
    if os.environ.pop('CLI_SCHEDULE_AUDIT', None):
        print('CLI_READY_FOR_AUDIT', flush=True)
        if input() != 'audit':
            raise RuntimeError('missing audit instruction from CLI driver')


def run_checked_process(target, args, **kwargs):
    """Count ordinary group builds, two-worker mutations and Cargo jobs."""
    import fcntl
    import subprocess
    import time
    from contextlib import ExitStack

    command = str(args[0])
    jobs = 2 if command == 'kmutate' else 1
    if command == 'cargo':
        jobs = min(4, max(1, int(os.environ.get('CARGO_BUILD_JOBS', '1'))))
    # Allocate slots as one operation so two writers cannot each hold
    # half the requested slots while waiting for the other half.
    gate = target / 'cli-jobs'
    gate.mkdir(exist_ok=True)
    with ExitStack() as slots:
        with (gate / 'acquire').open('a') as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            pending = [slots.enter_context((gate / str(i)).open('a')) for i in range(4)]
            while jobs:
                busy = []
                for slot in pending:
                    try:
                        fcntl.flock(slot, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    except BlockingIOError:
                        busy.append(slot)
                    else:
                        jobs -= 1
                    if not jobs:
                        break
                if jobs:
                    # Any worker can finish first. Recheck all busy
                    # slots while the current child commands drain.
                    pending = busy
                    time.sleep(0.05)
        return subprocess.run(args, **kwargs)
