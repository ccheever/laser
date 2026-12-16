def tests(oracle,literal):
    body=(oracle/'extra.lsrk').read_text()
    def string(x):return literal(bytes.fromhex(x))
    cases=[]
    for line in (oracle/'extra.tsv').read_text().splitlines():
        kind,*xs=line.split('\t')
        if kind=='diag':
            b,x,y,col,file,shown,message,located=xs
            present=file!='-'
            if not present:file=b'd.forma'.hex()
            cases.append(f'cli_fp_diag_case(b: {string(b)},line: {x},expected: {y},col: {col},file: {string(file)},present: {str(present).lower()},shown: {string(shown)},message: {string(message)},located: {string(located)})')
        elif kind=='shown':
            b,x,y=map(string,xs)
            cases.append(f'cli_fp_shown_case(data: {b},message: {x},expected: {y})')
        elif kind=='hide':
            x,y=xs
            cases.append(f'cli_hide({string(x)})=={y}')
        elif kind=='alias':
            b,y=xs
            expected=bytes(int(i) for i in y.split(',') if i)
            cases.append(f'cli_fp_alias_case(b: {string(b)},expected: {literal(expected)})')
        else: raise ValueError(kind)
    for i in range(0,len(cases),8):
        body+=f'\n@export_abi\npub fn test_cli_fp_extra_{i}() -> bool:\n'
        for x in cases[i:i+8]:body+=f'\tif not ({x}): return false\n'
        body+='\treturn true\n'
    return body
