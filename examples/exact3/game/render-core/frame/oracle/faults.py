"""Inject incorrect successful replies into each generated frame binding."""
import re
import bypass

def inject(exports,binding):
    text=binding.read_text()
    fields={'RcDraw':'flags','RcStamp':'settled','RcPlaced':'tint','RcProgress':'status','RcTotals':'draws'}
    for name in sorted(exports):
        signature=text.split('pub fn '+name+'(',1)[1].splitlines()[0]
        ty=signature.split('Result<',1)[1].split(',')[0]
        if ty=='bool':
            code='out_ret=!out_ret;'
        elif ty in ('u32','u64'):
            code='out_ret^=1;'
        else:
            code='out_ret.'+fields[ty]+'^=1;'
        bypass.replacements[name]=code
