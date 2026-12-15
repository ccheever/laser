"""Replay the two concurrency fixtures with deterministic worker completions."""
from replay import spans

def queues():
    for groups in (4,32):
        for jobs in (6,7):
            rows=[f'group-{g}' for g in range(groups) for _ in range(2)]
            setup,args=spans(rows)
            args=args.replace('data:','names:')
            n=min(groups,jobs)
            checks=setup+[
                f'var state: FixedArray[u32,{5*len(rows)+2}]=fixed_new()',
                f'let workers=at_catalogue_schedule(jobs: {jobs},{args},edit state: state.as_mut_slice())',
                f'if workers!={n}: return false','var peak: u64=0',
                'for i in 0..<workers:',
                f'\tpeak+=at_catalogue_share(jobs: {jobs},workers:,worker: i)',
                f'if peak!={jobs}: return false',
                f'for g in 0..<{groups}:',
                '\tlet worker=g%workers',
                '\tif at_catalogue_next(worker:,failed: false,edit state: state.as_mut_slice())!=g*2+1: return false',
                '\tif at_catalogue_next(worker:,failed: false,edit state: state.as_mut_slice())!=g*2+2: return false',
                'for i in 0..<workers:',
                '\tif at_catalogue_next(worker: i,failed: false,edit state: state.as_mut_slice())!=0: return false',
                'return true']
            yield f'pub fn test_ci_schedule_{groups}_{jobs}() -> bool:\n\tfacets fuel\n\t'+'\n\t'.join(checks)+'\n'
