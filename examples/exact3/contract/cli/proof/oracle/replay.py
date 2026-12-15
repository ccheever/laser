from pathlib import Path


def literal(s):
    data = b'' if s=='-' else bytes.fromhex(s)
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else '\\x%02x'%b for b in data)+'"'


common=Path('ranges.in').read_text()
strings=[Path('strings_test.in').read_text(),common]
terms=[Path('terms_test.in').read_text(),common]
for i,line in enumerate(Path('proofs.tsv').read_text().splitlines()):
    mode,*parts=line.split('\t')
    target=strings
    if mode=='t':
        target=terms
        root,*parts=parts
        fn='cli_term_case'
        args=['root: '+root]
        keys=['ns','es','ss','fs','data','term','zero','names']
    elif mode=='s':
        fn='cli_literal_case'
        keys=['s','expected']
        args=[]
    else:
        assert mode=='q'
        fn='cli_after_case'
        keys=['text','prefix','expected']
        args=[]
    args.extend(k+': '+literal(v) for k,v in zip(keys,parts,strict=True))
    target.append(f'pub fn test_cli_lean_{mode}{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {fn}('+', '.join(args)+')\n')
for name in ['strings','terms','zero']:
    Path(name+'_test.lsrk').write_text('\n'.join(strings if name=='strings' else terms))
