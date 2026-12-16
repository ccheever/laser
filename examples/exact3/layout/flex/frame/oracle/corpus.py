"""Run the pinned consumer directly against the final native frame."""
import re
from workspace import OUT, RUST, run


def compare(work, env):
    names = [
        "flex_paths_agree_on_every_control", "flex_item_margins_match",
        "flex_static_insets_match", "flex_static_root_matches",
        "flex_item_text_matches", "flex_intrinsic_keywords_match",
        "flex_nested_zero_basis_matches", "flex_item_ratio_transfer_matches", "paragraph_runs",
    ]
    cmd = ["cargo", "test", "--locked", "--offline", "-p", "exact-layout-corpus",
           "--bin", "exact-layout-corpus", "--", "--test-threads=1", *names]
    def tests(w, e, label):
        p = run(*cmd, cwd=w, env=e, log="frame-corpus-"+label+".log")
        passed = re.findall(r"^test (\S+) \.\.\. ok$",p.stdout,re.M)
        assert len(passed)==12 and "12 passed; 0 failed; 0 ignored" in p.stdout
        return sorted(passed)

    stock = tests(RUST, {"CARGO_TARGET_DIR":str(OUT/"target-stock-corpus")}, "stock")
    env = dict(env, CARGO_TARGET_DIR=str(OUT/("target-"+work.name)))
    assert stock == tests(work, env, "linked")
    refused = []
    paths = ["cargo","test","--offline","--locked","-p","exact-layout-flex",
             "--test","fast_path_equal","--","--include-ignored","fast_path_equal_600_trees"]
    for token, control in [("replace-fx_flex_paths", paths), ("skip-fx_general_flex_factory", cmd)]:
        p = run(*control, cwd=work, env=dict(env, FX_TEST_FAULT=token),
                log="frame-corpus-"+token+".log", success=False)
        assert p.returncode and "injected "+token in p.stdout and "test result: FAILED." in p.stdout, token
        refused.append(dict(token=token,command=" ".join(control)))
    print("corpus",len(stock),"matched, refused",refused,flush=True)
    return dict(command=" ".join(cmd), tests=stock, refused=refused)
