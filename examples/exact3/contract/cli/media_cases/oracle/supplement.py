"""Submit the remaining paragraph cases after the stock layout failure."""
def probe(src,names):
    begin=src.index('    for (value, says) in [',src.index('fn text_box_trims_a_paragraph'))
    end=src.index('\n}',begin)
    names.append('probe_text_box')
    return src+'\nfn probe_text_box(){\n'+src[begin:end]+'\n}\n'
