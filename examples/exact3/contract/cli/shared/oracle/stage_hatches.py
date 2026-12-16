"""Supply the word predicate and platform lookup from the owning crates."""
import re

def stage_hatches(cli, work):
    vendor=cli/'vendor'
    lower=(vendor/'contract/lower/vocabulary/dataset.lsrk').read_text()
    function=lower[lower.index('pub fn cl_dataset_is_word('):lower.index('const CL_DATASET_HOST_WORDS')]
    (work/'hatch_words.lsrk').write_text(function)
    data=(vendor/'plan/types.lsrk').read_text()+'\n'+(vendor/'plan/semantics/sources.lsrk').read_text()
    bodies=[]
    for name in ['PLAN_NONE','plan_semantics_words','plan_hatch_platform_bit']:
        body,=re.findall(r'^(?:const |(?:pub )?fn )'+name+r'\b.*(?:\n\t.*)*',data,re.M)
        bodies.append(body)
    (work/'hatch_bits.lsrk').write_text('\n\n'.join(bodies)+'\n')
