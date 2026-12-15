from focus import focus

def providers(source):
    data=source(["vendor/kernel/schema/vocabulary"])
    marker="\n// Row traversal\n"
    return focus(data+marker,marker,"sc_next")
