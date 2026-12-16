"""Verify the original nine-file graph separately from later adapter operations."""
from pathlib import Path
from tempfile import TemporaryDirectory
import json
import os
from regression import selection
from seeded import identity, partition, prior
from sweep import digest, verify
from extensions import additions, validate


def targeted(laser,dest,source,tests,run,report,complete):
    # Additive modules have no inbound calls from the original graph.
    # Reconstruct the actual old replay, including its original order file.
    root=Path.cwd()
    base=Path("oracle/sweeps/base.order")
    order=base.read_text()
    names=additions()
    assert Path("sources.order").read_text()==order+"".join(name+".lsrk\n" for name in names)
    extra="".join(Path(f"{name}.lsrk").read_text() for name in names)
    assert source.endswith(extra)
    original=source[:-len(extra)]
    with TemporaryDirectory(dir=dest) as tmp:
        cwd=Path(tmp)/"checks"
        cwd.mkdir()
        for f in ["oracle","vendor","mutation-survivors.tsv","debug.lsrk","../shared","../types.lsrk",*order.splitlines()]:
            (cwd/f).symlink_to((root/f).resolve())
        (cwd/"sources.order").write_text(order)
        try:
            os.chdir(cwd)
            report["kmutate"]=verify()
            path=Path("oracle/targeted.json")
            data=json.loads(path.read_text())
            assert data["inputs"]==identity(original,tests)
            keep,edited=partition(data["inputs"])
            assert data["retained"]==keep and data["rejected"]==edited
            assert len(data["rejection_cases"])==len(edited)
            assert data["passed"]==tests.count("pub fn test_")
            cases={**keep,**dict(zip(edited,data["rejection_cases"]))}
            seeds=Path("oracle/seeds.tsv").read_text().splitlines()
            assert len(cases)==len(seeds)>0
            report.update(rejected=seeds,rejection_cases=[cases[x] for x in seeds],
                          targeted_sha256=digest(path),targeted_rerun=0,
                          targeted_retained=len(seeds),prior_sha256=digest(prior))
            print(len(seeds),"targeted rejections verified by hash",flush=True)
        finally:
            os.chdir(root)
    for name in names:
        report["kmutate"][name+".lsrk"]=validate(name)
    report["selection"]=selection(laser,dest,source,run,complete)
