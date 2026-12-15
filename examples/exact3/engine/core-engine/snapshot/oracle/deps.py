from pathlib import Path


def dep(part):
    def read(name):
        return Path('vendor/'+name+'.lsrk').read_text()
    if part=='helpers':
        text=read('base/004/text').split('// Low word is')[1].split('// Case data')[0]
        quote=read('base/004/json')
        return ('// Low word is'+text+quote[quote.index('const BASE_JSON_HEX'):quote.index('// Decode one')]+
                quote[quote.index('fn base_escape'):quote.index('fn base_bad')]+
                ''.join(read('num/'+name)+'\n' for name in 'records decimal writer lib digits text utf8'.split()))
    if part=="viewport":
        text=read("base/004/text").split("// Low word is")[1].split("// Case data")[0]
        lib=read('analysis/lib')
        return ('// Low word is'+text+read('plan/types')+read('plan/reader')+
                read('analysis/common')+read('analysis/plan').split('fn pa_code(')[0]+
                lib[lib.index('fn pa_named('):lib.index('fn pa_placeholder(')]+
                read('analysis/viewport').split('fn pa_finite')[0])
    if part=='code':
        wire=read('eval/wire')
        return ('\n'.join(l for l in read('eval/strings').splitlines() if l.startswith(('const CE_BAD:', 'const CE_SPACE:')))+'\n'+
                '\n'.join(l for l in wire.splitlines() if l.startswith(('const CE_WIDTH:', 'const CE_ARITY:')))+'\n'+
                wire[wire.index('pub fn ce_roster'):wire.index('fn ce_named')])
    return ''
