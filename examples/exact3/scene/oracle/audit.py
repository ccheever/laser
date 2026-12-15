"""Conservative check of the K subset used in the scene join."""
from collections import Counter
import re

builtins = set("""f64_to_bits f64_to_i64_sat as_i64 as_slice fixed_new read_u16_le
    i64_to_f64 as_u32 as_u64 f64_from_bits as_mut_slice take as_u8 f64_round
    tail read_u32_le while if return not and or""".split())

def audit(source):
    text = re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*', '', source)
    names = Counter(re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) (\w+)', text, re.M))
    repeated = [k for k,v in names.items() if v>1]
    unknown = set(re.findall(r'\b(\w+)\s*\(', text)) - names.keys() - builtins
    # Only the vendored, data-only schema fields contain f32.
    checked = re.sub(r"^\t\w+: f32$", "", text, flags=re.M)
    excluded = re.findall(r'\beq_at\s*\(|\bSlice\s*\[\s*i64\s*\]|\bf32\b|\barena_new\b', checked)
    if repeated or unknown or excluded:
        raise ValueError(f"duplicate declarations {repeated}, unresolved calls {unknown}, unsupported forms {excluded}")
    return len(names)
