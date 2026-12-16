"""New build units have separate joins to retain earlier test identities."""
import mutate

def build_cases(name):
    assert name in ('driver','handoff')
    units=['../types','vendor/base/fields','vendor/base/text','vendor/base/number',
           'vendor/base/radix','vendor/base/pull','vendor/base/ignore','vendor/base/json',
           'vendor/base/digest','cursor','hash','json','digest','value']
    if name=='handoff':
        units+=['codec','emit','typed','validate','runtime','descriptors','constants',
                'vocab','rust','generate']
    units[0]=mutate.Path(mutate.os.environ.get('PLAN_SHARED','..'))/'types'
    return mutate.join(*units,name,'oracle/'+name+'_test')

if __name__=='__main__':
    mutate.tests=build_cases
    mutate.main()
