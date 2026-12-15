from pathlib import Path
from struct import pack

def fixtures(literal):
    data=bytearray()
    for line in Path('oracle/fixtures.tsv').read_text().splitlines():
        op,flags,*fields=line.split('\t')
        args=list(map(bytes.fromhex,fields))
        data+=pack('<6I',int(op),int(flags),*map(len,args))+b''.join(args)
    return Path('oracle/replay.lsrk').read_text()+'\npub fn test_web_images_fixtures() -> u32:\n\treturn web_images_replay('+literal(data)+')\n'
