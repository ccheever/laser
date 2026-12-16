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

def checks(code):
    # Use the same bodies with small budgets to force arena refusals.
    owner=code[code.index('owner TaSession:'):]
    def limited(src,name,budget):
        marker=name+'=arena_new(0)'
        assert src.count(marker)==1
        return src.replace(marker,name+f'=arena_new({budget})')
    small=limited(owner,'reply: Arena[u32]',4).replace('TaSession','TaShort')
    tiny=limited(limited(owner,'langs: Arena[u32]',4),'stacks: Arena[u32]',4).replace('TaSession','TaLimited')
    words=code[code.index('fn ta_words('):code.index('// Shape input words')]
    words=limited(words,'marks: Arena[u8]',1).replace('ta_words(','ta_limited_words(')
    # Only attach needs smaller destination arenas.
    tiny=tiny[:tiny.index('\tfn fill(')]+tiny[tiny.index('\tfn attach('):]
    return code+'\n'+small+'\n'+tiny+'\n'+words+'\n'+join('oracle/private')
