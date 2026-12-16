libs=libraries('exact-logic-abi')
compare(libs,['exact_logic_abi','exact_data_seam'])
if mode in ('check','record'):
    exec((root/'oracle/session.py').read_text(),globals())
