"""Import the lead's constant evaluator once in the standalone library."""
def overrides(parent):
    from mutate import function
    return function((parent/'expressions/expr.lsrk').read_text(),'cl_expr_overrides')

def dependency(parent, join):
    from mutate import function
    tx=parent/'transforms'
    helpers=overrides(parent)
    for module,fn in [('native','in'),('native_typed','size'),('native_typed','equal'),('native_typed','match')]:
        helpers+='\n'+function((tx/(module+'.lsrk')).read_text(),'cl_tx_'+fn)

    modules=['vendor/plan/types']
    modules+=['vendor/num/'+p for p in ['records','decimal','lib','writer','utf8','digits','text','js']]
    modules+=['vendor/base/libm/remainder','tags/validation']
    modules+=['styles/'+p for p in ['fold_link','fold_budget','fold_math','fold_values','fold_scope','fold']]
    modules+=['transforms/tree','transforms/a11y_merge']
    return helpers+'\n'+join.library(extra=['number','table'])+'\n'+'\n'.join(
        join.joined(parent/(module+'.lsrk')).expandtabs(2) for module in modules)
