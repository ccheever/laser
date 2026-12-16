"""Fast mutation entry points use the same committed vectors as full replay."""
from pathlib import Path

def focused(which,source,replay,test):
    rows=Path('oracle/vectors.txt').read_text().splitlines()
    if which=='view':
        src=source[source.index('pub fn base_scalar'):source.index('// A request owns')]
        src+=Path('vendor/engine/api/model.lsrk').read_text()
        src+=Path('presentation.lsrk').read_text()
        src+=replay([r for r in rows if r.startswith(('deadline ','route '))],False)
        test(src+Path('oracle/presentation.lsrk').read_text())
    elif which=='url':
        src=source[source.index('pub fn base_scalar'):source.index('// A request owns')]
        src+=Path('location.lsrk').read_text()
        tests=[]
        for row in rows:
            if row.startswith('scheme '):
                from replay import octets
                _,raw,want,_=row.split()
                tests.append(f'pub fn test_ao_url_{len(tests)}() -> bool:\n\treturn ao_scheme({octets(raw)})=={want}\n')
        test(src+replay([r for r in rows if r.startswith('read ')],False)+'\n'.join(tests))
    elif which=='clock':
        src=source[:source.index('record EoClocks')]+Path('clock.lsrk').read_text()
        src+=replay([r for r in rows if r.split()[0] in ('boot','wall','zone','bracket')],False)
        tests=Path('oracle/private.lsrk').read_text()
        test(src+tests[:tests.index('pub fn test_ao_product')]+tests[tests.index('pub fn test_ao_zero_span'):tests.index('pub fn test_ao_directory_completion')])
    elif which=='begin':
        src=source[source.index('pub fn base_scalar'):source.index('// A request owns')]
        test(src+Path('begin.lsrk').read_text()+replay([r for r in rows if r.startswith('path ')],False)+Path('oracle/begin.lsrk').read_text())
    elif which=='directory':
        src=Path('directory.lsrk').read_text()
        src+=replay([r for r in rows if r.startswith(('directory ','store '))],False)
        tests=Path('oracle/private.lsrk').read_text()
        test(src+tests[tests.index('pub fn test_ao_directory()'):tests.index('pub fn test_ao_message_atomic')]+tests[tests.index('pub fn test_ao_directory_completion'):])
    elif which=='collection':
        src=source[source.index('pub fn fh_partition_segment'):source.index('pub fn ao_product')]
        src=src.replace('from "apple_types.lsrk" import AppleRegistry\n','')
        src+=Path('collection.lsrk').read_text()
        src+=replay([r for r in rows if r.startswith(('partition ','admission '))],False)
        tests=Path('oracle/private.lsrk').read_text()
        test(src+tests[tests.index('pub fn test_ao_order'):tests.index('pub fn test_ao_attempt_misuse')])
    elif which=='diagnostic':
        src=source[:source.index('record EoClocks')]+source[source.index('pub fn base_scalar'):source.index('// A request owns')]
        for provider in ('base/fields','base/number'):
            for line in Path('vendor',provider+'.lsrk').read_text().splitlines():
                if line.startswith('from '): continue
                n=len(line)-len(line.lstrip(' '))
                src+='\t'*(n//2)+line[n:]+'\n'
        import providers
        src+=providers.take('store/collection-api/messages','CA_UNICODE ca_escape_debug')+'\n'
        src+=Path('diagnostic.lsrk').read_text()
        test(src+replay([r for r in rows if r.startswith('diagnostic ')],False)+Path('oracle/diagnostic.lsrk').read_text())
    elif which=='attempt':
        src=source[source.index('pub fn base_scalar'):source.index('// A request owns')]
        src+=Path('attempt.lsrk').read_text()
        src+=replay([r for r in rows if r.startswith(('attempt ','retry ','message ','remaining '))],False)
        tests=Path('oracle/private.lsrk').read_text()
        src+=tests[tests.index('pub fn test_ao_attempt_misuse'):tests.index('pub fn test_ao_directory()')]
        src+=tests[tests.index('pub fn test_ao_message_atomic'):tests.index('pub fn test_ao_zero_span')]
        test(src+Path('oracle/attempt.lsrk').read_text())
    elif which=='lib':
        src=source[:source.index('// The installation partition')]
        src+=replay([r for r in rows if r.startswith(('registry ','binding ','start '))],False)
        tests=Path('oracle/private.lsrk').read_text()
        test(src+tests[tests.index('pub fn test_ao_product'):tests.index('pub fn test_ao_order')])
