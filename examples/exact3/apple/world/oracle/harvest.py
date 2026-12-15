"""Derive literals from the pin. Keep constructor and private tests intact."""
import re
def clock_cases(src):
    tests=[src/'src/hosted_tests.rs', *sorted((src/'tests').rglob('*.rs'))]
    inputs=[]
    for path in tests:
        for call in re.finditer(r'(?:\.event_time|\.pointer|exact_world_key_usage|exact_world_gamepad_\w+|exact_world_pointer)\(([^()]*)\)',path.read_text()):
            value=call[1].strip().rstrip(',').split(',')[-1].strip()
            if re.fullmatch(r'-?\d+\.\d+',value): inputs.append(value)
    assert '1.5' in inputs and '-1.0' in inputs
    return ', '.join(inputs)
