from pathlib import Path
tests = [Path("migration.lsrk").read_text()]
for i,line in enumerate(Path("ids").read_text().splitlines()):
    s,a,b = line.split('\t')
    tests.append(f'''fn test_cs_mg_id_{i}() -> bool:
  return cs_is_retired(b"{s}")=={a} and cs_is_slate_legacy(b"{s}")=={b}
''')
Path('replay.lsrk').write_text('\n'.join(tests))
