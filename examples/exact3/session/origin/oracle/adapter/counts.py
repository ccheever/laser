"""Count unfiltered Cargo summaries separately from libtest children."""
import re


def totals(stdout):
    # A child can print between a parent's name and the end of its line.
    # Use the failure list immediately before each summary for names.
    summary = (r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; "
               r"\d+ measured; (\d+) filtered out;")
    rows = re.findall(summary, stdout, re.M)
    lists = re.findall(r"^failures:\n((?:[ \t]+[^\n]+\n)+)\n" + summary, stdout, re.M)

    def collect(nested):
        group = [r for r in rows if (r[-1] != "0") == nested]
        keys = ("passed", "failed", "ignored")
        result = {k: sum(int(r[i]) for r in group) for i, k in enumerate(keys)}
        names = [name.strip() for row in lists if (row[-1] != "0") == nested
                 for name in row[0].splitlines()]
        assert result["failed"] == len(names)
        result["cases_failed"] = sorted(names)
        return result

    result = collect(False)
    if any(row[-1] != "0" for row in rows):
        result["nested"] = collect(True)
    return result
