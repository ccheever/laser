import os,pathlib
d=pathlib.Path(os.environ['D'])/'cases'
r=pathlib.Path(os.environ['R'])/'markdown'
d.mkdir(exist_ok=True)
for file in (r/'tests').rglob('*.rs'):
    out=d/file.relative_to(r/'tests')
    out.parent.mkdir(exist_ok=True)
    text=file.read_text().replace('exact_markdown::','crate::').replace('Atoms::parse(', 'crate::parse(')
    if out.name=='markdown.rs':
        text=text.replace('use crate::*;', 'use exact_markdown::*;')
        text+='\n'+pathlib.Path('oracle/capture.rs').read_text()+'\n'+pathlib.Path('oracle/small.rs').read_text()
        text+='\nmod atom_tests {\n'+(r/'src/atoms_tests.rs').read_text().replace('Atoms::parse(', 'crate::parse(')+'\n}\n'
        text+='\nmod reply_tests {\n'+(r/'src/reply.rs').read_text().split('mod tests {')[1].replace('../tests/replies.tsv',str(r/'tests/replies.tsv'))
        text+='\nmod segment_test {\n'+(r/'src/segment.rs').read_text().split('mod tests {')[1]
    out.write_text(text.replace('crate::crate::','crate::'))
