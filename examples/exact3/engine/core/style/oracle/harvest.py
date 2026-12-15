from join import sources
dependencies = ["vendor/base/"+f for f in ("text","fields","radix","ascii","number")] + sources("fonts") + ["storage/wire"]
required = ["core_style_validate_operand","core_style_length","core_sir_validate"]
focus_keys = {"admission":["matrix","units"]}
native_cases = []
def prepare(rust, group, generated, run):
    pass
native_cases.append("record_budget")
focus_keys["wire"]=["rules","malformed","programs"]
focus_keys["encode"]=["rules","record_budget"]
focus_keys["program"]=["record_budget"]
native_cases.extend(["ordered","sort_budget"])
focus_keys["sort"]=["ordered","sort_budget"]
focus_keys["program"]+=["ordered","sort_budget"]
native_cases.append("abi")
focus_keys["bridge"]=["abi"]
required+=["core_style_translate","core_style_binary"]
