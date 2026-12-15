from pathlib import Path

modules=['wake','registry','digest','snapshot','bounds','window','effects']
vendors=['vendor/base/text','vendor/base/checksum']
route=['geometry','values','codec','vendor/location/store','vendor/location/url',
       'location','table','index','chain','router','project','runner','api']

def join(parts):
    return '\n'.join(Path(name+'.lsrk').read_text() for name in parts)

def implementation():
    return join(vendors+['../types']+modules)

def routing():
    # Use the same private UTF-8 subset as the route group's scratch join.
    text=Path('vendor/base/text.lsrk').read_text()
    scalar=text[text.index('pub fn base_scalar('):text.index('// Case data')]
    joined=scalar.replace('@export_abi','').replace('pub fn ','fn ').expandtabs(2)+join(['vendor/route/'+p for p in route])
    # 378c10b8 rejects an invariant after indexing in a loop condition.
    import re
    return re.sub(r'while (.*h\[5\]==0):\n    invariant ([^\n]+)',
                  lambda m: 'while true:\n    invariant '+m[2]+
                  '\n    if not ('+m[1]+'): break',joined)
