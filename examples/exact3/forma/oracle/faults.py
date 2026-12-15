"""Compile independent faults together, sharing the immutable vector blobs."""
import csv
import json
import re
from pathlib import Path

# The joined sources indent bodies with tabs. Match complete functions only.
FUNCTION = re.compile(r'(?m)^(?:pub )?fn (\w+)\(.*(?:\n(?:\t.*|(?=\n)))*')
TOKEN = re.compile(r'"(?:[^"\\]|\\.)*"|//[^\n]*|\b\w+(?=\()')


def functions(src):
    result = {m[1]: m[0] for m in FUNCTION.finditer(src)}
    assert len(result) == len(re.findall(r'(?m)^(?:pub )?fn ', src))
    return result


class Variants:
    def __init__(self, body, tests, passed):
        self.body = body
        self.functions = functions(body + tests)
        self.tests = [name for name in self.functions if name.startswith('test_forma_')]
        assert len(self.tests) == passed
        self.parents = {k: [] for k in self.functions}
        for name, code in self.functions.items():
            for word in TOKEN.findall(code):
                if word in self.parents:
                    self.parents[word].append(name)
        # Omit only the exported test wrappers. A variant can share all
        # constants and unchanged helpers with its control.
        self.common = body + FUNCTION.sub(
            lambda m: '' if m[1] in self.tests else m[0],
            tests.replace('@export_abi\n', ''))

    def variant(self, part, label, before, after):
        assert self.body.count(part) == 1 and part.count(before) == 1 and before != after, label
        changed = functions(part.replace(before, after))
        affected = [k for k, v in changed.items() if v.rstrip() != self.functions[k].rstrip()]
        assert len(affected) == 1, (label, affected)
        seen = set()
        while affected:
            key = affected.pop()
            if key not in seen:
                seen.add(key)
                affected.extend(self.parents[key])
        assert seen.intersection(self.tests), label
        prefix = 'forma_seed_' + label + '_'

        def rewrite(code):
            return TOKEN.sub(lambda m: prefix + m[0] if m[0] in seen else m[0], code)

        helpers = []
        checks = []
        for key, code in self.functions.items():
            if key not in seen:
                continue
            text = rewrite(changed.get(key, code)).removeprefix('pub ')
            # Inline the generated one-line wrappers to avoid a proliferation
            # of nearly identical functions. Private checks keep their bodies.
            if key in self.tests:
                lines = text.strip().splitlines()
                if len(lines) == 2 and lines[1].startswith('\treturn '):
                    checks.append(lines[1][8:])
                    continue
                checks.append(prefix + key + '()')
            helpers.append(text)
        # The ordinary replay already required all tests to pass on each
        # arm. For every fault require at least one disagreement on EACH arm.
        wrapper = '@export_abi\npub fn test_forma_mutant_' + label + '() -> bool:\n'
        wrapper += ''.join('\tif not ' + call + ': return true\n' for call in checks)
        return '\n'.join(helpers) + '\n' + wrapper + '\treturn false\n'


def run(c, group, body, tests, passed):
    with open(group / 'oracle/mutations.tsv') as handle:
        rows = list(csv.reader(handle, delimiter='\t'))
    assert rows and len(set(row[1] for row in rows)) == len(rows)
    # A mutation that removes an arity guard can trap before returning
    # a Boolean. Exercise the literal, single-fault program under laser
    # test, as in the core gate. Never turn a compiler error into credit.
    standalone = group / "oracle/standalone.txt"
    separate = set(standalone.read_text().split()) if standalone.exists() else set()
    def part(source):
        return (group / (source + ".lsrk")).read_text()
    # One variant runs all its reachable replay chunks as a single
    # Pilot test. Its fuel must cover the sum of those bounded calls.
    fuel = group / "oracle/mutation-fuel"
    options = ("--pilot-fuel", str(int(fuel.read_text()))) if fuel.is_file() else ()
    exercise(c, body, tests, passed, rows, separate, part, 'mutants', options)


def exercise(c, body, tests, passed, rows, separate, read_part, prefix, options=()):
    variants = Variants(body, tests, passed)
    assert separate <= set(r[1] for r in rows)
    for source, label, before, after in rows:
        if label not in separate:
            continue
        part = read_part(source)
        assert body.count(part) == 1 and part.count(before) == 1 and before != after
        path = c.work / (label + ".lsrk")
        c.write(path, body.replace(part, part.replace(before, after)) + tests)
        result = json.loads(c.run(c.laser, "test", path, *options, "--json", reject=True))
        assert result["fuel_exhausted"] == 0, result
        assert not result["ok"] and result["arms"] == c.arms and result["failed"] > 0
        assert result["passed"] + result["failed"] == passed
        c.stage.setdefault("standalone_mutations", {})[label] = result["failed"]
        c.stage["refused"].append(label)
        print("refused", label, flush=True)
    rows = [r for r in rows if r[1] not in separate]
    c.stage.setdefault('mutation_batches', [])
    for start in range(0, len(rows), 8):
        batch = rows[start:start+8]
        labels = [row[1] for row in batch]
        code = variants.common
        for source, label, before, after in batch:
            part = read_part(source)
            code += variants.variant(part, label, before, after)
        path = c.work / (prefix + '_' + str(start) + '.lsrk')
        c.write(path, code)
        result = json.loads(c.run(c.laser, 'test', path, *options, '--json'))
        assert result['fuel_exhausted'] == 0 and result['failed'] == 0 and not result['failures'], result
        if options:
            c.stage["mutation_pilot_fuel"]=result['pilot_fuel']
            c.stage["mutation_fuel_exhausted"]=result['fuel_exhausted']
        assert result['ok'] and result['arms'] == c.arms and result['passed'] == len(batch), (labels, result)
        c.stage['mutation_batches'].append(labels)
        c.stage['refused'].extend(labels)
        print('refused', *labels, flush=True)
