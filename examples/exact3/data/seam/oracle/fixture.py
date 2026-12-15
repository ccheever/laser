from pathlib import Path
import os
def prepare(d):
    ref=Path(os.environ['LANE_ROOT'])/'rust/data/seam/tests/request_class.rs'
    source=ref.read_text().split('fn declared_fetch_request_handles_shared_dag_and_descending_record_fields() {')[1]
    start=source.split('    let dag_req =')[0]
    args=source[source.index('    let desc_arg ='):source.index('    let desc_req =')]
    (d/'dag.rs').write_text('fn dag(){\n'+start+args+'''
    body(&plan,"dagFetch",&[Value::Option(None),Value::Option(None)]);
    body(&plan,"postDesc",&[desc_arg]);
    body(&plan,"postAsc",&[asc_arg]);
}
''')
