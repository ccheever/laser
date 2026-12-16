from group import join, production
imports=join(['vendor/base/'+m+'.lsrk' for m in ['fields','cursor','number','text']]+['shared.lsrk','frames/ranges.lsrk'])+'\n'+production('styles')+'\n'
