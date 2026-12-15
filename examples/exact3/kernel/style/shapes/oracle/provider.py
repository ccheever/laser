from focus import focus

def providers(source):
    paths=['vendor/base/snapshot/006/libm/'+n for n in ['single','trig','power','cube','roots']]
    paths+=['vendor/color/'+n for n in ['syntax','common','platform']]
    paths+=['vendor/svg-parse/'+n for n in ['types','text','trig','affine','segments','arc','path']]
    text=source(paths)
    roots="SvgPoint svg_parse_d svg_find svg_store svg_simple base_m_f_powf"
    return focus(text+"\n// shape provider\n","\n// shape provider\n",roots)
