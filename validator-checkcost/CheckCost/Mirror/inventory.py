#!/usr/bin/env python3
"""[observed] Inventory direct mirrors and inherited families using source import closures."""
import difflib
import hashlib
import json
from pathlib import Path
import re
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
RAW = ROOT / 'raw/ck1m'
SOURCE_RAW = ROOT.parent / 'sc-cc0-build/raw/cc0b'
files = [ROOT / p for p in subprocess.check_output(['rg', '--files', '-g', '*.lean'], cwd=ROOT, text=True).splitlines()
         if p.startswith('validator') and not p.startswith('validator-checkcost/')]
modules = {'.'.join(p.relative_to(ROOT).parts[1:]).removesuffix('.lean'): p for p in files}
def header_imports(text):
    # [observed] Lean imports precede declarations; ignore nested header comments.
    depth, result = 0, []
    for line in text.splitlines():
        clean, i = '', 0
        while i < len(line):
            pair = line[i:i+2]
            if pair == '/-':
                depth += 1
                i += 2
            elif pair == '-/' and depth:
                depth -= 1
                i += 2
            elif pair == '--' and not depth:
                break
            else:
                if not depth:
                    clean += line[i]
                i += 1
        clean = clean.strip()
        if not clean or clean in ['module', 'prelude']:
            continue
        match = re.fullmatch(r'(?:public )?import (?:all )?([\w.]+)', clean)
        if match:
            result.append(match.group(1))
        else:
            break
    return result

imports = {m: header_imports(p.read_text()) for m, p in modules.items()}

def closure(module):
    todo, seen = [module], set()
    while todo:
        m = todo.pop()
        if m in seen:
            continue
        seen.add(m)
        todo.extend(imports.get(m, []))
    return seen

families = {}
for m, p in modules.items():
    if re.search(r'Certificate\.lowerFunctionState', p.read_text()) and re.search(r'/F\d\d\.lean$', str(p)):
        family = m.rsplit('.', 1)[0]
        families.setdefault(family, []).append(m)

weights = {}
inputs = {}
for stem in ['s3-project', 's3-marginal']:
    source = SOURCE_RAW / (stem + '.tsv')
    content = source.read_bytes()
    inputs[str(source)] = hashlib.sha256(content).hexdigest()
    (RAW / (stem + '-stage0.tsv')).write_bytes(content)
    rows = [l.split('\t') for l in content.decode().splitlines() if l.startswith('end\t')]
    weights[stem] = rows
for family, ms in families.items():
    families[family] = {'modules': sorted(ms), 'functions': len(ms), 'stage0': {}}
    for stem, rows in weights.items():
        selected = [r for r in rows if r[2] in ms and re.search(r'\.lowered\d\d(?:\.|$)', r[3])]
        families[family]['stage0'][stem] = {'checked_additions': len(selected),
            'kernel_seconds': sum(int(r[5])/1e9 for r in selected)} if selected else None

targets = ['Validator.S3.Axioms', 'S4Homes.Axioms', 'S4Homes.Recipe.Headline',
           'S4Shape.V2.Axioms', 'S4V2R.Axioms', 'S6.Axioms',
           'SInline.Integration.Axioms', 'SPromote.Integration.Axioms',
           'SClean.Integration.Axioms', 'STune.Integration.Axioms',
           'SShape.Integration.Axioms', 'SDscan.Integration.Axioms',
           'Layout.Dscan.Integration.Axioms', 'S6Final.Axioms']
results = []
for target in targets:
    cc = closure(target)
    inherited = {f: sum(m in cc for m in data['modules']) for f, data in families.items()}
    direct = [str(p.relative_to(ROOT)) for m, p in modules.items() if m in cc
              and re.search(r'/(?:Lowered)/F\d\d\.lean$', str(p))
              and not str(p).startswith(str(ROOT/'validator/'))]
    measured = [r for r in weights['s3-project'] if r[2] in cc
                and any(r[2] in d['modules'] for d in families.values())]
    results.append({'target': target, 'source_import_closure_modules': len(cc),
                    'certificate_mirrors_in_closure': inherited,
                    'configured_lowered_modules_in_closure': len(direct),
                    'stage0_measured_mirror_additions': len(measured),
                    'stage0_measured_mirror_kernel_seconds': sum(int(r[5])/1e9 for r in measured)})
configured = {}
for m, p in modules.items():
    if re.search(r'/Lowered/F\d\d\.lean$', str(p)) and 'validator/' not in str(p.relative_to(ROOT)):
        configured.setdefault(m.rsplit('.', 1)[0], []).append(str(p.relative_to(ROOT)))
report = {'certificate_families': families, 'targets': results,
          'other_lowering_families': {f: {'functions': len(ps), 'files': sorted(ps)} for f, ps in configured.items()},
          'stage0_inputs_sha256': inputs,
          'method': 'Source imports, not theorem reachability; inherited declarations are deduplicated by module.'}
(RAW/'predecessors.json').write_text(json.dumps(report, indent=2)+'\n')
print(json.dumps({'certificate_families':families,'targets':results},indent=2))

# [observed] Compare the complete bodies after their differing import/namespace headers.
comparisons, differences = {}, []
for a_path, c_path, anchor in [
    ('validator/Validator/Lower/FragmentV1Alloc/Symbolic.lean',
     'validator/Validator/Lower/FragmentV1/CertificateRecipes.lean', 'abbrev LowerM'),
    ('validator/Validator/Lower/FragmentV1Alloc/Statements.lean',
     'validator/Validator/Lower/FragmentV1/CertificateStatements.lean', 'structure Exits')]:
    a, c = (ROOT/a_path).read_text(), (ROOT/c_path).read_text()
    a, c = a[a.index(anchor):a.rindex('\nend ')], c[c.index(anchor):c.rindex('\nend ')]
    comparisons[anchor] = {'ordinary': a_path, 'certificate': c_path,
                           'body_bytes_equal': a == c,
                           'ordinary_body_sha256': hashlib.sha256(a.encode()).hexdigest(),
                           'certificate_body_sha256': hashlib.sha256(c.encode()).hexdigest()}
    differences.extend(difflib.unified_diff(a.splitlines(True), c.splitlines(True), fromfile=a_path, tofile=c_path))
(RAW/'definitions.json').write_text(json.dumps(comparisons, indent=2)+'\n')
(RAW/'definitions.diff').write_text(''.join(differences))

module_baseline = SOURCE_RAW/'s3-project.tsv.modules.tsv'
spike_inventory = RAW/'original-1.tsv.modules.tsv'
if spike_inventory.exists():
    old_modules = {line.split('\t')[0] for line in module_baseline.read_text().splitlines()}
    spike_modules = {line.split('\t')[0] for line in spike_inventory.read_text().splitlines()}
    extra = sorted(spike_modules-old_modules)
    delta = {'stage0_module_inventory': str(module_baseline),
             'stage0_sha256': hashlib.sha256(module_baseline.read_bytes()).hexdigest(),
             'spike_extra_modules': extra,
             'extra_nonspike_modules': [m for m in extra if not m.startswith('CheckCost.Mirror')]}
    (RAW/'import-delta.json').write_text(json.dumps(delta, indent=2)+'\n')
