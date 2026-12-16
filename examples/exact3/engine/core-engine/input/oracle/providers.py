import os,re
from pathlib import Path as P

def select(body,name):
    return re.search(r'(?m)^(?:pub )?(?:fn|const|record) '+name+r'\b[^\n]*\n(?:\t[^\n]*\n)*',body)[0]

def native():
    root=P(os.environ.get('CE_HOME','..'))/'native'
    code=''
    for file,names in [
        ('vendor/location/store','loc_lower loc_alpha loc_digit'),
        ('vendor/location/url','loc_escape_byte loc_nibble'),
        ('vendor/schema/types','ScSpan'),
        ('vendor/schema/common','sc_utf8 sc_delim sc_flag sc_lower sc_ci sc_space sc_ws_width sc_trim'),
        ('../fields/vendor/base/libm/integral','base_m_integral base_floor base_round'),
        ('../fields/controls','ce_fields_number ce_fields_bound ce_range_bounds_from_props ce_fields_clamp ce_sanitize_range_value'),
        ('packet','ce_native_valid ce_native_word'),
        ('navigation','ce_native_span'),
        ('transfer','ce_native_policy ce_native_encoded ce_native_rejected ce_native_local_drop')]:
        text=re.sub('(?m)^(  )+',lambda m:'\t'*(len(m[0])//2),(root/(file+'.lsrk')).read_text())
        for name in names.split():
            if name=='ce_native_local_drop': code+='@export_abi\n'
            code+=select(text,name)+'\n'
    return code

def scene():
    return select(P('vendor/scene/types.lsrk').read_text(),'SceneReorderDropPayload')+'\n'+P('vendor/scene/reorder_payload.lsrk').read_text().split('fn scene_parse_case')[0]
