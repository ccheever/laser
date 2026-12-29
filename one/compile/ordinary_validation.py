"""Small independently exercised publication checks for the experiment harness."""
from pathlib import Path


def new_product(path, invoke, private_log=lambda _: None):
    path = Path(path)
    if path.exists():
        raise ValueError('reference output was not new')
    result = invoke()
    private_log(result.stdout + result.stderr)
    if result.returncode != 0 or not path.is_file():
        raise ValueError('reference did not publish a new successful output')
    return result, path.read_bytes()


def unchanged(expected, request, read, count=8):
    times = []
    for _ in range(count):
        elapsed = request()
        if read() != expected:
            raise ValueError('an unchanged request published a different object')
        times.append(elapsed)
    return times
