#!/usr/bin/env python3
"""LZ4 and contract statement/definition pins, axiom audit, and literal binding.

Run from the repository root: python3 validator-lz4w/check_port.py
--capture saves the baseline pins before applying the port.
--package selects a saved baseline package for interleaved measurements.
--write-receipt records evidence only after all checks pass; it never blesses pins.
--scratch-audit runs the existing 263-pair checker with only its LZ4 imports.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
RAW = ROOT / 'raw/port1a'
# @ref LLP 0010.002#2-choices — evaluation changes must preserve every claim.


def sha(data):
    return hashlib.sha256(data).hexdigest()


def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT)


def blobs(base, paths):
    data = subprocess.check_output(['git', 'cat-file', '--batch'], cwd=ROOT,
                                   input=''.join(f'{base}:{p}\n' for p in paths).encode())
    cursor, result = 0, {}
    for path in paths:
        end = data.index(b'\n', cursor)
        _, kind, size = data[cursor:end].split()
        assert kind == b'blob', path
        cursor = end + 1
        result[path] = data[cursor:cursor + int(size)]
        cursor += int(size) + 1
    assert cursor == len(data)
    return result


MARKER = re.compile(
    r'(?m)^(?:(?:@\[[^\n]*\][ \t]*)?(?:(?:private|protected|noncomputable|unsafe) )*'
    r'(?P<kind>theorem|lemma|def|abbrev|structure|inductive|instance|class)\b|'
    r'(?:namespace|end|section|open|set_option|attribute|mutual)\b|#|/[-*]|--)')


def declarations(source):
    markers = list(MARKER.finditer(source))
    result = []
    for i, match in enumerate(markers):
        kind = match['kind']
        if kind is None:
            continue
        end = markers[i + 1].start() if i + 1 < len(markers) else len(source)
        block = source[match.start():end].rstrip()
        if kind in ['theorem', 'lemma']:
            block = block.split(':=', 1)[0].rstrip()
        result.append((kind, block))
    return result


def source_identity(package, base):
    all_paths = git('ls-tree', '-r', '--name-only', base, '--', 'validator-lz4w', 'validator',
                    'validator-lz4', 'showcase/lexer/fragment/ir').decode().splitlines()
    old_sources = blobs(base, [p for p in all_paths if p.endswith(
        ('.lean', '.toml', 'lean-toolchain', 'lake-manifest.json'))])
    counts = {'definitions': 0, 'statements': 0}
    for path, data in old_sources.items():
        if not path.startswith('validator-lz4w/') or not path.endswith('.lean'):
            continue
        old = data.decode()
        relative = Path(path).relative_to('validator-lz4w')
        current = set(declarations((package / relative).read_text()))
        for kind, block in declarations(old):
            assert (kind, block) in current, f'changed {kind} in {relative}: {block[:100]}'
            counts['statements' if kind in ['theorem', 'lemma'] else 'definitions'] += 1
    # These complete source files pin the claim and its shared interfaces.
    protected = ['Lz4W/Statement.lean', 'Lz4W/Headline.lean', 'Lz4W/Abstract.lean',
                 'Lz4W/Split/Statements.lean', 'Lz4W/Split/Assembly.lean']
    pins = {}
    for path in protected:
        old = old_sources['validator-lz4w/' + path]
        now = (package / path).read_bytes()
        assert old == now, f'changed frozen file: {path}'
        pins['validator-lz4w/' + path] = sha(now)
    # Refines, the ISA model and the specification are outside this port.
    for path, old in old_sources.items():
        if path.startswith('validator-lz4w/'):
            continue
        assert old == (ROOT / path).read_bytes(), f'changed dependency: {path}'
    counts['protected_source_sha256'] = pins
    return counts


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--package', type=Path, default=HERE)
    parser.add_argument('--base', help='source baseline (defaults to the captured main commit)')
    parser.add_argument('--tag', default='current')
    parser.add_argument('--capture', action='store_true')
    parser.add_argument('--write-receipt', action='store_true')
    parser.add_argument('--scratch-audit', action='store_true')
    args = parser.parse_args()
    package = args.package.resolve()
    (RAW / 'tmp').mkdir(parents=True, exist_ok=True)
    if args.scratch_audit:
        scratch = ROOT / 'validator-checkcost'
        imports = [line for line in (scratch/'CheckCost.lean').read_text().splitlines()
                   if line.startswith('import CheckCost.Lz4.')]
        modules = [line.split()[1] for line in imports]
        subprocess.run(['lake', '--no-cache', 'build', *modules], cwd=scratch, check=True)
        original = (scratch/'CheckCost/Lz4/Audit.lean').read_text()
        scoped = original.replace('import CheckCost\n', '\n'.join(imports) + '\n', 1)
        assert scoped.split('import Lean', 1)[1] == original.split('import Lean', 1)[1]
        path = RAW/'scratch-lz4-audit.lean'
        path.write_text(scoped)
        result = subprocess.check_output(['lake', 'env', 'lean', str(path)], cwd=scratch, text=True)
        print(result, end='')
        assert 'exact statement expression matches: 263' in result
        return 0
    # Read-only preflight binds the imported artifacts to their current sources.
    subprocess.run(['lake', '--no-cache', '--no-build', 'build', 'Lz4W.Headline'],
                   cwd=package, check=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    pinfile = HERE / 'statement-pins.json'
    pins = json.loads(pinfile.read_text()) if pinfile.exists() else None
    base = args.base or (pins['baseline'] if pins else 'main')
    identity = source_identity(package, base)
    rows = (HERE / 'decode-family.selection').read_text().splitlines()
    facts = [row[5:] for row in rows if row.startswith('decl ')]
    facts += ['Lz4W.Image.decodes', 'Lz4W.Image.size_instructions']
    assert len(facts) == 134
    names = RAW / 'pin-names.txt'
    names.write_text(''.join(name + '\n' for name in sorted(facts)))
    output = RAW / f'pins-{args.tag}.jsonl'
    env = {**os.environ, 'LAKE_JOBS': '1', 'LEAN_NUM_THREADS': '1', 'TMPDIR': str(RAW / 'tmp')}
    command = ['lake', 'env', 'lean', '--run', str(HERE / 'tools/PortPins.lean'), str(names), str(output)]
    result = subprocess.check_output(command, cwd=package, env=env, text=True)
    print(result, end='')
    reference = RAW / 'pins-baseline.jsonl'
    if args.capture:
        assert pins is None, 'statement pins already captured; refusing to overwrite'
        if reference.exists():
            assert reference.read_bytes() == output.read_bytes(), 'baseline descriptors differ'
        else:
            reference.write_bytes(output.read_bytes())
        descriptors = {row[0]: row for row in map(json.loads, output.read_text().splitlines())}
        pins = {'format': 'lz4w-statement-pins-v1', 'baseline': git('rev-parse', base).decode().strip(),
                'descriptor_count': len(descriptors), 'descriptor_sha256': sha(output.read_bytes()),
                'ported_type_sha256': {name: sha(descriptors[name][2].encode()) for name in sorted(facts)}}
        pinfile.write_text(json.dumps(pins, indent=2) + '\n')
    assert pins is not None, 'capture statement pins from the baseline package first'
    assert pins['format'] == 'lz4w-statement-pins-v1'
    assert pins['descriptor_sha256'] == sha(output.read_bytes()), 'compiled statement/definition descriptors differ'
    descriptors = {row[0]: row for row in map(json.loads, output.read_text().splitlines())}
    assert len(descriptors) == pins['descriptor_count']
    assert {name: sha(descriptors[name][2].encode()) for name in sorted(facts)} == pins['ported_type_sha256']
    # The private contract proof keeps the original type and every definition in it.
    contract_pinfile = HERE / 'contract-statement-pins.json'
    contract_pins = json.loads(contract_pinfile.read_text())
    contract_names = RAW / 'contract-pin-names.txt'
    contract_names.write_text('LaserFragment.program_contract\n')
    contract_output = RAW / f'contract-pins-{args.tag}.jsonl'
    command = ['lake', 'env', 'lean', '--run', str(HERE / 'tools/PortPins.lean'),
               str(contract_names), str(contract_output)]
    print(subprocess.check_output(command, cwd=package, env=env, text=True), end='')
    contract_bytes = contract_output.read_bytes()
    assert len(contract_bytes.splitlines()) == contract_pins['descriptor_count']
    assert sha(contract_bytes) == contract_pins['descriptor_sha256'], 'contract statement/definitions differ'
    image = subprocess.check_output(['python3', str(HERE / 'check_image.py'),
                                     '--image', str(package / 'Lz4W/Image.lean')], env=env, text=True)
    print(image, end='')
    receipt = {'format': 'lz4w-port1a-v1', 'baseline': git('rev-parse', base).decode().strip(),
               'source_identity': identity, 'statement_descriptor_sha256': sha(output.read_bytes()),
               'contract_descriptor_sha256': sha(contract_bytes),
               'headline_axioms': ['Classical.choice', 'Quot.sound', 'propext'],
               'image_sha256': '0804d1d0f3d95f276823c50eeb9252fc80d8aff5d47a5580a5c06b9933a1bc44',
               'source_sha256': {'validator-lz4w/' + str(p.relative_to(package)): sha(p.read_bytes())
                                 for p in sorted(package.rglob('*.lean'))
                                 if not {'.lake', 'raw', 'tools'}.intersection(p.relative_to(package).parts)},
               'configuration_sha256': {name: sha((package/name).read_bytes()) for name in
                                        ['lakefile.toml', 'lake-manifest.json', 'lean-toolchain']},
               'evidence_sha256': {str(p.relative_to(ROOT)): sha(p.read_bytes()) for p in [
                   HERE/'check_port.py', HERE/'check_image.py', HERE/'tools/PortPins.lean',
                   HERE/'tools/ExportTable.lean', HERE/'image-template.txt', pinfile, contract_pinfile]}}
    private_config = package / 'contract-validator'
    if private_config.exists():
        receipt['configuration_sha256'].update({
            'contract-validator/' + name: sha((private_config/name).read_bytes())
            for name in ['lakefile.toml', 'lake-manifest.json', 'lean-toolchain']})
    receipt_path = package / 'port-1a-receipt.json'
    if args.write_receipt:
        receipt_path.write_text(json.dumps(receipt, indent=2) + '\n')
    elif not args.capture:
        assert json.loads(receipt_path.read_text()) == receipt, 'stale port receipt; review and refresh it'
    print(f'PASS: {identity["definitions"]} source definitions, {identity["statements"]} statement headers; '
          f'{len(facts)} ported statement pins and their definition closure are byte-identical')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
