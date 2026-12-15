"""Join only the borrowed plan readers, codecs and constants we use."""
from pathlib import Path
import re
root = Path(__file__).resolve().parent
def read(name):
    return (root/(name+'.lsrk')).read_text()
def select(name, names, source='analysis'):
    text = read('vendor/'+source+'/'+name)
    for n in names.split():
        m = re.search(r'^(?:record |(?:pub )?fn |const )'+n+r'\b.*(?:\n\t.*)*', text, re.M)
        assert m,n
        print(m[0],end='\n\n')
print('from "text.lsrk" import base_validate, base_scalar, base_whitespace')
print('from "view_index.lsrk" import CliBakeEntry, cli_index_reset, cli_index_insert, cli_index_lookup')
select('types','PlanBytes')
select('common','PA_FULL pa_eq pa_find pa_item')
select('plan','PA_WIDTH pa_count pa_row pa_str')
select('lib','PA_MIDI_SOURCE PA_MIDI_FIELDS PA_MIDI_PORT_FIELDS PA_MIDI_SENT_FIELDS')
select('layout','PLAN_CODE_LAYOUT')
select('decode','plan_code_width')
select('types','PLAN_NONE PLAN_INLINE_CAP PlanValue PlanPage PlanCode')
select('common','pa_flag pa_byte pa_word pa_long pa_add pa_text pa_string pa_bool pa_number pa_pick pa_cut')
select('lib','PA_TRANSPORT_SOURCE PA_TRANSPORT_FIELDS pa_named pa_default')
select('plan','pa_code pa_resolve')
select('surface_record','PA_SURFACE_SOURCE pa_surface_name')
select('scalar','plan_values_bad plan_value_tag plan_value_number plan_value_bool plan_value_as_number plan_values_inline plan_values_byte plan_values_len')
select('values_page','PLAN_PAGE_SOURCE PLAN_PAGE_FIELDS PLAN_PAGE_NAVIGATION_TYPES PLAN_PAGE_GPU_TIERS plan_page_from_bits plan_values_word plan_page_gpu_tier plan_page_navigation_type plan_page_visibility_state plan_values_equal_at plan_values_field_index plan_page_field plan_values_answer')
select('page','pa_page_field')
select('viewport','PA_VIEWPORT_SOURCE PA_VIEWPORT_FIELDS PA_CONTRAST PA_POINTER PA_HOVER PA_DISPLAY PA_POSTURE PA_SHIFTS PA_MASKS pa_preferences pa_keyword pa_field')
print(read('vendor/analysis/canvas_performance'))
select('unit_types','LuResult')
select('units','LU_FIT_ALLOWANCE LU_FLOOR LU_CEIL LU_NEAREST LU_INVALID_MODE LU_NAN_INPUT LU_MAX LU_MIN LU_SATURATED lu_pixels lu_quantize lu_saturating')
select('number_types','NumPoints')
select('numbers','num_roundtrip_basis_points')
select('common','SC_NONE sc_flag sc_finite','mono')
select('types','ScTextMetrics ScEdges ScTrimmed','mono')
select('enums','sc_over sc_under','mono')
select('text','sc_ascent sc_nonnegative sc_trimmed','mono')
select('utf8','num_utf8','mono')
print(read('vendor/mono/mono').replace('@export_abi\n',''))
for name in (root/'order').read_text().split():
    print(read(name))
