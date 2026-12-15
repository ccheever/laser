"""Append this group after the lead's foundation build."""
from pathlib import Path
import sys
import runpy

root = Path(__file__).resolve().parents[1]
parts = ['params','text','rewrite','motion','var_tokens']

def body():
    return '\n'.join((root / (p+'.lsrk')).read_text() for p in parts)

def library():
    lead = runpy.run_path(str(root.parent/'oracle/join.py'))
    return lead['library']() + '\n' + body()

if __name__ == '__main__':
    print(body() if sys.argv[1:] == ['--body'] else library())
