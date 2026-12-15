# Keep the time-sensitive matrix serial. Its six ignored cases include
# the unmodified production-versus-control performance assertions.
for label, args in [
    ('release_hourly', ['--release','-p','exact-store-sqlite','--lib','--','--ignored']),
    ('debug_hourly', ['-p','exact-store-sqlite','--lib','--','--ignored']),
    ('schema_cost', ['--release','-p','exact-store-sqlite','--test','schema_cost','--','--ignored','--test-threads=1']),
    ('driver', ['--release','-p','exact-store-conformance']),
    ('cuts', ['--release','-p','exact-store-file-host','--lib','store_kind_creation']),
    ('race', ['--release','-p','exact-store-file-host','--test','conformance','--','--ignored']),
]:
    evidence['rung3'][label]=suite(label,*args)
evidence['rung3']['driver_hourly']=suite('driver_hourly','--release','-p','exact-store-conformance','--test','sqlite','--','--ignored','--test-threads=1')
test=work/'store/conformance/tests/lane_sqlite.rs'
shutil.copy(here/'oracle/adapter/schedules.rs',test)
try:
    evidence['rung3']['schedules']=suite('schedules','--release','-p','exact-store-conformance','--test','lane_sqlite')
finally:
    test.unlink()
