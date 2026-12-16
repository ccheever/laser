"""Build the merged production graph, and run landed checks on private copies."""
import csv
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys
import traceback
import records
import clock_link
import paint_link
import publication_link
import scope_link
import shared
import base_vendor
import carrier
import ce_providers


def manifest():
    with open('GROUPS.tsv') as stream:
        groups = list(csv.DictReader(stream, delimiter='\t'))
    seen = set()
    for row in groups:
        name = row['group']
        assert re.fullmatch('[a-z0-9_]+', name) and name not in seen, name
        assert row['needs'] == '-' or set(row['needs'].split(',')) <= seen, name
        assert row['ready'] in ('yes', 'no') and row['state'] in ('open', 'lead', 'done'), name
        seen.add(name)
    return groups


def inputs(root):
    listing = root / 'join.list'
    if listing.exists():
        return [root / line.strip() for line in listing.read_text().splitlines()
                if line.strip() and not line.startswith('#')]
    return sorted((p for p in root.glob('*.lsrk')
                   if not p.stem.endswith(('_test', '_tests')) and not p.stem.startswith('test_')),
                  key=lambda p: (p.name != 'types.lsrk', p.name))


def assemble(groups, order):
    seen = set()
    symbols = {}
    chunks = []
    imports = []
    working = set()
    base = Path.cwd()

    def add(path):
        # Select one provider across the independently versioned manifests.
        # The root audit checks all original copies before assembly.
        name = base_vendor.relative(path)
        if name is not None:
            current = Path('vendor/base/006') / name
            if current.is_file():
                path = current
        path = path.resolve()
        assert path.is_relative_to(base) and path.suffix == '.lsrk', path
        relative = str(path.relative_to(base))
        data = path.read_bytes()
        # Until routes imports the shared declaration, require its
        # complete local layout to be identical and emit it only once.
        if relative == 'routes/rows.lsrk':
            declaration = data.decode().split('pub record ', 1)
            if (len(declaration) == 2 and declaration[1].startswith('CeRoutesVisit:')
                    and all(not line.strip() or line.startswith('//')
                            for line in declaration[0].splitlines())):
                shared_layout = (base / 'types.lsrk').read_text().split('pub record CeRoutesVisit:', 1)[1]
                if declaration[1].strip() != 'CeRoutesVisit:' + shared_layout.split('\n\n', 1)[0].rstrip():
                    raise ValueError(f'{relative} differs from shared CeRoutesVisit')
                return
        key = hashlib.sha256(data).hexdigest()
        if key in seen:
            return
        if key in working:
            raise ValueError(f'import cycle through {relative}')
        working.add(key)
        body = []
        lines = re.sub(r'^(  )+', lambda m: '\t' * (len(m[0]) // 2), data.decode(), flags=re.M)
        # The snapshot session is private. Keep the public CeProjection
        # row from types.lsrk available to every group in the same graph.
        if relative == 'snapshot/mount.lsrk':
            lines = lines.replace('owner CeProjection:', 'owner CeSnapshotMount:')
        for line in lines.splitlines():
            match = re.fullmatch(r'from "([^"]+)" import (.+)', line)
            if match:
                file, names = match.groups()
                dependency = path.parent / file
                if not dependency.exists() and file == 'types.lsrk':
                    dependency = base / file
                if file == 'clock_reads.lsrk' and relative == 'shared/clock_source.lsrk':
                    # The complete graph already links the owner's original
                    # implementation. Isolated graphs need just its readers.
                    if 'state' not in selected:
                        append('state/clock_arm.lsrk (readers)', clock_link.source().splitlines())
                elif file == "drive_clock.lsrk" and relative == "shared/dispatch.lsrk":
                    if "engine" not in selected:
                        append("engine/clock.lsrk (cursor)", clock_link.drive().splitlines())
                elif file == "build_cursor.lsrk" and relative == "shared/build_store.lsrk":
                    if "paint" not in selected:
                        append("paint/sides.lsrk (cursor)", paint_link.cursor().splitlines())
                elif file == "paint_reads.lsrk" and relative == "shared/paint_store.lsrk":
                    if "paint" not in selected:
                        append("paint (vector and counters)", paint_link.source().splitlines())
                elif file == "publication.lsrk" and relative == "shared/services.lsrk":
                    if "state" not in selected:
                        append("state/state.lsrk (publication)", publication_link.source().splitlines())
                elif file == "drain.lsrk" and relative == "shared/shown.lsrk":
                    if "publish" not in selected:
                        append("publish/publisher.lsrk (drain)", publication_link.drain().splitlines())
                elif file == "scope.lsrk" and relative == "shared/scope_cache.lsrk":
                    if "snapshot" not in selected:
                        append("snapshot/snapshot.lsrk (scope)", scope_link.source().splitlines())
                else:
                    add(dependency)
                imports.extend((relative, x.strip()) for x in names.split(','))
            else:
                # A sibling may borrow an arena inside a linked call.
                # Flattening must not export that loan through the host ABI.
                if relative.startswith('shared/') and line.startswith('pub fn ') and 'Arena[' in line:
                    line = line.removeprefix('pub ')
                body.append(line)
        append(relative, body)
        working.remove(key)
        seen.add(key)

    def append(relative, body):
        for line in body:
            match = re.match(r'^(?:pub )?(?:fn|const|record|sum|owner) +([A-Za-z_]\w*)', line)
            if match:
                name = match[1]
                if name in symbols:
                    raise ValueError(f'{name} declared in {symbols[name]} and {relative}')
                symbols[name] = relative
        order.append(relative)
        chunks.append('\n'.join(body) + '\n')
    for path in ('vendor/kernel/schema/types', 'vendor/base/006/text', 'vendor/kernel/schema/common',
                 'vendor/base/006/fields', 'vendor/base/006/radix', 'vendor/base/006/number', 'vendor/base/006/pull',
                 'vendor/kernel/schema/numbers', 'vendor/kernel/schema/build/json',
                 'vendor/kernel/schema/node', 'vendor/kernel/schema/paint_order'):
        add(Path(path + '.lsrk'))
    production = []
    for group in groups:
        root = Path(group['group'])
        if not root.is_dir():
            continue
        files = inputs(root)
        for path in files:
            if 'vendor' in path.parts or 'support' in path.parts:
                add(path)
            elif path.resolve() != base / 'types.lsrk':
                production.append(path)
    # Independent lanes also request subsets. Include the two cross-group
    # loans even when their owning group was omitted from that request.
    selected = {group['group'] for group in groups}
    if 'paint' in selected and 'native' not in selected:
        add(Path('native/vendor/schema/rom.lsrk'))
        add(Path('native/vendor/schema/rows.lsrk'))
    if 'engine' in selected and 'windows' not in selected:
        production.insert(0, Path('windows/bounds.lsrk'))
    if 'engine' in selected and 'viewport' not in selected:
        for path in ce_providers.viewport:
            add(Path(path + '.lsrk'))
    # Fields selects individual functions and the active Unicode table.
    # Run its own assembly in a separate interpreter to keep the group's
    # join.py distinct from the lead module of the same name.
    if 'fields' in selected and Path('fields/join.list').exists() and 'scene_utf8' not in symbols:
        args = [sys.executable, '-B', '../oracle/dependencies.py']
        if 'base_m_integral' in symbols:
            assert 'base_ceilf' in symbols
            args.append('--state-math')
        body = subprocess.check_output(args, cwd='fields', text=True)
        append('fields/oracle/join.py (shared providers)', body.splitlines())
    append('vendor/engine/core-plan/bytecode/scan.lsrk (with providers)',
           ce_providers.bytecode('\n'.join(chunks)).splitlines())
    append('vendor/engine/core-plan/sites/panels.lsrk (cp_tabs)', ce_providers.panel_tabs().splitlines())
    add(Path('types.lsrk'))
    for path in inputs(Path('shared')):
        add(path)
    for path in production:
        add(path)
    if 'engine' in selected:
        if 'SceneWindow' not in symbols:
            add(Path('vendor/scene/types.lsrk'))
        add(Path('vendor/scene/row_pairs.lsrk'))
        column = ce_providers.column_index()
        if 'sc_column_index' in symbols:
            assert column.strip() in '\n'.join(chunks)
        else:
            append('vendor/kernel/schema/metrics.lsrk (sc_column_index)', column.splitlines())
        predicate = ce_providers.kept_declaration()
        if 'cd_kept_declared' in symbols:
            assert predicate.strip() in '\n'.join(chunks)
        else:
            append('vendor/engine/core-data/kept.lsrk (cd_kept_declared)', predicate.splitlines())
        append('vendor/engine/core-data/image.lsrk (with plan values)',
               ce_providers.saved_image('\n'.join(chunks)).splitlines())
        append('vendor/engine/core-route/declarations.lsrk (with location)',
               ce_providers.canonical('\n'.join(chunks)).splitlines())
    for path, name in imports:
        if name not in symbols:
            raise ValueError(f'{path} imports missing {name}')
    return '\n'.join(chunks)


def stage_references(root):
    # Some group checks compare their copies with the original Exact3
    # paths. Preserve their directory layout outside the writable crates.
    snapshots = Path(os.environ.get("CE_BASE_SNAPSHOTS", "../../base/snapshot")).resolve()
    exact3 = snapshots.parents[1]
    for name in ("base", "route", "kernel/schema", "location", "scene", "engine/core-route",
                 "plan/observe", "contract/cli/locations"):
        shutil.copytree(exact3 / name, root / name,
                        ignore=shutil.ignore_patterns(".git", "__pycache__", "target"))
    for name in ("contract/cli/shared.lsrk", "contract/cli/shared/development.lsrk"):
        (root / name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(exact3 / name, root / name)
    return root / "base/snapshot"


def report_stamp(evidence):
    # Reading the prior hash can update atime without producing output.
    info = evidence.stat()
    return info.st_ino, info.st_mtime_ns, info.st_size


def prepare_report(name, evidence):
    # Input verifies its previous receiver's source and compiler before
    # compiling. Require the runner to write a new report afterwards.
    # Publish writes into its shared scratch directory. Keep the last
    # run there until a replacement is available.
    if name in ('input', 'publish') and evidence.is_file():
        return report_stamp(evidence)
    evidence.unlink(missing_ok=True)
    return None


def group_result(name, code, evidence, prior=None):
    # A successful replay can exit zero while stock compilation blocks
    # rung 3. Preserve the exit code and the group's own report separately.
    info = dict(command=f'cd {name} && bash check.sh', exit=code, passed=False)
    try:
        if prior is not None and prior == report_stamp(evidence):
            raise ValueError(f'{name} left its previous evidence unchanged')
        report = json.loads(evidence.read_text())
        if not isinstance(report, dict):
            raise ValueError(f'{name} evidence is not an object')
        # Keep the original diagnostics from older ledgers even if their
        # result shape cannot certify a passing run.
        info['evidence'] = report
        if not isinstance(report.get('rungs'), dict):
            reason = report.get('rung3')
            detail = f' ({reason})' if isinstance(reason, str) else ''
            raise ValueError(f'{name} evidence has no rung results{detail}')
        if name == 'inspect':
            # Stock parity alone does not establish a clean integration.
            three = report['rungs'].get('3')
            if not isinstance(three, dict) or type(three.get('clean')) is not bool:
                raise ValueError('inspect did not finish its stock comparison')
            if report.get('rung3_clean') is not three['clean']:
                raise ValueError('inconsistent inspect integration result')
            if not three['clean']:
                raise ValueError('inspect stock parity still leaves rung 3 blocked')
        if name == 'windows':
            import group_sweeps
            group_sweeps.verify_windows_report(report)
            info['sweep'] = 'verified existing report with sampling.sample(rerun=False)'
        if name == 'publish':
            # This runner writes intermediate reports after K and again
            # before its native comparison. Only the last one has the gate.
            gate = report.get('regression_gate')
            three = report['rungs'].get('3')
            if not isinstance(gate, dict) or not isinstance(three, dict) or 'passed' not in three:
                raise ValueError('publish did not finish its native comparison')
            source = evidence.with_name('publish.lsrk')
            if report.get('sha256') != hashlib.sha256(source.read_bytes()).hexdigest():
                raise ValueError('publish comparison and source differ')
            if gate.get('passed') is not True:
                raise ValueError('publish stock comparison failed')
        failed = report.get('passed') is False or any(
            isinstance(r, dict) and r.get('passed') is False for r in report['rungs'].values())
        info['passed'] = code == 0 and not failed
        if code == 0 and not info['passed']:
            info['error'] = f'{name} exited zero but reported passed=false'
    except (ValueError, OSError) as e:
        info['error'] = str(e)
    return info


def group_checks(c, groups, result):
    for group in groups:
        name = group['group']
        if not Path(name).is_dir():
            continue
        tests = Path(name) / 'check.sh'
        if name == 'paint' and not tests.exists() and not Path('paint/coverage.csv').exists():
            # Until the standalone handoff lands, check.py drives paint directly.
            continue
        if not tests.is_file():
            result[name] = dict(passed=False, error='check.sh absent')
            continue
        checkout = c.scratch / 'checks' / name
        if checkout.exists():
            shutil.rmtree(checkout)
        snapshots = stage_references(checkout)
        path = checkout / 'engine/core-engine'
        # Preserve relative includes of frozen declarations and lead helpers.
        shutil.copytree(Path.cwd(), path, ignore=shutil.ignore_patterns('.git', '__pycache__'))
        evidence = path / name / 'evidence.json'
        if name == 'publish':
            evidence = c.target / 'ce-publish' / 'evidence.json'
        log = c.scratch / (name + '-check.log')
        cmd = ['bash', 'check.sh']
        if name in ('windows', 'input'):
            import group_sweeps
            try:
                stage = group_sweeps.stage_input if name == 'input' else group_sweeps.stage_windows
                stage(path)
            except (AssertionError, OSError, ValueError) as error:
                result[name] = dict(passed=False, error=str(error))
                print(name, error, flush=True)
                continue
        if name == 'native':
            cmd = [sys.executable, '-B', '../oracle/group_sweeps.py', 'native']
        env = dict(os.environ, PYTHONDONTWRITEBYTECODE='1', CE_BASE_SNAPSHOTS=str(snapshots))
        if name == 'inspect':
            env['CE_EVIDENCE'] = str(evidence.resolve())
        if os.getenv('LANE_ROOT'):
            env['BASH_ENV'] = str(Path(os.environ['LANE_ROOT']) / 'lane-env.sh')
        # Different groups may both link a captured Cargo artifact list
        # from the default target. Keep the lock across the rustc step.
        lockfile = c.target / 'core-engine' / 'groups.lock'
        with lockfile.open('a') as lock, log.open('w') as stream:
            fcntl.flock(lock, fcntl.LOCK_EX)
            c.check_pins()
            prior = prepare_report(name, evidence)
            print('Checking', name, flush=True)
            run = subprocess.run(cmd, cwd=path / name, stdout=stream, stderr=subprocess.STDOUT,
                                 env=env, pass_fds=(lock.fileno(),))
            info = group_result(name, run.returncode, evidence, prior)
        if name == 'native':
            info['command'] = 'cd native && python3 -B ../oracle/group_sweeps.py native'
        if not info['passed']:
            tail = log.read_text(errors='replace')[-2500:]
            if 'error' in info:
                # Missing or incomplete evidence is often secondary to
                # a failing compiler or fixture. Keep that diagnostic too.
                info['log_tail'] = tail
                print(info['error'], flush=True)
            else:
                info['error'] = tail
            print(tail, flush=True)
        result[name] = info
        # Long group checks can span several coordinator merges.
        (c.scratch / 'group-results.json').write_text(json.dumps(result, indent=2) + '\n')


def check(c, full):
    groups = manifest()
    result = c.report['combined'] = dict(order=[], groups={}, passed=False)
    try:
        result['imports'] = records.probe(c.scratch / 'records')
        if Path('state/oracle/ring.lsrk').exists():
            result['carrier'] = carrier.probe(c)
        source = assemble(groups, result['order'])
        result['sha256'] = hashlib.sha256(source.encode()).hexdigest()
        c.build('combined', source)
        result['retained'] = ce_providers.retained(c)
        result['shared'] = shared.probe(c)
        import adopt
        result['adopted'] = adopt.check(c.scratch / 'adopted', list(adopt.inputs()))
        adopt.verify(result['adopted'])
        import shared_sweeps
        result['sweeps'] = shared_sweeps.verify()
        c.run('rustc', '--edition=2021', '-O', 'oracle/threshold.rs', '-o', c.scratch / 'threshold')
        table = c.scratch / 'srgb.bin'
        table.write_bytes(struct.pack('<256I', *json.loads(Path('oracle/srgb/words.json').read_text())))
        changes = int(c.run(c.scratch / 'threshold', table))
        result['threshold'] = dict(command='rustc -O oracle/threshold.rs && ./threshold srgb.bin',
                                   colours=16777216, equal=0, platform_changes=changes)
        result['passed'] = True
    except Exception:
        result['error'] = traceback.format_exc()[-2000:]
        print(result['error'], flush=True)
    if full:
        # Long group runs can outlive a merge. Save the finished interface
        # stage separately, without granting a full or integrated pass.
        if result['passed']:
            c.check_pins()
            stage = dict(c.report, mode='seams', passed=True,
                         captured_by='full check before standalone groups',
                         snapshot_sha256=os.environ.get('CE_SNAPSHOT_SHA256'))
            path = c.scratch / 'seams-evidence.json'
            path.write_text(json.dumps(stage, indent=2) + '\n')
        group_checks(c, groups, result['groups'])
        result['passed'] &= all(g['passed'] for g in result['groups'].values())
    return result['passed']
