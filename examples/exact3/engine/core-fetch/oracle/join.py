from pathlib import Path
order=['vendor/base/002/'+x for x in ('text','number','json')]+['vendor/num/'+x for x in ('records','decimal','digits','utf8','writer','text','js')]+['types','url','bound','fields','listed','select','paged','link','request']
def joined():
    return '\n'.join('\n'.join(x for x in Path(f+'.lsrk').read_text().splitlines() if not x.startswith('from "'))+'\n' for f in order)
if __name__=='__main__':print(joined())
