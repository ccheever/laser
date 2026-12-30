"""Run self-contained array observations. Pass an Ibex compiler after --ibex for each comparison."""
from argparse import ArgumentParser
import json
import os
from pathlib import Path
import selectors
import subprocess as sp
import tempfile
import time


# @ref LLP 0068.036.007#revision-after-the-survey — specify the effects of coercion, too.
def cases():
    yield "separator", """
let count = 0
const sep = { toString() { count++; return 'λ' } }
const joined = ['x'].join(sep)
return count + '/' + (joined === 'x') + '/' + joined.charCodeAt(0)
""", "1/true/120"
    yield "throwing", """
let trace = ''
const value = { toString() { trace += 'v'; return 'x' } }
const sep = { toString() { trace += 's'; throw new TypeError('sep') } }
try { [value].join(sep) } catch (e) { return trace + '/' + e.name }
return 'missed'
""", "s/TypeError"
    yield "snapshot", """
const a = [1, 2]
const s = { toString() { a.push(3); return ':' } }
return a.join(s)
""", "1:2"
    yield "holes", """
const a = [, undefined, 2, 1]
a.sort()
return a.join('|') + '/' + (2 in a) + '/' + (3 in a)
""", "1|2||/true/false"
    yield "same_value", "return Object.is(NaN, NaN) + '/' + Object.is(-0, 0)", "true/false"
    # The strings below are round-trip ECMAScript decimal literals, all ASCII.
    numbers = ["-0.0000012345678901234567", "0", "-1", "11", "2", "65535", "65536", "100000", "1e+21"]
    for i in range(len(numbers)):
        values = [numbers[i], numbers[(i + 3) % len(numbers)], numbers[0], "2", "11"]
        yield f"sort{i}", f"return [{','.join(values)}].sort().join('|')", "|".join(sorted(values))
    for count in range(5):
        for j, sep in enumerate(["", ",", "λ", "😀"]):
            values = ["x", "", "β", "z"][:count]
            args = json.dumps(values)
            yield f"join{count}_{j}", f"return {args}.join({json.dumps(sep)})", sep.join(values)


def follow_up():
    """Open cases from the conformance comparison, kept separate from the original 34."""
    yield "inherited", """
const obj = Object.create({1: 2})
obj[0] = 3
obj[2] = 1
obj.length = 3
const before = Array.prototype.join.call(obj, '/')
Array.prototype.sort.call(obj)
return before + ':' + Array.prototype.join.call(obj, '/') + ':' + obj.hasOwnProperty(1)
""", "3/2/1:1/2/3:true"
    yield "extensible", """
return String(Object.isExtensible(Object.prototype))
""", "true"
    for method in ("join", "sort"):
        for key in ("length", "name"):
            yield method + "_" + key, f"""
const d = Object.getOwnPropertyDescriptor(Array.prototype.{method}, '{key}')
return [d.value, d.writable, d.enumerable, d.configurable].join('/')
""", ("1" if key == "length" else method) + "/false/false/true"


def render(rows):
    lines = []
    for name, body, expected in rows:
        lines.append(f"function check_{name}() {{\n{body}\n}}\n"
                     f"console.log('{name}=' + check_{name}())")
    return "\n".join(lines) + "\n"


def run(command, folder, timeout=60):
    """Bound stdout while the process is running, including before its first newline."""
    data = bytearray()
    end = time.monotonic() + timeout
    with sp.Popen(command, cwd=folder, stdout=sp.PIPE, stderr=sp.DEVNULL) as job, selectors.DefaultSelector() as ready:
        try:
            ready.register(job.stdout, selectors.EVENT_READ)
            while True:
                left = end - time.monotonic()
                if left <= 0 or not ready.select(left):
                    raise RuntimeError("runner timed out")
                chunk = os.read(job.stdout.fileno(), 65537 - len(data))
                if not chunk:
                    break
                data.extend(chunk)
                if len(data) > 65536:
                    raise RuntimeError("output too long")
            status = job.wait(timeout=max(0, end - time.monotonic()))
            if status:
                raise RuntimeError(f"runner failed with status {status}")
        except sp.TimeoutExpired:
            raise RuntimeError("runner timed out") from None
        finally:
            if job.poll() is None:
                job.kill()
    return data


def check(rows, command, folder):
    path = Path(folder, "test.js")
    path.write_text(render(rows))
    data = run([*command, str(path)], folder)
    lines = data.decode().splitlines()
    if len(lines) != len(rows) or any(not line.startswith(row[0] + "=") for row, line in zip(rows, lines)):
        raise RuntimeError("incomplete or unexpected output")
    return [(name, expected, line[len(name)+1:]) for (name, _, expected), line in zip(rows, lines)
            if line != name + "=" + expected]


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("--ibex", action="append", type=Path, default=[])
    parser.add_argument("--follow-up", action="store_true", help="include six post-trial conformance cases")
    args = parser.parse_args()
    rows = list(cases())
    failed = False
    with tempfile.TemporaryDirectory() as folder:
        # Wrong result, wrong effect, wrong coercion and wrong ordering.
        wrong = [(k, body.replace('count++', 'count += 0').replace("return trace", "return 'wrong' + trace")
                  .replace(".sort()", ".sort((a,b) => a-b)").replace("joined === 'x'", "false"), want)
                 for k, body, want in rows]
        assert {"separator", "throwing", "sort0"} <= {x[0] for x in check(wrong, ["node"], folder)}
        for bad in (["node", "-e", "process.exit(2)"], ["node", "-e", "process.exit(0)"]):
            try:
                check(rows, bad, folder)
            except RuntimeError:
                continue
            raise AssertionError("accepted a broken runner")
        for source, reason in (("process.stdout.write('z'.repeat(65537))", "output too long"),
                               ("setInterval(() => {}, 1000)", "runner timed out")):
            try:
                run(["node", "-e", source], folder, timeout=2 if reason == "output too long" else 0.25)
            except RuntimeError as error:
                assert str(error) == reason, error
            else:
                raise AssertionError("runner ignored its limit")
        if args.follow_up:
            rows.extend(follow_up())
        for i, command in enumerate([["node"]] + [[str(x.resolve()), "run"] for x in args.ibex]):
            label = "Node" if not i else f"Ibex {i}"
            try:
                diff = check(rows, command, folder)
                print(label, len(rows), "observations", len(diff), "differences")
                for k, want, got in diff:
                    row = next(x for x in rows if x[0] == k)
                    print(k, repr(want), repr(got), "isolated", check([row], command, folder))
                    print(render([row]))
                failed |= bool(diff)
            except RuntimeError as error:
                print(label, error)
                failed = True
    return failed


if __name__ == "__main__":
    raise SystemExit(main())
