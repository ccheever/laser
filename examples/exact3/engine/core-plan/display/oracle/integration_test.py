"""The known stock failure must never mask a second failure."""
from copy import deepcopy
from integration import verdict


def example(blocked):
    def phase(name):
        return dict(phase=name, exit=101 if blocked else 0, census_sha256="same",
                    failures=["app_and_declared_fixture_plans"] if blocked else [],
                    diagnostics=["census differs"] if blocked else [],
                    counts={"exact-core-plan":dict(passed=1, failed=int(blocked), ignored=0)})
    stock, observer, adapter = map(phase, ["stock", "observe", "adapter"])
    observer["matches"] = True
    adapter["counts"]["exact-engine-origin"] = dict(passed=1, failed=0, ignored=0)
    return stock, observer, adapter


def checks():
    for blocked in (True, False):
        clean = example(blocked)
        yield verdict(clean)[0] == int(blocked)
        for change in ("skip", "missing", "dependent", "trace", "ledger", "compile"):
            rows = deepcopy(clean)
            _, observer, adapter = rows
            if change == "skip":
                adapter["failures"].extend(["eager_percentage_height", "eager_keyed_width"])
                adapter["counts"]["exact-core-plan"]["failed"] += 2
                adapter["exit"] = 101
            if change == "missing":
                adapter["counts"]["exact-core-plan"]["passed"] -= 1
            if change == "dependent":
                del adapter["counts"]["exact-engine-origin"]
            if change == "trace":
                observer["matches"] = False
            if change == "ledger":
                adapter["census_sha256"] = "changed"
            if change == "compile":
                adapter["diagnostics"].append("error[E0463]")
            code, message = verdict(rows)
            yield code == 2 and (change != "skip" or "eager_keyed_width" in message)


if __name__ == "__main__":
    results = list(checks())
    print(f"{sum(results)}/{len(results)} passed")
    raise SystemExit(int(not all(results)))
