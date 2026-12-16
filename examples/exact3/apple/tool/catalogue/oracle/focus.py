"""Use the same vector bodies as the full replay for a single edited source."""
import json
from pathlib import Path
import os
import re
import shutil
import subprocess
import sys
import tempfile

from check import env, work, root, vectors
import native_report


def focused(unit, emit=None):
    replay = emit or native_replay
    if unit=="handover.lsrk":
        import handover_tests
        from projections import selected
        return replay(list(handover_tests.cases()),[
            selected(Path("audit_location.lsrk").read_text(),"at_audit_join_path"),

            selected(Path("dependency_path.lsrk").read_text(),"at_audit_path_emit"),
            Path(unit).read_text()])
    if unit=="runtime.lsrk":
        import runtime_tests
        from projections import selected
        return replay(list(runtime_tests.cases()),[
            selected(Path("arguments.lsrk").read_text(),"AT_CAT_MISSING at_cat_valid at_cat_eq at_cat_flag at_catalogue_arguments"),

            selected(Path("dependency_path.lsrk").read_text(),"at_audit_path_emit"),
            Path(unit).read_text()])
    if unit=="host_build.lsrk":
        import host_build_tests
        from projections import selected
        return replay(list(host_build_tests.cases()),[
            selected(Path("audit_location.lsrk").read_text(),"at_audit_join_path"),

            selected(Path("dependency_path.lsrk").read_text(),"at_audit_path_emit"),
            Path(unit).read_text()])
    if unit=="publisher.lsrk":
        import publisher_tests
        from projections import selected
        return replay(list(publisher_tests.cases()),[
            publisher_tests.providers(),

            selected(Path("dependency_path.lsrk").read_text(),"at_audit_path_emit"),
            Path(unit).read_text()])
    if unit=="destinations.lsrk":
        import destinations_tests
        from projections import selected
        return replay(list(destinations_tests.cases()),[
            selected(Path("../catalogue_inputs/loader.lsrk").read_text(),"at_ci_part at_ci_path"),
            selected(Path("dependency_path.lsrk").read_text(),"AtAuditAtom at_audit_last at_audit_stem at_audit_path_emit"),
            selected(Path("audit_location.lsrk").read_text(),"at_audit_join_path"),
            selected(Path("read_policy.lsrk").read_text(),"at_cat_parent_length"),
            Path(unit).read_text()])
    if unit=="select.lsrk":
        import select_tests
        from projections import selected
        return replay(list(select_tests.cases()),[
            select_tests.providers(),
            re.sub(r"^(?:  )+",lambda m: "\t"*(len(m[0])//2),Path("../vendor/base/digest.lsrk").read_text(),flags=re.M),
            Path("../vendor/base/radix.lsrk").read_text(),
            selected(Path("arguments.lsrk").read_text(),"at_cat_valid"),
            selected(Path("dependency_path.lsrk").read_text(),"at_audit_path_emit"),
            Path(unit).read_text()])
    if unit=="watch.lsrk":
        import watch_tests
        from projections import selected
        return replay(list(watch_tests.cases()),[
            watch_tests.providers(),
            selected(Path("../catalogue_inputs/loader.lsrk").read_text(),"at_ci_part at_ci_path"),
            selected(Path("dependency_path.lsrk").read_text(),"at_audit_path_emit"),
            Path(unit).read_text()])
    if unit=="home.lsrk":
        import home_tests
        from projections import selected
        return replay(list(home_tests.cases()),[
            'from "types.lsrk" import AtReadFiles',
            selected(Path("../shared/read_files.lsrk").read_text(),"at_read_files_new"),
            selected(Path("../shared/home_configs.lsrk").read_text(),"at_home_mode at_home_name at_home_link"),
            selected(Path("../catalogue_inputs/loader.lsrk").read_text(),"at_ci_part at_ci_path"),
            selected(Path("dependency_path.lsrk").read_text(),"AtAuditAtom at_audit_last at_audit_path_emit"),
            selected(Path("audit_location.lsrk").read_text(),"at_audit_join_path"),
            selected(Path("read_policy.lsrk").read_text(),"at_cat_parent_length"),
            Path(unit).read_text()])
    if unit=="chain.lsrk":
        import chain_tests
        from projections import selected
        return replay(list(chain_tests.cases()),[
            selected(Path("../catalogue_inputs/loader.lsrk").read_text(),"at_ci_part"),
            selected(Path("dependency_path.lsrk").read_text(),"AtAuditAtom at_audit_last at_audit_path_emit"),
            selected(Path("audit_location.lsrk").read_text(),"at_audit_join_path"),
            Path("normalized_path.lsrk").read_text(),
            Path(unit).read_text()])
    if unit in ("remote.lsrk","store.lsrk","prune.lsrk","arguments.lsrk"):
        from check import cases
        from projections import selected
        # Use the same test selection as fingerprint, including calls
        # embedded in the observed compile_archive traces.
        program=Path(unit).read_text()
        names=re.findall(r"^pub fn (at_\w+)\(",program,re.M)
        blocks=re.split(r"(?=^pub fn test_at_)",cases()[0],flags=re.M)
        checks=[b for b in blocks if any(symbol+"(" in b for symbol in names)]
        pieces=[program]
        if unit=="arguments.lsrk":
            pieces.extend([Path("runtime.lsrk").read_text(),selected(Path("dependency_path.lsrk").read_text(),"AtAuditAtom at_audit_last at_audit_path_emit"),
                           selected(Path("audit_location.lsrk").read_text(),"at_audit_join_path"),Path("compile.lsrk").read_text()])
        if unit=="store.lsrk":
            pieces=[Path("../vendor/base/"+part+".lsrk").read_text() for part in ("digest","radix")]+pieces
            pieces[0]=re.sub(r"^(?:  )+",lambda m: "\t"*(len(m[0])//2),pieces[0],flags=re.M)
        if unit=="prune.lsrk":
            pieces=[Path("../vendor/base/merge.lsrk").read_text(),
                    selected(Path("../vendor/base/radix.lsrk").read_text(),"base_nibble"),
                    selected(Path("store.lsrk").read_text(),"at_store_entry_key")]+pieces
        assert checks
        return replay(checks,pieces)
    if unit=="read_policy.lsrk":
        import read_policy_tests
        from check import read_providers
        from projections import selected
        return replay(list(read_policy_tests.cases()),[
            read_providers(),
            selected(Path("../catalogue_inputs/loader.lsrk").read_text(),"at_ci_part at_ci_path"),
            selected(Path("arguments.lsrk").read_text(),"at_cat_valid"),
            selected(Path("dependency_path.lsrk").read_text(),"AtAuditAtom at_audit_last at_audit_path_emit"),
            selected(Path("audit_location.lsrk").read_text(),"at_audit_join_path"),
            Path(unit).read_text()])
    if unit=="resident.lsrk":
        import resident_tests
        from check import resident_providers
        from projections import selected
        return replay(list(resident_tests.cases()),[
            resident_providers().split("\n",1)[0],
            selected(Path("../shared/lock.lsrk").read_text(),"AtStoreLock"),
            resident_providers().split("\n",1)[1],
            selected(Path("dependency_path.lsrk").read_text(),"AtAuditAtom at_audit_last at_audit_path_emit"),
            selected(Path("audit_location.lsrk").read_text(),"at_audit_join_path"),
            Path(unit).read_text()])
    if unit=="wrapper.lsrk":
        import wrapper_tests
        from projections import selected
        return replay(list(wrapper_tests.cases()),[
            selected(Path("../shared/device_wrapper.lsrk").read_text(),"at_wrapper_valid"),
            selected(Path("dependency_path.lsrk").read_text(),"at_audit_path_emit"),
            selected(Path("audit_location.lsrk").read_text(),"at_audit_join_path"),
            Path(unit).read_text()])
    if unit=="compile.lsrk":
        import compile_tests
        from projections import selected
        return replay(list(compile_tests.cases()),[
            Path("arguments.lsrk").read_text(),
            selected(Path("dependency_path.lsrk").read_text(),"AtAuditAtom at_audit_last at_audit_path_emit"),
            selected(Path("audit_location.lsrk").read_text(),"at_audit_join_path"),
            Path(unit).read_text()])
    if unit=="configuration.lsrk":
        import configuration_tests
        from projections import selected
        return replay(list(configuration_tests.cases()),[
            selected(Path("../vendor/base/text.lsrk").read_text(),"base_scalar base_validate BASE_PAGES BASE_FLAGS base_flags base_whitespace"),
            selected(Path("dependency_path.lsrk").read_text(),"at_audit_path_emit"),
            Path("hourly.lsrk").read_text(),Path(unit).read_text()])
    if unit=="audit_walk.lsrk":
        import walk_tests
        from projections import selected
        return replay(list(walk_tests.cases()),[
            selected(Path("../catalogue_inputs/loader.lsrk").read_text(),"at_ci_part at_ci_path"),
            selected(Path("dependency_path.lsrk").read_text(),"at_audit_path_emit"),
            Path("audit_visit.lsrk").read_text(),Path(unit).read_text()])
    if unit=="tier.lsrk":
        import tier_tests
        from projections import selected
        return replay(list(tier_tests.cases()),[
            selected(Path("../vendor/base/text.lsrk").read_text(),"base_scalar base_validate"),
            selected(Path("dependency_path.lsrk").read_text(),"AtAuditAtom at_audit_last at_audit_path_emit"),
            selected(Path("audit_location.lsrk").read_text(),"at_audit_join_path"),
            Path(unit).read_text()])
    if unit=="hourly.lsrk":
        import hourly_tests
        from projections import selected
        return replay(list(hourly_tests.cases()),[selected(Path("../vendor/base/text.lsrk").read_text(),
                    "base_scalar base_validate BASE_PAGES BASE_FLAGS base_flags base_whitespace"),Path(unit).read_text()])
    if unit=="audit_location.lsrk":
        import location_tests
        from projections import selected
        return replay(list(location_tests.cases()),[
            selected(Path("dependency_path.lsrk").read_text(),"AtAuditAtom at_audit_last at_audit_path_emit"),
            Path(unit).read_text()])
    if unit=="audit_directives.lsrk":
        import directive_tests
        return replay(list(directive_tests.cases()),[Path(unit).read_text()])
    if unit=="audit_visit.lsrk":
        import visit_tests
        from projections import selected
        return replay(list(visit_tests.cases()),[
            selected(Path("../catalogue_inputs/loader.lsrk").read_text(),"at_ci_part at_ci_path"),
            selected(Path("dependency_path.lsrk").read_text(),"at_audit_path_emit"),
            Path(unit).read_text()])
    if unit=="dependency_path.lsrk":
        import record_tests
        from projections import selected
        return replay(list(record_tests.cases()),[selected(Path("../vendor/base/text.lsrk").read_text(),"base_scalar base_validate"),Path(unit).read_text()])
    if unit=="normalized_path.lsrk":
        import normalize_tests
        return replay(list(normalize_tests.cases()),[Path(unit).read_text()])
    if unit=="dependency_rule.lsrk":
        import rule_tests
        return replay(list(rule_tests.cases()),[Path(unit).read_text()])
    if unit=="audit_environment.lsrk":
        import audit_tests
        from projections import selected
        provider=selected((root/"catalogue_inputs/recipe.lsrk").read_text(),"at_ci_equal at_catalogue_declared")
        return replay(list(audit_tests.cases()),[provider,Path(unit).read_text()])
    if unit=="stream.lsrk":
        from lifecycle_tests import stream
        from projections import selected
        return replay(list(stream()),[selected(Path("../vendor/base/text.lsrk").read_text(),
                                                "base_scalar base_validate"),Path(unit).read_text()])
    if unit in ("lifecycle.lsrk","message.lsrk"):
        from lifecycle_tests import policy, messages
        from projections import selected
        if unit=="message.lsrk":
            checks=list(messages())
            pieces=[Path("arguments.lsrk").read_text(),Path(unit).read_text()]
        else:
            checks=list(policy())
            parts=[Path("../shared/"+name+".lsrk").read_text() for name in ["publication","restore"]]
            parts+=[selected(Path("../shared/building.lsrk").read_text(),"at_building_new at_building_release"),Path(unit).read_text()]
            text=re.sub(r'^from "types\.lsrk" import .*$',"", "\n".join(parts), flags=re.M)
            pieces=['from "types.lsrk" import AtStore, AtCataloguePublication, AtBuilding',text]
        return replay(checks,pieces)
    if unit == "machine.lsrk":
        import machine_tests as tests
        kind = "root"
        inputs = ["../shared/store_rows.lsrk", "arguments.lsrk", unit]
    elif unit == "store_io.lsrk":
        import io_tests as tests
        kind = "io"
        inputs = ["../shared/lock.lsrk",unit]
    else:
        raise ValueError(unit)
    rows = [json.loads(row) for row in vectors.read_bytes().splitlines()]
    checks = [tests.case(i,r) for i,r in enumerate(rows) if r.get("store")==kind]
    assert checks
    checks.extend(tests.boundaries())
    pieces = [Path(x).read_text() for x in inputs]
    return replay(checks,pieces)


def rendered(checks,pieces):
    text = "\n".join(pieces + checks)
    line = 'from "types.lsrk" import AtStore\n'
    if line in text:
        text = line + text.replace(line, "")
    return text


def native_replay(checks,pieces):
    text = rendered(checks,pieces)
    with tempfile.TemporaryDirectory(dir=work) as directory:
        folder = Path(directory)
        shutil.copyfile(root/"types.lsrk",folder/"types.lsrk")
        (folder/"focused.lsrk").write_text(text)
        native_report.run(folder, env, "focused.lsrk", len(checks))
        print("focused.lsrk", len(checks), "passed on all three arms")


if __name__ == "__main__":
    focused(sys.argv[1])
