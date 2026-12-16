from pathlib import Path

def join():
    parts = ["vendor/base/text", "vendor/plan/types", "vendor/api/types"]
    order = "records report unicode text words tokens number lex analysis output context policy lib"
    parts.extend("vendor/admit/" + name for name in order.split())
    parts.extend(["prelude","vendor/num/records","vendor/num/writer","vendor/style/debug_data","vendor/style/debug","lib","function","template","ibc"])
    return "\n".join(Path(p + ".lsrk").read_text().expandtabs(2) for p in parts)

if __name__ == "__main__":
    print(join())
