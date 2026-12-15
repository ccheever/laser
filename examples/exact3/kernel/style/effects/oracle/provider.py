from focus import focus

def providers(source):
    # The root schema reader already contributes the prefixes.
    path='vendor/kernel/schema/'
    base='vendor/base/snapshot/006/'
    text=source([base+'fields',base+'number'])
    for file,first in [('common','fn sc_finite'),('numbers','fn sc_float')]:
        unit=source([path+file])
        text+=unit[unit.index(first):]
    text+=source([path+'rotation'])
    mark='\n// rotation dependencies\n'
    return focus(text+mark,mark,'sc_rotation')
