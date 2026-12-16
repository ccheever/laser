"""Require one complete result for each requested Laser test entry."""
def validate_grid_report(raw,paths,reject):
    import json
    data=json.loads(raw)
    assert data['test_report_version']==2 and not data['entry_errors'], data
    assert data['ok']==(not reject) and bool(data['failed'])==reject
    entries=data['entries']
    assert [row['path'] for row in entries]==list(map(str,paths))
    passed=failed=0
    for row in entries:
        assert row['status']=='complete' and row['error'] is None and row['tests'],row
        for test in row['tests']:
            assert test['status'] in ('passed','failed'),test
            passed+=test['status']=='passed'
            failed+=test['status']=='failed'
    assert (passed,failed)==(data['passed'],data['failed'])
    return raw


def grid_json_test(run,laser,path,reject=False):
    raw=run(laser,'test',path,'--json','--native-timeout-ms','3600000',reject=reject)
    return validate_grid_report(raw,[path],reject)
