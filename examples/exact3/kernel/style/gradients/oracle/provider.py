"""Supply the formatter only. The linked ramp owns ColorInterpolation."""
from focus import focus

def providers(source):
    marker='\n// Gradient interpolation formatter.\n'
    return focus(source(['vendor/color/mix'])+marker,marker,'color_interpolation_css')
