mutations=[
    ('format','close=93','close=92'),
    ('nan','return 4\n\treturn 1\n\n@export_abi\npub fn cli_eval_asserts','return 1\n\treturn 1\n\n@export_abi\npub fn cli_eval_asserts'),
    ('failure','failed: expected','failed: unexpected'),
    ('slot','b"#locale"','b"#localE"'),
    ('derive','b"@data_"','b"@Data_"'),
    ('finite','tag==0 and (s.read_u64_le(p+1)','tag==1 and (s.read_u64_le(p+1)'),
]
