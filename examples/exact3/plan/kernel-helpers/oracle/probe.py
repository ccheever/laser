"""Small three-arm builds for one kmutate fault at a time."""
from mutations import reachable
import sys
from pathlib import Path
import subprocess,os

# check.py reads its work directory from TMPDIR; the probe writes only here.
os.environ.setdefault('TMPDIR',str(Path.cwd()))

from check import library, replay, laser
tags={
    'activation':'scan events', 'bridge':'pins pairs icon tuples mode_limit', 'capabilities':'cap display unknown beyond',
    'debug':'shape', 'decorations':'faces decode encode styles map_error value', 'design':'older batch notice snapshot parse json digest shape tokens',
    'fonts':'members intern stack binding truncate', 'head':'head inactive tabs field covered', 'keyframes':'frames',
    'layout':'structure', 'lib':'panel', 'paint':'paint syntax handle', 'props':'prop',
    'roles':'color role paint handle profile', 'schema':'scan binding panel', 'structure':'structure',
    'styles':'mode mode_limit style unset', 'theme':'theme edits paint role', 'uses':'grant scan units',
    'wake':'wake', 'writer':'decode encode json paint value', 'types':'head panel scan',
}
parts=tags[Path(sys.argv[1]).stem].split()
rows=[s.split('\t') for f in Path('oracle').rglob('vectors.tsv') for s in f.read_text().splitlines() if s.split('\t')[0] in parts]
assert rows
program=reachable(library()+"\n"+Path("oracle/frame_check.lsrk").read_text(),replay(rows)+'\n'+Path('oracle/private.lsrk').read_text()+('\n'+Path('oracle/audit/private.lsrk').read_text() if 'paint' in parts or 'types' in sys.argv[1] else ''))
Path('probe.lsrk').write_text(program)
sys.exit(subprocess.run([laser,'test','probe.lsrk']).returncode)
