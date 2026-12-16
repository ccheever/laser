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

def native_owner():
    # Additional bounded-loan methods on the same K owner.
    return owner()+join('parts')

def page_checks(code):
    # Force each otherwise impractically large allocation failure using
    # exactly the production body and only a smaller arena byte budget.
    src=checks(code)
    owner=code[code.index('owner TaSession:'):]
    def body(a,b):
        return code[code.index(a):code.index(b,code.index(a))]
    def limit(s,field,budget):
        old=field+'=arena_new(0)'
        assert s.count(old)==1,old
        return s.replace(old,field+f'=arena_new({budget})')
    header=owner[:owner.index('\tfn fill(')]
    style=body('\tfn page_style(', '\tfn page_bind(')
    offsets=body('\tfn page_offsets(', '\tfn page_glyph(')
    attach=body('\tfn attach(', '\tfn cancel(')
    bind=body('\tfn page_bind(', '\tfn page_at(')
    candidate=body('\tfn page_candidate(', '\tfn page_valid(')
    small=header.replace('TaSession','TaPageLimit')+attach+bind+candidate+style+offsets
    for field,n in [('bytes',4),('stacks',4),('singles',4),('local',4)]:
        small=limit(small,field+': Arena[u32]',n)
    src+='\n'+limit(small,'map: Arena[u64]',8)
    src+='\n'+limit(header.replace('TaSession','TaSlots')+bind,'stacks: Arena[u32]',12)
    src+='\n'+header.replace('TaSession','TaThree')+limit(style,'local: Arena[u32]',12)
    src+='\n'+limit(body('fn ta_register(', 'fn ta_weight('),'stem: Arena[u8]',1).replace('fn ta_register(', 'fn ta_short_stem(')
    src+='\n'+limit(body('fn ta_resolve(', 'fn ta_lang('),'key: Arena[u8]',2).replace('fn ta_resolve(', 'fn ta_short_key(')
    return src+'\n'+join('oracle/pages')
