"""Generate successful-result controls from the actual binding signatures."""
import re

def structs(abi):
    return {name:re.findall(r'pub (\w+): (\w+),',body)
            for name,body in re.findall(r'pub struct (\w+) \{([^}]+)\}',abi)}

def flip(api,binding,records):
    # Change values after from_status, without changing the ABI result status.
    # Mutate only typed fields, never object layout, pointers or padding.
    def alter(name,ty):
        if ty=='bool':return f'{name}=!{name};'
        if ty in ('f32','f64'):return f'{name}=if {name}==1.0 {{0.0}} else {{1.0}};'
        if ty in records:
            return ''.join(alter(name+'.'+field,kind) for field,kind in records[ty])
        assert ty in ('i32','u32','u64','i64','u8'),ty
        return f'{name}^=1;'
    # For multiplexers, poison the payload only. A changed status alone would
    # allow an adapter which checks the status but discards the answer.
    specific={
        'pc_initial_velocity':'out_ret=if out_ret==2 {0} else {2};',
        'pc_owed_space':'out_ret=if out_ret==0 {1} else {0};',
        'pc_math':'''if op==0 {out_ret=7;} else {
            for x in dst.iter_mut() {*x^=if op==8 {1} else {0x3f800000};}
        }''',
        'pc_lanes':'''for x in dst.iter_mut() {*x=!*x;}''',
        'pc_settings':'''if op>=23 {out_ret=10;} else {dst[0]^=1;}''',
        'pc_request_finish':'out_ret.lo.x=-out_ret.lo.x;',
        'pc_row_decode':'if let Some(x)=fields.first_mut(){*x^=1;}',
        'pc_row_encode':'if let Some(x)=dst.first_mut(){*x^=1;}',
    }
    if api in ('pc_batch_scratch','pc_batch_storage','pc_projection_words','pc_request_space'):
        return 'out_ret=out_ret.saturating_sub(1);'
    if api in ('pc_end_begin','pc_end_step'):
        return 'out_ret.action=0; out_ret.work=987654;'
    if api in ('pc_turn_begin','pc_turn_step'):
        return 'out_ret.action=0; out_ret.result=-1.0;'
    if api in ('pc_input_request','pc_resource_request','pc_clamp_speed','pc_at_gap','pc_respond'):
        return 'out_ret=255;'
    if api in specific:return specific[api]
    result=re.search(r'-> Result<(\w+),',binding)[1]
    body=alter('out_ret',result)
    for arg,typ in re.findall(r'(\w+): &mut (\[?\w+\]?)',binding.split(' -> ')[0]):
        if typ.startswith('['):
            body+='if let Some(x)='+arg+'.first_mut(){'+alter('(*x)',typ[1:-1])+'}'
        else:body+=alter('(*'+arg+')',typ)
    return body
