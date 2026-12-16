from pathlib import Path

def join():
    parts = ["vendor/base/text", "vendor/plan/types", "vendor/api/types"]
    order = "records report unicode text words tokens number lex analysis output context policy lib"
    parts.extend("vendor/admit/" + name for name in order.split())
    parts.append("prelude")
    return "\n".join(Path(p + ".lsrk").read_text().expandtabs(2) for p in parts)

if __name__ == "__main__":
    print(join())
