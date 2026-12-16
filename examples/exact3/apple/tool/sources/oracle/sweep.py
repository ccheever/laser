"""Mutate one unit against only its committed vectors and actual providers."""
from pathlib import Path
import os
import fast

def sweep(folder,env,pin,unit,preamble,tests):
    assert pin==env['K_PIN']
    return fast.run(folder.parent,env,Path(unit+'.lsrk'),tests,preamble)

def survey(folder,env,pin,unit):
    import replay
    kinds={'images':'paths emit edges select plan','scene_headers':'scene','assets':'asset',
           'api':'api','vectors':'recipe swift','writer':'swift recipe','recipes':'recipe'}
    rows=[x for x in open('oracle/vectors.txt') if x.split()[0] in kinds[unit].split()]
    provs={'images':['../selection/properties.lsrk'],'scene_headers':[],'assets':[],
           'api':['vendor/base/text.lsrk','writer.lsrk'],
           'recipes':['../catalogue_inputs/recipe.lsrk','writer.lsrk'],
           'vectors':['vendor/base/text.lsrk','writer.lsrk'],
           'writer':['vendor/base/text.lsrk','../catalogue_inputs/recipe.lsrk','recipes.lsrk','vectors.lsrk']}
    sources='\n'.join(Path(p).read_text() for p in provs[unit])
    tests='\n'.join(replay.tests(rows))
    if unit=='assets': tests+='\n'+Path('oracle/edge.lsrk').read_text()
    return sweep(folder,env,pin,unit,'\n'+sources+'\n',tests)

if __name__=='__main__':
    import check,sys
    for unit in sys.argv[1:]:
        print(survey(check.folder,check.native,os.environ['K_PIN'],unit),flush=True)
