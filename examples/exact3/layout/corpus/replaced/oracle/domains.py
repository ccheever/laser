# Original Rust functions, first loop line, coordinate types. A dash denotes a typed choice.
plan={
    'cyclic_leaf':('controls',[
        ('leaf', 12, '- u16 - -'),
    ]),
    'cyclic_minimum':('controls',[
        ('minimum', 12, '- bool - bool'),
    ]),
    'cyclic_preferred':('controls',[
        ('preferred', 12, '- - -'),
    ]),
    'positioned_ratio':('controls',[
        ('positioned', 12, '- - -'),
    ]),
    'ratio_controls':('controls',[
        ('automatic', 13, '- u16,u16,u16,u16 -'),
    ]),
    'ratio_minimum':('controls',[
        ('minimum_box', 18, '- u16,u16 u16,u16 -'),
    ]),
    'replaced':('controls inline_controls natural_controls',[
        ('ratio', 14, 'u16,u16,u16,u16 - - -'),
        ('max', 62, 'u16,u16 u16'),
        ('inline', 107, '- -'),
        ('limit', 113, '- bool'),
        ('line', 130, 'u16'),
        ('padding', 154, 'u16'),
        ('natural', 209, 'u16,u16 - -'),
    ]),
    'svg_default':('controls',[
        ('svg', 12, 'u16 - -'),
    ]),
}
