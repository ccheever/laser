name = "store"
workspace = "game"
packages = ["exact-game-web-store","exact-game-web-fixture"]
tests = ["game/web/tests/guard.rs"]
vendors = {"web/session":"game/web/session","session/live":"game/session/live"}
def prefix(read):
    return read("web/session").split("@export_abi\npub fn gw_reserve")[0]
seeds = [("return 3","return 4"),("return 4","return 3"),("gw_status(failed:, poisoned:)","0")]
workload = "resume completion"
skip=("    let mut result = None;", "    return 0; let mut result = None;")
