"""Run the K suite, regenerate the oracle in disposable workspaces and verify integration."""
import gzip
import hashlib
import json
import os
import pathlib
import platform
import re
import shlex
import shutil
import subprocess
import sys

from fast import suite
from harvest import collect
from integrate import prepare
from join import join
from mutate import survey, targeted

P = pathlib.Path
env = os.environ
root = P.cwd()
work = P(env['CARGO_TARGET_DIR']).resolve() / 'hosted'
work.mkdir(parents=True, exist_ok=True)
env['TMPDIR'] = str(work)
laser = env['LASER']
commands = []


def run(*args, cwd=work, log=None):
    cmd = shlex.join(args).replace(laser, '$LASER').replace(str(work), '$WORK')
    commands.append(cmd)
    print(cmd, flush=True)
    child = env.copy()
    if args[0] == laser and env.get('HOSTED_SDK'):
        child['SDKROOT'] = env['HOSTED_SDK']
    p = subprocess.run(args, cwd=cwd, env=child, capture_output=True, text=True)
    if log:
        (work/log).write_text(p.stdout)
        (work/(log+'.stderr')).write_text(p.stderr)
    if p.returncode:
        print(p.stdout[-1800:], p.stderr[-2600:], flush=True)
        p.check_returncode()
    return p.stdout if args[0] == 'cargo' else p.stdout + p.stderr


def workspace(name):
    tree=P(env['RUST_TREE']).resolve()
    dst=work/name
    dst.mkdir(exist_ok=True)
    for x in tree.iterdir():
        if x.name in ('game', '.git', 'target'):
            continue
        link = dst/x.name
        if link.is_symlink():
            link.unlink()
        link.symlink_to(x)
    game=dst/'game'
    if game.exists():shutil.rmtree(game)
    shutil.copytree(tree/'game',game,ignore=shutil.ignore_patterns('target','.git'),symlinks=True)
    return game


def cases(game, label, package, *options):
    out = run('cargo', 'test', '--offline', '--locked', '-p', 'exact-game-'+package,
              *options, cwd=game, log=label+'.log')
    counts = re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;', out)
    total = sum(int(n) for n, _, _ in counts)
    assert total and all(f == i == '0' for _, f, i in counts), counts
    print(label, total, 'passed', flush=True)
    return dict(command=commands[-1], passed=total, groups=[int(x[0]) for x in counts])


def original():
    game = workspace('reference')
    examples = game/'hosted/examples'
    examples.mkdir(exist_ok=True)
    answers = {}
    for name in ('vectors', 'answers', 'plain'):
        path = examples/(name+'.rs')
        shutil.copyfile('oracle/'+name+'.rs', path)
        out = run('cargo', 'run', '--offline', '--locked', '--quiet', '--features',
                  'dev-observer', '-p', 'exact-game-hosted', '--example', name,
                  cwd=game, log=name+'.log')
        assert out == P('oracle/'+name+'.txt').read_text(), name
        answers[name] = dict(command=commands[-1], rows=len(out.splitlines()))
        path.unlink()
    trace = collect(game, work, run, 'rust')
    assert trace == gzip.decompress(P('oracle/trace.gz').read_bytes())
    return answers, trace, commands[-1]


def integrated(trace):
    game = workspace('integrated')
    prepare(game, work)
    fresh = collect(game, work, run, 'new')
    assert trace == fresh and trace.count(b' begin\n') > 0
    result = dict(trace_command=commands[-1], trace_cases=trace.count(b' begin\n'),
                  trace_lines=len(trace.splitlines()), trace_sha256=hashlib.sha256(trace).hexdigest())
    for project in ('hosted', 'fixtures/drift', 'fixtures/greybox'):
        reference = P(env['RUST_TREE'])/'game'/project
        for path in reference.rglob('*.rs'):
            rel = path.relative_to(reference)
            if project != 'hosted' or rel.parts[0] == 'tests':
                assert path.read_bytes() == (game/project/rel).read_bytes(), path
    obs = ('--features', 'dev-observer')
    result['debug_observer'] = cases(game, 'debug_observer', 'hosted', *obs)
    result['release'] = cases(game, 'release', 'hosted', '--release')
    result['release_observer'] = cases(game, 'release_observer', 'hosted', '--release', *obs)
    result['drift'] = cases(game, 'drift', 'drift')
    result['greybox_gamepad'] = cases(game, 'gamepad', 'greybox', '--test', 'gamepad')
    return result


