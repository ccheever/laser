# Original Rust functions, first loop line, coordinate types. A dash denotes a typed choice.
plan={
    'aligned_collapse':('controls',[
        ('aligned', 86, '- - - -'),
    ]),
    'block_justify':('block_justify',[
        ('directions', 34, '-'),
        ('items', 40, '-'),
        ('safe', 59, 'bool -'),
    ]),
    'button_box':('buttons',[
        ('units', 39, 'u16,u16'),
        ('offer', 58, 'u16,u16'),
        ('fit', 72, '- u16,u16'),
        ('wrap', 90, '-'),
        ('baseline', 120, '-'),
    ]),
    'clamp':('clamps mixed_spellings',[
        ('own', 50, 'u8'),
        ('limits', 91, '- bool'),
        ('percent', 112, 'u16 bool'),
        ('image', 141, 'u8'),
        ('text_image', 169, 'u16 u8 usize bool'),
        ('legacy', 358, 'u8 u8 bool'),
    ]),
    'clearance_nested':('controls awaited',[
        ('clearance', 17, '- u16 u16 - i16,u16'),
        ('awaited', 84, '- i32 i32,i32'),
    ]),
    'floats':('block_bands empty_offers cleared_empty cleared_parent_with_negative_child',[
        ('bands', 15, 'u16,u16,u16 - - -'),
        ('empty', 63, '- - u16 u16,u16,i16'),
        ('cleared', 93, '- i16,i16 bool bool'),
        ('parent', 141, '- i16,u16 u16 u16'),
        ('overflow', 152, '-'),
    ]),
    'margins':('controls scroll_controls',[
        ('scroll', 78, '- - bool u16'),
    ]),
    'rtl_overflow':('overflowing',[
        ('overflowing', 63, '- bool - - -'),
        ('nested', 95, '-'),
        ('middle', 96, '-'),
    ]),
    'rtl_placement':('placement',[
        ('placement', 57, 'bool - - - -'),
        ('grand', 97, '- - - - -'),
    ]),
    'style_support':('named_grid_lines',[
        ('names', 154, '-'),
        ('areas', 186, '-'),
    ]),
    'viewport_direction':('controls',[
        ('viewport', 12, '- u16,u16,i16 - -'),
    ]),
    'writing_mode':('controls',[
    ]),
    'calculated_width':('',[
    ]),
}
