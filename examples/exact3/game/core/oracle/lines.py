"""Count lead scaffolding and refresh the two README tables on request."""
import argparse
from pathlib import Path
import re

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--write', action='store_true', help='update the lead and World READMEs')
args = parser.parse_args()
here = Path(__file__).resolve().parent
core = here.parent
extensions = {'.py', '.rs', '.lsrk', '.sh', '.mjs'}


def lines(path):
    if path.is_file():
        return len(path.read_text().splitlines())
    return sum(lines(p) for p in path.rglob('*') if p.suffix in extensions
               and p.is_file() and 'vendor' not in p.relative_to(path).parts)


def report(path, pattern, replacement):
    text = path.read_text()
    new, count = re.subn(pattern, replacement, text, flags=re.DOTALL)
    if count != 1:
        raise ValueError(f'expected one count section in {path.name}, found {count}')
    print(replacement)
    if args.write and text != new:
        path.write_text(new)


shared_tests = sum(lines(path) for path in (core/'shared').glob('*_test.lsrk'))
shared_support = lines(core/'shared/check.sh') + lines(core/'shared/wasm.mjs')
report(core/'README.md', r'The shared tests contain [\d,]+ K lines and [\d,]+ lines of test drivers\.',
       f"The shared tests contain {shared_tests:,} K lines and {shared_support:,} lines of test drivers.")
base = lines(here/'base')
adapter = lines(here/'adapter')
tests = lines(here/'adapter/bypass.rs')
bridge = sum(lines(p) for p in (here/'adapter').glob('*.rs')) - tests
support = lines(here/'record_graph') + sum(lines(p) for p in here.iterdir()
              if p.is_file() and p.suffix in extensions and p.name != 'ledger.py')
report(core/'README.md', r'The [\d,]+ lines of oracle/base code.*?new aggregate CSV\.',
       f"""The {base:,} lines of oracle/base code and {adapter:,} lines of oracle/adapter
code are scaffolding, excluded from Rust coverage. Of the latter, {bridge:,}
lines bridge Rust calls, {tests:,} exercise the adapter and {adapter-tests-bridge:,} prepare
and run the overlay and bypass checks.
Another {support:,} lines in oracle/ build and diagnose the join, probe imports,
verify the tools and count scaffolding. The {lines(here/'ledger.py'):,} lines in oracle/ledger.py
validate group coverage against receipts and print a new aggregate CSV.""")
report(core/'world/README.md', r'Its [\d,]+ lines of oracle code',
       f"Its {lines(core/'world/oracle'):,} lines of oracle code")
