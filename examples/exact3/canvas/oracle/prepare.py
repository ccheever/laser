import sys,pathlib
s=pathlib.Path('canvas/tests/cases.rs').read_text()
pathlib.Path(sys.argv[1]).write_text(s[s.index('use exact_canvas'):s.index('/// The TypeScript recorder')].replace("list, CanvasGradient","CanvasGradient"))
