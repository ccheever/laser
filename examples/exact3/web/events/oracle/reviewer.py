"""Replay the independent reviewer's ten source faults against the current vectors."""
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

def reviewed(work, tests):
    result = {}
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        root = Path(tmp)
        for path in Path('.').glob('*.lsrk'):
            shutil.copyfile(path, root/path)
        suite = root/'suite'
        suite.write_text(tests)
        for index, (stem, before, after) in enumerate(FAULTS, 1):
            label = 'M'+str(index)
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
