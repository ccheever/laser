from work import *
def install(src):
    f=src.parent/'incremental.rs'
    with f.open('a') as dst:dst.write('\nmod obs_wire;\n')
    (src/'obs_wire.rs').write_text(Path('oracle/adapter/row.rs').read_text()+Path('oracle/adapter/summary.rs').read_text()+Path('oracle/log.rs').read_text()+Path('oracle/scenarios.rs').read_text()+Path('oracle/compare_cases.rs').read_text()+Path('oracle/reference_debug.rs').read_text())
    f=src/'observe.rs'
    s=replace_fn(f.read_text(),'record_observation_inner',lambda b:Path('oracle/record.rs').read_text().replace('BODY',b))
    s=replace_fn(s,'parent_summary_eq',lambda b:Path('oracle/summary.rs').read_text().replace('BODY',b))
    f.write_text(s)
    with (src/'children.rs').open('a') as dst:dst.write('\n'+Path('oracle/children_cases.rs').read_text())
    with (src/'state.rs').open('a') as dst:
        dst.write('\nuse super::obs_wire;\n'+Path('oracle/adapter/state.rs').read_text().split('mod compare;')[1]+Path('oracle/state_cases.rs').read_text())
    log=OUT/'observed.txt'
    log.write_text('')
    return log
if __name__=='__main__':
    w=workspace('trace')
    file=install(w/'layout/api/src/incremental')
    suite(w,'exact-layout',{'OBS_ROWS':str(file)},('--lib','--tests'))
