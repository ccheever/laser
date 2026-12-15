"""Build the Pilot test driver once or evaluate a kmutate copy."""
import json
import os
from pathlib import Path
import subprocess
import sys
from join import production
import edges
from replay import replay

here = Path(__file__).resolve().parent
group = here.parent
target = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'pilot'
driver = target / 'history-pilot'


def build():
    report = subprocess.check_output(['cargo', 'build', '--offline', '--locked', '--release',
                                      '--message-format=json', '-p', 'laser-pilot'],
                                     cwd=group.parents[4], text=True,
                                     env=dict(os.environ, CARGO_TARGET_DIR=str(target)))
    flags = []
    for line in report.splitlines():
        obj = json.loads(line)
        if obj['reason'] == 'compiler-artifact':
            for path in obj['filenames']:
                if path.endswith('.rlib'):
                    flags.extend(['--extern', obj['target']['name'] + '=' + path,
                                  '-Ldependency=' + str(Path(path).parent)])
    subprocess.run(['rustc', '--edition=2021', here / 'pilot.rs', '-o', driver, *flags], check=True)


if __name__ == '__main__':
    if sys.argv[1:] == ['build']:
        build()
    else:
        core = Path(os.environ['HISTORY_CORE'])
        extra = edges.replay((here / 'edges.txt').read_text())
        tests = production(core, group, extra) + replay((here / 'vectors.txt').read_text())
        sys.exit(subprocess.run([driver], text=True, input=tests).returncode)
