from pathlib import Path
src = Path(__file__).resolve().parents[1]
parts = ['limit']
def library():
    return '\n'.join((src/(name+'.lsrk')).read_text() for name in parts)
if __name__ == '__main__':
    print(library())
