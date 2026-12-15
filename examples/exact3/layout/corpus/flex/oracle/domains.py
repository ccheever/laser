# Original Rust functions, first loop line, coordinate types. A dash denotes a typed choice.
plan={
    'flex_baseline':('cases',[
        ('baseline', 13, '- - - u16,i16'),
    ]),
    'flex_column_ratio':('controls fit_controls',[
        ('column_ratio', 13, '- - - -'),
        ('fit', 59, 'u16 - u16'),
    ]),
    'flex_contribution':('cases',[
        ('contribution', 32, '- - -'),
        ('border', 52, '- u16'),
    ]),
    'flex_items':('inline_alignments? block_alignments? baseline_lines static_content received odd_under_line_packing offers alignment? text_items nested_basis ratios',[
        ('inline_alignment', 63, '- - u16 bool -'),
        ('block_alignment', 106, '- - u16 bool -'),
        ('lines', 147, '- - i16'),
        ('content', 209, '-'),
        ('widths', 220, '- u16'),
        ('parent', 233, '-'),
        ('received', 274, '- u16'),
        ('receiver', 276, '- -'),
        ('space', 295, '-'),
        ('distributed', 297, '-'),
        ('packing', 324, '- - -'),
        ('offers', 372, '- - -'),
        ('alignment', 413, '- - -'),
        ('positioned', 470, '- - u16 u16'),
        ('text', 512, '- - u16 - u16'),
        ('basis', 541, '- u16 u16 - - u16'),
        ('zero', 573, '- -'),
        ('factors', 607, 'u16 u16 - - u16'),
        ('axes', 640, '-'),
        ('ratios', 642, 'u16,u16 - i32 -'),
        ('constrained', 685, '- - u16 u16,u16 bool'),
        ('wrapped', 720, '- - u16,u16 u16'),
        ('transfer', 762, '-'),
        ('limits', 764, '- - - - -'),
        ('stretch', 831, '-'),
        ('sized', 833, '- -'),
    ]),
    'flex_static_root':('cases',[
        ('static_root', 15, '- - - - bool'),
    ]),
    'overflow_projection':('cases',[
        ('projected', 12, '- - - u16,u16'),
    ]),
    'scroll_alignment':('cases',[
        ('direction', 22, '-'),
        ('main', 23, '- - u16'),
        ('cross', 64, '- u16'),
        ('wrap', 76, '-'),
        ('justify', 99, '- u16'),
        ('nested', 131, 'bool'),
    ]),
    'scroll_flex':('controls',[
        ('scroll', 12, '- -'),
        ('sizing', 18, '- u16'),
    ]),
    'scroll_measure':('controls',[
        ('measure', 12, 'u16,u16,u16 - -'),
    ]),
    'translate_overflow':('controls',[
        ('translate', 19, 'u16,u16 f32 f32'),
    ]),
    'drawn':('',[
    ]),
    'drawn_flex':('',[
    ]),
}
