# Original Rust functions, first loop line, coordinate types. A dash denotes a typed choice.
plan={
    'grid_block_constraint':('controls',[
        ('block', 12, '- bool'),
        ('parent', 36, '-'),
    ]),
    'grid_fractions':('cases',[
        ('equal', 44, 'u16'),
        ('minimum', 50, 'u16'),
        ('frozen', 75, '- u16,bool'),
        ('tenths', 110, 'u16'),
        ('fractions', 121, 'u16 u16'),
    ]),
    'grid_positioned_padded':('controls',[
        ('padded', 171, '- - - - -'),
        ('margins', 190, '- - - -'),
    ]),
    'grid_ratio_heights':('controls',[
        ('ratio', 94, 'u16,u16 - - - -'),
        ('text', 102, '-'),
        ('clip', 128, 'u16,u16 - - - -'),
    ]),
    'grid_span_limits':('cases',[
        ('direction', 12, '-'),
        ('single', 13, 'bool i16,u16 u16'),
        ('empty', 58, 'u16,u16,u16'),
    ]),
    'grid_static_rtl':('controls rounding',[
        ('containing', 200, '- - -'),
        ('static', 213, '- - -'),
        ('position', 225, '- - - -'),
        ('mirror', 240, '- - - - -'),
        ('rounding', 294, '- - - u16 - - -'),
        ('safe', 330, 'bool'),
    ]),
    'grid_stretch':('controls',[
        ('stretch', 12, 'u16 u16 - bool'),
    ]),
    'grid_track_minimum':('controls',[
        ('narrow', 153, '- - - -'),
        ('alignment', 173, '- -'),
        ('narrow_index', 183, 'usize'),
        ('content', 185, 'usize'),
        ('span', 187, '-'),
        ('row', 204, '- - usize'),
        ('overflow', 208, '- -'),
        ('inline', 225, 'usize'),
        ('item', 227, '- -'),
    ]),
}
