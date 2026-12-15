from focus import focus

def providers(source):
    files = ['types','paint/property','foundation/easing','transitions/transition','animation/animation']
    text = source(['vendor/motion/'+p for p in files])
    mark = '\n// wire motion declarations\n'
    return focus(text+mark,mark,'''motion_property_from_wire motion_property_components
        motion_direction_from_wire motion_fill_mode_from_wire motion_step_position_from_wire
        MOTION_ANIMATION_MAX_ANIMATIONS MOTION_ANIMATION_MAX_VALUES MOTION_ANIMATION_MAX_KEYFRAMES
        MOTION_EASING_MAX_LINEAR_STOPS MOTION_TRANSITION_MAX_TRANSITIONS
        MOTION_TRANSITION_ALL MOTION_TRANSITION_BORDER''')
