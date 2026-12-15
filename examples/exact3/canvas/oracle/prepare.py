import sys,pathlib
s=pathlib.Path('canvas/tests/cases.rs').read_text()
pathlib.Path(sys.argv[1]).write_text(s[s.index('use exact_canvas'):s.index('/// The TypeScript recorder')].replace("list, CanvasGradient","CanvasGradient"))
import os
s=pathlib.Path('canvas/src/list.rs').read_text()
pathlib.Path(os.environ['BAD_CASES']).write_text('{'+s[s.index('let bad_cases:'):s.index('for (ops, seed_ids)')]+'bad_cases}')
import re
s=pathlib.Path('canvas/src/font.rs').read_text().split('#[cfg(test)]')[1]
args=re.findall(r'\b(?:s|parse)\(("(?:\\.|[^"\\])*")\)',s)
assert len(args)==16
pathlib.Path(os.environ['FONTS']).write_text('&['+','.join(args)+']')
s=pathlib.Path('canvas/src/path2d.rs').read_text().split('#[cfg(test)]')[-1]
paths=re.findall(r'"([ML][^"\n]+)"',s)
paths+=re.findall(r'new Path2D\("([^"]*)"\)',pathlib.Path('canvas/tests/cases.txt').read_text())
assert len(paths)>=18
pathlib.Path(os.environ['PATHS']).write_text('&['+','.join('"'+p+'"' for p in paths)+']')
