"""Select the public author grammar decisions in calc's stock oracle."""
from pathlib import Path

def cases():
    text=''
    for i,line in enumerate(Path('calc/oracle/vectors.txt').read_text().splitlines()):
        data=bytes.fromhex(line.split()[1])
        if data[:4]!=b'\x09\0\0\0':
            continue
        # The decisions and the typed dimension precede the input.
        # The group's own replay also checks the wire bytes after it.
        n=int.from_bytes(data[4:8],'little')
        arg=''.join('\\x%02x'%b for b in data[:76+n])
        text+=f'\n@export_abi\npub fn test_calc_stock_{i}() -> bool:\n\tfacets fuel\n\treturn ks_cp_stock(b"{arg}")\n'
    assert text
    return text

if __name__=='__main__':
    path=Path('shared/oracle/calculation_tests.lsrk')
    text=path.read_text().partition('\n// Stock public grammar\n')[0]
    path.write_text(text.rstrip()+'\n\n// Stock public grammar\n'+cases())
