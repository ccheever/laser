import sys,pathlib
s=pathlib.Path('canvas/tests/cases.rs').read_text()
pathlib.Path(sys.argv[1]).write_text(s[s.index('use exact_canvas'):s.index('/// The TypeScript recorder')].replace("list, CanvasGradient","CanvasGradient"))
import os
s=pathlib.Path('canvas/src/list.rs').read_text()
pathlib.Path(os.environ['BAD_CASES']).write_text('{'+s[s.index('let bad_cases:'):s.index('for (ops, seed_ids)')]+'bad_cases}')
