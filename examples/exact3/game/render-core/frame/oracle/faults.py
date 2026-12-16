"""Inject incorrect successful replies into each generated frame binding."""
import bypass

def inject(exports,binding):
    text=binding.read_text()
    fields={'RcDraw':'flags','RcStamp':'settled','RcProgress':'status','RcTotals':'draws'}
    for name in sorted(exports):
        signature=text.split('pub fn '+name+'(',1)[1].splitlines()[0]
        ty=signature.split('Result<',1)[1].split(',')[0]
        if name=='rc_report_bone':
            # Swapping the two joints preserves the bounding box. Return
            # the missing-joint response in place of a valid slot.
            code='out_ret=if out_ret==1<<32 {0} else {1<<32};'
        elif ty=='RcPlaced':
            # Tint is often overwritten by the producer before publication.
            code='out_ret.depth^=1<<23;'
        elif ty=='bool':
            code='out_ret=!out_ret;'
        elif ty in ('u32','u64'):
            code='out_ret^=1;'
        else:
            code='out_ret.'+fields[ty]+'^=1;'
        bypass.replacements[name]=code