def audit_cases():
    """Every pinned test must have an actual passing result in at least one profile."""
    ran = set()
    for profile in ('debug_observer', 'release', 'release_observer'):
        output = (work/(profile+'.log')).read_text()
        for name in re.findall(r'test (.+?) \.\.\. ok', output):
            ran.add(name.split('::')[-1])
    by_file = {}
    expected = set()
    for src in sorted((P(env['RUST_TREE'])/'game/hosted/tests').glob('*.rs')):
        text = src.read_text()
        cases = set(re.findall(r'#\[test\]\s+fn (\w+)', text))
        assert len(cases) == text.count('#[test]') and cases.isdisjoint(expected)
        by_file[src.name] = len(cases)
        expected.update(cases)
    assert expected and expected == ran, (expected - ran, ran - expected)
    return by_file


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else 'check'
    assert mode in ('check', 'k', 'bench', 'mutations')
    # Resolve the published snapshots relative to this checkout, even without .git.
    base = P('../../base')
    report = run(sys.executable, '-B', str(base/'refresh.py'), 'vendor/base', cwd=root)
    print(report.replace(str(root) + '/', ''), flush=True)
    latest = max(p.name for p in (base/'snapshot').glob('[0-9][0-9][0-9]'))
    files = sorted(str(p.relative_to('vendor/base')) for p in P('vendor/base').rglob('*.lsrk'))
    snapshot = dict(command='python3 -B ../../base/refresh.py vendor/base', snapshot=latest, files=files)
    if mode == 'mutations':
        print(survey(work), targeted(work))
        return
    (work/'hosted.lsrk').write_text(join())
    if mode != 'bench':
        (work/'suite.lsrk').write_text(suite())
        test = run(laser, 'test', 'suite.lsrk', log='test.log')
        print(test[-300:], flush=True)
        counts = re.search(r'3-arm parity test .*: (\d+)/(\d+) passed', test)
        assert counts and counts[1] == counts[2]
        parity = dict(command=commands[-1], passed=int(counts[1]), arms=['-O3', 'ASan/UBSan', 'Pilot'])

    verify = json.loads(run(laser, 'verify', 'hosted.lsrk', '--lean', '--json', log='verify.json'))
    assert verify['ok'] and verify['verification_mode'] == 'lean4'
    build = run(laser, 'build', 'hosted.lsrk', '--release', '--lean', '--emit-abi', 'abi',
                '--static-lib', 'libhosted.a', log='native.log')
    sites = re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual', build)
    assert sites and int(sites[1]) + int(sites[3]) == int(sites[2])
    lean = dict(commands=commands[-2:], mode=verify['verification_mode'], ok=verify['ok'],
                approved=int(sites[1]), total=int(sites[2]), residual=int(sites[3]))
    assert verify['lean_certify_ok'] and verify['lean_approved_sites'] == lean['approved']
    assert verify['lean_total_sites'] == lean['total']
    print(lean, flush=True)
    if mode == 'k':
        return
    if mode == 'bench':
        from benchmark import bench
        bench(work, workspace, run)
        return
    version = run('rustc', '--version').strip()
    answers, trace, trace_command = original()
    native = integrated(trace)
    native['reference_trace_command'] = trace_command
    native['unique_tests_by_file'] = audit_cases()
    from witness import control
    from generate import generate
    native['skip_controls'] = control(work/'integrated/game', work, run)
    native['parser_comparisons'] = generate(work, workspace, run)
    mutations = survey(work)
    fixed = targeted(work)
    result = dict(rust=env['EXACT3_PIN'], compiler=env['K_PIN'], rustc=version, host=platform.platform(),
                  base=snapshot, rung1=lean, rung2=dict(parity=parity, vectors=answers, mutations=mutations,
                    targeted_command='./oracle/fault.sh --file $WORK/<case>/focused.lsrk', targeted=fixed),
                  rung3=native)
    report = work/'evidence.json'
    report.write_text(json.dumps(result, indent=2)+'\n')
    print('Evidence written to', report)


if __name__ == '__main__':
    main()
