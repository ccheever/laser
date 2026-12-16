import struct
def tests(oracle,literal):
    chunks=[]
    for line in (oracle/'code.tsv').read_text().splitlines():
        n,code,expected=line.split('\t')
        assert expected.startswith("=")
        expected=expected[1:]
        code,expected=bytes.fromhex(code),bytes.fromhex(expected)
        chunks.append(struct.pack('<III',int(n),len(code),len(expected)//4)+code+expected)
    s=(oracle/'reads.lsrk').read_text()
    for i in range(0,len(chunks),30):
        s+=f'\n@export_abi\npub fn test_cli_fp_code_{i}() -> bool:\n\treturn cli_fp_code_cases({literal(b"".join(chunks[i:i+30]))})\n'
    return s
