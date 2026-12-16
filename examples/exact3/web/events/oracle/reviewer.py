"""Replay the independent reviewers' source faults against the current vectors."""
from pathlib import Path
import os, re, shutil, subprocess, tempfile

FAULTS = [
    ('press_rows', 'if pass==1: break', 'if pass==7: break'),
    ('encoding', 'let close=c==62 and i>=2 and s.eq_at(i-2,b"--")', 'let close=false'),
    ('policy', 'value>65535', 'value>65536'),
    ('policy', 'field==5 and tag==0: return 180', 'field==5 and tag==0: return 181'),
    ('press_haptic', 'id==166', 'id==167'),
    ('press_rows', 'emitted>distinct', 'emitted>=distinct'),
    ('encoding', '(s[i+2]==168 or s[i+2]==169)', '(s[i+2]==168)'),
    ('policy', 'next-at!=10', 'next-at<10'),
    ('press_haptic', 'if local!=0: return 1\n\tif native: return 0',
                     'if native: return 0\n\tif local!=0: return 1'),
    ('policy', 'var size: u32=ordinal', 'var size: u32=ordinal+1')
]

# Round two also covers each audit-only template, including the five
# branches that were not individually mutated by the reviewer.
EVENT_FAULTS = [
    ('runtime', ';n._eventBefore=n./*control*/value', ';n._eventBefore=n.value'),
    ('arguments', 'b"e.target./*control*/value"', 'b"e.target.value"'),
    ('runtime', 'if routed and ordered:', 'if ordered:'),
    ('runtime', 'pointers or (menu and seen[9]!=0)', 'pointers or seen[9]!=0'),
    ('runtime', 'k<=8', 'k<8'),
    ('runtime', '(route_blur and not multi)', '(route_blur or not multi)'),
    ('event_view', 'nodes[site*8+7]>1', 'nodes[site*8+7]>=1'),
    ('event_view', 'h:, offset: 1)', 'h:, offset: 0)'),
    ('runtime', 'if multi or web_events_extended(', 'if web_events_extended('),
    ('runtime', 'if pan or seen[14]!=0:', 'if pan:'),
    ('arguments', 'b"e.target./*control*/checked"', 'b"e.target.checked"'),
    ('arguments', 'controlNumber(e.target./*control*/value', 'controlNumber(e.target.value'),
    ('arguments', "==='checkbox'?e.target./*control*/checked", "==='checkbox'?e.target.checked"),
    ('runtime', 's: b"/*control*/"', 's: b""'),
    ('runtime', 'n./*control*/value!==n.model', 'n.value!==n.model'),
]
FAULTS += EVENT_FAULTS

def reviewed(work, tests):
    result = {}
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        root = Path(tmp)
        for path in Path('.').glob('*.lsrk'):
            shutil.copyfile(path, root/path)
        suite = root/'suite'
        suite.write_text(tests)
        for index, (stem, before, after) in enumerate(FAULTS, 1):
            label = 'M'+str(index) if index<=10 else 'events.M'+str(index-10)
            path = Path(stem+'.lsrk')
            source = path.read_text()
            assert source.count(before)==1, label
            (root/path).write_text(source.replace(before, after))
            env = dict(os.environ, EVENT_ROOT=str(Path.cwd()), EVENT_TESTS=str(suite), EVENT_FILE=str(path))
            run = subprocess.run(['python3','-B',Path('oracle/mutate.py').resolve()], cwd=root,
                                 env=env, capture_output=True, text=True)
            (root/path).write_text(source)
            # A compile error, a timeout or a broken runner is never a rejection.
            failure = re.search(r'AssertionError[^\n]*?: (laser_test_web_\w+)', run.stderr)
            if not run.returncode or not failure:
                raise RuntimeError(label+' did not fail a replay assertion '+run.stderr[-1500:])
            result[label] = dict(file=str(path), rejected_by=failure[1])
            print(label, result[label], flush=True)
    return result
