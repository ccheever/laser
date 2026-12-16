"""Run only the samples whose recorded inputs have changed."""
from build import *
import mutate, sample, stamps

def main(names):
    stage()
    files=['measure']+[p.stem for p in sorted((root/'lib').glob('*.lsrk'))]
    if set(names)-set(files):raise ValueError(names)
    native=False
    for name in names or files:
        try:
            stamps.validated(name)
        except (AssertionError,KeyError):
            start=stamps.fingerprint(name)
            if name in ('fonts','flow','callback','bucket'):
                if not native:
                    owners()
                    mutate.owner_test()
                    native=True
                mutate.sweep(name)
            else:sample.sweep(name)
            assert start==stamps.fingerprint(name),f'{name} changed during its sweep'
        else:print('retained',name,flush=True)

if __name__=='__main__':main(sys.argv[1:])
