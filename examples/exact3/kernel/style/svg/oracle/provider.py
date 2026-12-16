"""Unmodified property lookup from the vendored schema."""
def providers(source):
    text=source(['vendor/kernel/schema/node'])
    a=text.index('fn sc_length_spec(')
    return text[a:text.index('@export_abi',a)]
