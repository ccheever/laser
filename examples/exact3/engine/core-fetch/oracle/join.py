from pathlib import Path
order=['vendor/base/006/'+x for x in ('fields','text','radix','ascii','number','pull','json')]+['vendor/num/'+x for x in ('records','decimal','digits','utf8','writer','text','js')]+['vendor/grants/'+x for x in ('types','sha256','text','local','vocabulary','codec','ucd','unicode','origin')]+['vendor/engine/core-http/json','types','url','bound','fields','listed','select','paged','link','request','library']
def module(name):
    unit=Path(name+'.lsrk').read_text()
    if name=='vendor/grants/origin':
        # Fetch uses the address codecs. Its own URL grammar has different
        # authority and scheme rules from the grants policy engine.
        import re
        codecs=['gr_ipv6_text','gr_ipv4_url','gr_puny_digit','gr_label_ascii',
                'gr_domain','gr_host_bytes','gr_puny_payload']
        return '\n'.join(re.search(r'(?m)^fn '+fn+r'\(.*(?:\n(?:\t.*)?)+',unit)[0] for fn in codecs)
    return unit

def joined():
    return '\n'.join('\n'.join(x for x in module(f).splitlines() if not x.startswith('from "'))+'\n' for f in order)
if __name__=='__main__':print(joined())

def diagnostic():
    files='types codec index store number parse json plan shapes decode encode declared native unicode diagnostic project tree transfer objects rows session layout slab writer boundary'
    base=Path('vendor/base/006')
    common=(base/'fields.lsrk').read_text()+(base/'number.lsrk').read_text().split('\n',1)[1]+(base/'text.lsrk').read_text().split('const BASE_PAIRS:',1)[0]
    unit=common.replace('@export_abi\n','').replace('pub fn ', 'fn ')+''.join(Path('vendor/js/value/'+f+'.lsrk').read_text() for f in files.split())+Path('failure.lsrk').read_text()
    # The linker sees every base symbol even if an ABI export is private.
    import re
    return re.sub(r'\bbase_', 'diag_base_', unit)
