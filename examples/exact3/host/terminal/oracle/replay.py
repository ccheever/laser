def replay(vectors):
    lines = []
    for line in vectors.splitlines():
        op, *v = line.split()
        if op == "sextant":
            x, expected = v
            expr = f"term_raster_sextant_char({x})=={expected}"
        else:
            raise ValueError(line)
        lines.append(expr)
    # Bound Pilot fuel and compiler cutpoint pressure per replay.
    cases = []
    for i in range(0, len(lines), 16):
        cases.append(f"pub fn test_term_{i}() -> bool:")
        for expr in lines[i:i+16]:
            cases.append(f"\tif not ({expr}): return false")
        cases.append("\treturn true")
    return "\n".join(cases)+"\n"
