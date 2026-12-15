"""Join with the parent library once. --body emits only this group."""
from pathlib import Path
import subprocess, sys
root = Path(__file__).resolve().parents[1]
parts = ['native']

def body():
    return '\n'.join((root / (p+'.lsrk')).read_text() for p in parts)

def joined():
    return subprocess.check_output([sys.executable,'-B',root.parent/'oracle/join.py'],text=True)+'\n'+body()

if __name__ == '__main__':
    print(body() if sys.argv[1:]==['--body'] else joined())
