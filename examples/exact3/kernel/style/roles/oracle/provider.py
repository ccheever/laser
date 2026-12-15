from focus import focus

def providers(source):
    data=source(["vendor/kernel/schema/rom","vendor/kernel/schema/build/rows"])
    marker="\n// Role catalogue\n"
    return focus(data+marker, marker, "sc_group sc_child sc_is sc_len sc_field")
