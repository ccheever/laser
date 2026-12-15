"""Check provenance and count the actual vector literals in the Pilot program."""
import collections
import re
from vectors import D, cases, packed

tests = set(re.findall(r"^test (\S+) \.\.\. ok$", (D/"run-2-1.log").read_text(), re.M))
# The document workers are unnamed scoped threads.
tests.remove("this_repositorys_own_documents_hold_the_invariants")
tests.add("documents")
program = (D/"test.lsrk").read_text()
batches = re.findall(r'md_replay\(data: b"([^"]*)"', program)
actual = collections.Counter()
for literal in batches:
    blob = bytes.fromhex(literal.replace("\\x", ""))
    while blob:
        size = 36 + sum(int.from_bytes(blob[i:i+4], "little") for i in range(16,36,4))
        assert size <= len(blob)
        actual[blob[:size]] += 1
        blob = blob[size:]

seen = set()
full = collections.Counter()
sample = collections.Counter()
chosen = set()
for row in cases():
    name = row[4].decode()
    seen.add(name)
    group = name.split("::")[0] if "::" in name else "markdown"
    if name in ("value_boundaries", "segment_borrows", "literal_command_inputs", "seeded_boundaries"):
        group = "added"
    full[group] += 1
    if len(row[5]) > 512:
        continue
    if name in ("documents", "seeded_boundaries"):
        key = name, row[0], len(row[5])//24
        if key in chosen:
            continue
        chosen.add(key)
    actual[packed(row)] -= 1
    sample[group] += 1

assert tests == seen, tests ^ seen
assert all(n == 0 for n in actual.values())
print("matched", len(seen), "captured test names including workers, Pilot/total by module",
      *(f"{k}={sample[k]}/{full[k]}" for k in sorted(full)))
