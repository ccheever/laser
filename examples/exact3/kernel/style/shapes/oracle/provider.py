import platform
from focus import focus

def providers(source):
    paths=['vendor/base/snapshot/006/libm/'+n for n in ['single','trig','power','cube','roots']]
    tie="platform_x86_64" if platform.machine().lower() in ("x86_64","amd64") else "platform"
    paths+=['vendor/color/'+n for n in ['syntax','common',tie]]
    paths+=['vendor/svg-parse/'+n for n in ['types','text','trig','affine','segments','arc','path']]
    text=source(paths)
    roots="SvgPoint svg_parse_d svg_find svg_store svg_simple base_m_f_powf"
    return focus(text+"\n// shape provider\n","\n// shape provider\n",roots)
