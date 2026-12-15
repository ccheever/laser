"""Replace the listed sibling modules only in a disposable types checkout."""
from pathlib import Path
import shutil

def install(src,group,original_src):
    for p in (group/"oracle/adapter").glob("*.rs"):
        shutil.copy(p,src/p.name)
    for p in (group/"oracle").glob("*_input.rs"):
        shutil.copy(p,src/p.name)
    with (src/"lib.rs").open("a") as f:f.write("\nmod rt;\n")
    main=src/"routes.rs"
    s=main.read_text()
    s=s[:s.index("/// The router's table")]+'include!("route_table.rs");\n\n'+s[s.index("/// Why a pattern"):]
    s=s[:s.index("/// Check route order")]+s[s.index("pub(super) fn declare"):]
    s=s.replace("table.matches_pattern(url).is_none()","!route_matches(table,url)")
    main.write_text(s)
    s=s[:s.index("/// A router value selects")]+'include!("route_calls.rs");\n\n'+s[s.index("pub(super) fn check_route_location"):]
    s=s[:s.index("pub(super) fn location(")]+s[s.index("/// The `path()` a template"):]
    main.write_text(s)
    s=s[:s.index("/// Every query read")]+'include!("route_queries.rs");\n\n'+s[s.index("#[cfg(test)]\nmod query_tests"):]
    main.write_text(s)
    s=s[:s.index("/// Keep the encoder separate")]+'include!("route_path.rs");\n\n'+s[s.index('include!("route_queries.rs");'):]
    main.write_text(s)
    s=s[:s.index("pub(super) fn check_route_location")]+'include!("route_location.rs");\n\n'+s[s.index('include!("route_path.rs");'):]
    main.write_text(s)
