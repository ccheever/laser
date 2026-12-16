"""Regression cases for host selection. These do not simulate device execution."""
import contextlib
import io
import json
from unittest.mock import patch
import integrate
import pipeline_vectors
import registration


def check(folder):
    # A Darwin Cargo stream has the common dependencies only.
    inputs=("ash","exact_gpu_device","exact_gpu_manifest")
    log="\n".join(json.dumps(dict(target=dict(name=k),filenames=[k+".rlib"])) for k in inputs)
    fixture=folder/"darwin-fixture"
    fixture.mkdir(exist_ok=True)
    with patch.object(registration.sys,"platform","darwin"):
        registration.libraries(fixture,log)
    assert "rustix" not in (fixture/"width-libs").read_text()
    with patch.object(integrate.platform,"system",return_value="Darwin"):
        output=io.StringIO()
        with contextlib.redirect_stdout(output):
            report=integrate.suite(folder,None,[])
    assert report["blocked"]
    for kind in ("crate","corpus","dependent","parity"):
        for side in ("stock","overlay"):
            entry=report[kind][side]
            assert entry["status"]=="not_run" and entry["passed"] is False
            assert f"NOT RUN: {kind}-{side}" in output.getvalue()
    for values in ([],["1","2"]):
        try:
            pipeline_vectors.parameters(["n"],values)
        except ValueError:
            continue
        raise AssertionError("pipeline vector arity mismatch was accepted")
    assert pipeline_vectors.parameters(["n"],["1"])=="n: 1"
