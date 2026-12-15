import re

def extract(cli,work):
    tests=(cli/'tests/incremental_session.rs').read_text()
    design=(cli/'tests/it/forma_retention_reuse.rs').read_text()
    literals=re.findall(r'r#".*?"#|"(?:[^"\\\n]|\\.)*"',tests)
    selected={"OVERLAY_A":"overlay-A","OVERLAY_B":"overlay-B","LABEL":"extracted",
              "BROKEN":"fn tag(s: string):","DATA_APP":"#112233","TAG":"= `[${s}]`",
              "DATA_A":"alpha","DATA_B":"gamma"}
    lines=[next(l for l in design.splitlines() if l.startswith('const PIN:'))]
    for name,key in selected.items():
        literal=next(s for s in literals if key in s)
        lines.append(f'const {name}: &str = {literal};')
    (work/'fixtures.rs').write_text('\n'.join(lines)+'\n')
