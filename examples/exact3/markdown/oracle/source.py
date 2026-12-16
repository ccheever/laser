from pathlib import Path

files=['vendor/base/text','offsets','video','unicode','base','block','dest','inline','url','segment','style','json','atoms','pieces','reply','wire','values','edit','newline','selection','stream','entry','oracle/replay']
def joined():
    return '\n'.join(Path(x+'.lsrk').read_text() for x in files+['fields'])
