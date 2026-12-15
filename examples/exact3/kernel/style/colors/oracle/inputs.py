# Extend the joined provider before selecting its transitive closure.
paths=['vendor/num/js','vendor/svg-parse/color']
paths+=['vendor/color/'+n for n in 'types hue named write transfer parse metadata format math trig conversions'.split()]
roots='svg_parse_hex svg_parse_srgb svg_top_level_comma SVG_BAD color_linear_to_srgb color_srgb8 color_css color_profile color_parse_profiled color_written color_parse color_unpack color_byte color_lower'
