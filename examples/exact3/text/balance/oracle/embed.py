from pathlib import Path
import sys
data=Path('vectors.bin').read_bytes()
Path('vectors.lsrk').write_text('const '+sys.argv[1]+'_VECTORS: Slice[u8]=b"'+''.join('\\x%02x'%b for b in data)+'"\n')
