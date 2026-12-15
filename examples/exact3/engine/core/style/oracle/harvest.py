from join import sources
dependencies = ["vendor/base/"+f for f in ("text","fields","radix","ascii","number")] + sources("fonts")
required = ["core_style_validate_operand","core_style_length","core_sir_validate"]
focus_keys = {"admission":["matrix","units"]}
native_cases = []
def prepare(rust, group, generated, run):
    pass
