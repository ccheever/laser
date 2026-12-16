import subprocess,os,json
from pathlib import Path
from test_report import complete
src=Path(os.environ['TMPDIR'])/'tag_mut.lsrk'
s=Path('tag.lsrk').read_text()
for i,line in enumerate(Path('oracle/tags.tsv').read_text().splitlines()):
    tag,want=line.split('\t')
    data=''.join('\\x%02x'%c for c in tag.encode())
    s+=f'\npub fn test_web_tag_{i}() -> bool:\n\treturn web_valid_custom_element_tag(b"{data}")=={want}\n'
src.write_text(s)
report=json.loads(subprocess.check_output([os.environ['LASER'],'test',src,'--json']))
complete(report,src)
assert report['ok']
