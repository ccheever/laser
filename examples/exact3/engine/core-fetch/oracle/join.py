from pathlib import Path
order=['vendor/base/005/'+x for x in ('fields','text','radix','ascii','number','pull','json')]+['vendor/num/'+x for x in ('records','decimal','digits','utf8','writer','text','js')]+['vendor/grants/'+x for x in ('types','sha256','text','local','vocabulary','codec','ucd','unicode','origin')]+['vendor/engine/core-http/json','types','url','bound','fields','listed','select','paged','link','request']
def joined():
    return '\n'.join('\n'.join(x for x in Path(f+'.lsrk').read_text().splitlines() if not x.startswith('from "'))+'\n' for f in order)
if __name__=='__main__':print(joined())

def diagnostic():
    files='types codec index decimal store number parse json plan decode encode declared native unicode diagnostic project'
    return ''.join(Path('vendor/js/value/'+f+'.lsrk').read_text() for f in files.split())+Path('failure.lsrk').read_text()
