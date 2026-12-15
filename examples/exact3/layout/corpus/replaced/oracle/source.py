from overlay import *
def read(n):return Path('replaced/oracle',n+'.rs').read_text()
modules,support=vectors('replaced',plan,trees,custom)
support+='\n'+read('controls')
