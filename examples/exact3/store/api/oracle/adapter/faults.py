"""Wrap emitted K functions in the audit archive only. Change one logical reply."""
import re

# Never change the ABI transport status. The adapter asserts it unconditionally.
# For operations with no failure return, perturb the observable output instead.
REPLIES = {
    'sapi_check': '*out_ret = 2;',
    'sapi_default_durable': '*out_ret = !*out_ret;',
    'sapi_plan': '*out_ret = 3;',
    'sapi_add': '*out_ret = 3;',
    'sapi_offsets': '*out_ret = false;',
    'sapi_bounds': '*out_ret = *out_ret ? 0 : 2;',
    'sapi_empty': '*out_ret = 2;',
    'sapi_format': '*out_ret = 0;',
    'gdur_valid_name': '*out_ret = 1;',
    'gdur_code_index': '*out_ret = (*out_ret + 1) % 4;',
    'gdur_inspect': '*out_ret = false;',
    'gdur_plan': '*out_ret = 3;',
    'gdur_action': 'if (l_2 <= 3) *out_ret = 4; else l_0.ptr[1] = 0;',
    'gdur_duplicate': 'l_2.ptr[4] ^= 1;',
    'gdur_fetch': '*out_ret = UINT64_C(4) << 32;',
    'gdur_format': '*out_ret = 0;',
    'sfl_step': '*out_ret = 0;',
    'sfl_equal': '*out_ret = !*out_ret;',
    'sfl_default_kept': '*out_ret = !*out_ret;',
    'sm_plan': '*out_ret = 6;',
    # INFO returns disk space, maintenance and durability in the words loan.
    'sm_call': '''if (l_4 == 13) {
        l_3.ptr[1] ^= 1; l_3.ptr[5] ^= 1; l_3.ptr[6] ^= 1;
    } else *out_ret = 5;''',
}


def instrument(code, symbols):
    prefix = '''#include <stdint.h>
#include <string.h>
static _Thread_local const char *fault;
void audit_arm(const char *name) { fault = name; }
int audit_fired(void) { return fault == NULL; }
'''
    getter = 'uint64_t audit_hits(const char *name) {\n'
    wrappers = []
    for symbol in symbols:
        prefix += f'static _Thread_local uint64_t hits_{symbol};\n'
        getter += f'if (!strcmp(name, "{symbol}")) return hits_{symbol};\n'
        pattern = r'^uint32_t ' + symbol + r'\((.*)\) \{'
        params, = re.findall(pattern, code, re.M)
        args = ', '.join(re.findall(r'(?:l_\d+|out_ret)\b', params))
        code = re.sub(pattern, r'static uint32_t real_' + symbol + r'(\1) {', code, flags=re.M)
        key = symbol[len('laser_'):]
        # A false row result has no initialized offsets. Skip the empty view
        # and suppress the first real row in the same probe.
        guard = ' && *out_ret' if key in ('sapi_offsets', 'gdur_inspect') else ''
        wrappers.append(f'''
uint32_t {symbol}({params}) {{
    ++hits_{symbol};
    uint32_t status = real_{symbol}({args});
    if (!status && fault && !strcmp(fault, "{symbol}"){guard}) {{
        fault = NULL;
        {REPLIES[key]}
    }}
    return status;
}}
''')
    return prefix + getter + 'return UINT64_MAX;\n}\n' + code + ''.join(wrappers)
