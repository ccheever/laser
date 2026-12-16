"""One portable input family per audited file. Keep changes local to its sweep."""
from pathlib import Path

files=('offsets','paint','forest','pixel')

def tests(name):
    return (Path('oracle/audit')/(name+'.lsrk')).read_text()

def all_tests():
    return '\n'.join(map(tests,files))
