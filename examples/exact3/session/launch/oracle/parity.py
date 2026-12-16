"""Challenge the same comparison used to determine the all-mode exit status."""
from copy import deepcopy


def refusals(compare, stock, linked):
    rejected=[]
    for change in ('different_failure','missing_run','build_error','missing_case'):
        bad=deepcopy(linked)
        result=bad['exact-session']
        if change=='different_failure':
            # Keep the failure count fixed whenever the pin has failures.
            result['cases_failed'][:1]=['different_test']
        if change=='missing_run':
            result['passed']=0
        if change=='build_error':
            result['output']='could not compile exact-session'
        if change=='missing_case':
            row=next(iter(bad['assignment'].values()))
            row['exact-session']['missing']=['missing_test']
        assert not compare(stock,bad),change
        rejected.append(change)
    return rejected
