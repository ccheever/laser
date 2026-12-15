"""Run the K-backed CLI, including startup on an ephemeral loopback port."""
import re
import select
import subprocess
import sys

binary = sys.argv[1]
for args, reason in [
    (["--port"], "--port requires a value"),
    (["--port", "65536", "--bad"], "invalid --port"),
    (["--account"], "--account requires a value"),
    (["--account", "deny"], "configure a known fixture account"),
    (["--unknown", "--port"], "unknown fixture flag --unknown"),
]:
    reply = subprocess.run([binary, *args], capture_output=True, text=True, timeout=15)
    assert reply.returncode and reason in reply.stderr, reply
with subprocess.Popen([binary, "--port", "0", "--account", "alice", "--expired-token"],
                      stdout=subprocess.PIPE, text=True) as child:
    try:
        assert select.select([child.stdout], [], [], 15)[0]
        assert re.fullmatch(r"http://127\.0\.0\.1:[1-9][0-9]*", child.stdout.readline().strip())
    finally:
        child.terminate()
        child.wait(timeout=10)
