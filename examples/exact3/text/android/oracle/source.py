from pathlib import Path

def join(names):
    return '\n'.join(Path(p+'.lsrk').read_text() for p in names.split())+'\n'

def private(src):
    return src.replace('@export_abi\n','').replace('pub fn ','fn ')

def portable():
    return private(join('vendor/base/text'))+join('clusters codec')

def owner():
    deps=join('vendor/layout/shared vendor/layout/paragraph vendor/layout/shaper vendor/tables/trie vendor/tables/gen_grapheme vendor/tables/grapheme')
    return private(portable()+deps)+join('fonts cache grapheme shape session')
