"""Select whole syntax and Plan declarations from unchanged snapshots."""
from pathlib import Path
from functools import lru_cache
import re

FILES={
    "types":["PlanText"],
    "texts/common":["plan_texts_span","plan_texts_empty","plan_texts_space",
                    "plan_texts_skip","plan_texts_trim"],
    "texts/hour":["plan_texts_lower"],
    "texts/strings":["PlanTextsPiece","plan_texts_bad","plan_texts_expression","plan_texts_piece"],
}
SCHEMA=Path("vendor/plan/schema/runtime.lsrk")

PLAN=[Path("vendor/plan",f+".lsrk") for f in FILES]
SYNTAX=Path("vendor/contract/syntax")
LITERAL={
    SYNTAX/"shared.lsrk":["CS_NONE"],
    SYNTAX/"lex/text.lsrk":["cs_invalid_utf8"],
    SYNTAX/"lex/lib.lsrk":["cs_bytes"],
    SYNTAX/"lex/grammar_table.lsrk":["cs_matches","cs_table_index"],
    SYNTAX/"members/idioms.lsrk":["CS_METHODS","cs_is_method","cs_argument"],
}
SPELLING=SYNTAX/"tree/spelling.lsrk"

ACCOUNT=[(Path("vendor/plan/types.lsrk"),["PLAN_NONE"]),(Path("vendor/plan/semantics/sources.lsrk"),["plan_semantics_words","plan_account_field"])]

def inputs():
    return [*PLAN,SCHEMA,*LITERAL,SPELLING,ACCOUNT[1][0],*ROUTE_INPUTS,*[p for p,_ in DATA_JSON+DATA_VALUES+CHECK_NUM+FACT_MATH+FACT_TEXT]]

def select(names_by_file):
    units=[]
    for p,names in names_by_file:
        for name in names:
            match=re.search(r"(?m)^(?:pub )?(?:fn|record|const) "+name+r"\b.*\n(?:\n*[ \t].*\n)*",p.read_text())
            assert match,(p,name)
            # K requires one indentation style throughout a joined file.
            units.append(re.sub(r"(?m)^(?:  )+",lambda m:"\t"*(len(m[0])//2),match[0]))
    return "\n".join(units)

@lru_cache
def scanner():
    return select(zip(PLAN,FILES.values()))

@lru_cache
def vocabulary():
    return select([(SCHEMA,["plan_schema_span","plan_schema_vocabulary"])])

DATA_JSON=[
    (Path("vendor/base/radix.lsrk"),["base_nibble","base_hex4","base_hex4_strict"]),
    (Path("vendor/base/json.lsrk"),["base_unit","base_space"]),
]

DATA_VALUES=[
    (Path("vendor/plan/values/value.lsrk"),["plan_values_finite"]),
    (Path("vendor/plan/types.lsrk"),["PlanValue"]),
    (Path("vendor/plan/values/scalar.lsrk"),["PLAN_VALUE_NONE","plan_value_tag","plan_value_none","plan_value_unit","plan_value_number","plan_value_bool"]),
    (Path("vendor/plan/values/encode.lsrk"),["plan_values_wire_tag"]),
]

NUM_DECIMAL=Path("vendor/num/decimal.lsrk")
CHECK_NUM=[
    (Path("vendor/num/records.lsrk"),["NumDecimal","NumWidth"]),
    (NUM_DECIMAL,re.findall(r"(?m)^fn (num_\w+)\(",NUM_DECIMAL.read_text())),
    (Path("vendor/num/lib.lsrk"),["num_is_css_number","num_css","num_css_f64","num_css_percent"]),
]

FACT_MATH=[
    (Path("vendor/base/libm/integral.lsrk"),["base_m_integral","base_floor","base_ceil","base_fabs","base_trunc"]),
    (Path("vendor/engine/stdlib/number.lsrk"),["STDLIB_SIGN","stdlib_trunc","stdlib_round"]),
]
FACT_TEXT=[
    (Path("vendor/num/records.lsrk"),["NumDecoded","NumDigits"]),
    (Path("vendor/num/digits.lsrk"),["num_init","num_add","num_high","num_decode","num_shortest","num_shr_round","num_rounded","num_to_decimal"]),
    (Path("vendor/num/writer.lsrk"),["num_byte","num_bytes","num_repeat"]),
    (Path("vendor/num/text.lsrk"),["num_ascii","num_unsigned","num_zero","num_decimal_text","num_exponential","num_fixed","num_float"]),
]

HAPTIC=(ACCOUNT[1][0],["PLAN_HAPTIC_KINDS"])
def source(path):
    if path==Path("facts/interval.lsrk"):
        return select(FACT_MATH)+"\n"+path.read_text()
    if path==Path("facts/describe.lsrk"):
        return select(FACT_TEXT)+"\n"+path.read_text()
    if path==Path("checks/haptic.lsrk"):
        return select([HAPTIC])+"\n"+path.read_text()
    if path==Path("checks/simple.lsrk"):
        return select(CHECK_NUM)+"\n"+path.read_text()
    if path==Path("data/value.lsrk"):
        return select(DATA_VALUES)+"\n"+path.read_text()
    if path==Path("data/json_text.lsrk"):
        return select(DATA_JSON)+"\n"+path.read_text()
    if path==Path("collections/write.lsrk"):
        return select([(SYNTAX/"lex/grammar_table.lsrk",["CS_HOST_COMMANDS"])])+"\n"+path.read_text()
    if path==Path("routes/table.lsrk"):return route()+path.read_text()
    s=path.read_text()
    if path==Path("patterns/placement.lsrk"):
        return select([(ACCOUNT[1][0],["PLAN_RUNNER_OWNED_SOURCES","plan_is_account_source","plan_runner_owned_source","plan_host_owned_source"])])+"\n"+s
    if path==Path("calls/names.lsrk"):
        return select([(SYNTAX/"members/idioms.lsrk",["CS_NOW_REFUSED"])])+"\n"+s
    if path==Path("routes/calls.lsrk"):
        return select([(SYNTAX/"members/idioms.lsrk",["cs_refusal"])])+"\n"+s
    if path==Path("events/account.lsrk"):
        return select(ACCOUNT)+"\n"+s
    if path==Path("events/message.lsrk"):
        return select([(SYNTAX/"lex/lib.lsrk",["cs_typed_event"])])+"\n"+s
    if path==Path("algebra/enums.lsrk"):
        return select([(SPELLING,["cs_suggestion"])])+"\n"+s
    if path==Path("lead/strings.lsrk"):
        marker="// Join PlanText and plan_texts_piece here."
        assert s.count(marker)==1
        s=s.replace(marker,scanner())
        marker="// Join syntax spelling here."
        assert s.count(marker)==1
        return s.replace(marker,select([(SPELLING,["cs_tree_lower","cs_tree_case_eq","cs_one_spelling_edit"])]))
    if path==Path("lead/literals.lsrk"):
        marker="// Join syntax idioms here."
        assert s.count(marker)==1
        return s.replace(marker,select(LITERAL.items()))
    if path==Path("lead/shadows.lsrk"):
        marker="// Join plan_schema_vocabulary here."
        assert s.count(marker)==1
        return s.replace(marker,vocabulary())
    return s

ROUTE=Path("vendor/route")
ROUTE_INPUTS=[ROUTE/(n+".lsrk") for n in ("vendor/location/store","vendor/location/url",
              "values","location","table","index","codec","chain")]

@lru_cache
def route():
    """Stage the transitive declarations for typed route operations."""
    origin={}
    for p in ROUTE_INPUTS:
        for name in re.findall(r"(?m)^(?:pub )?(?:fn|const|record) (\w+)\b",p.read_text()):
            assert name not in origin,name
            origin[name]=p
    needed=["rtInit","rtNew","rtPut","rtAdd","rtStr","rtBool","rtNum","rtTable",
            "rtPair","rtPath","rtCheck","rtCanonical","rtResolve","rtGet","rtIs","rtInt","rtLen","rtAt"]
    blocks={}
    while needed:
        name=needed.pop()
        if name in blocks:continue
        block=select([(origin[name],[name])])
        blocks[name]=block
        needed.extend(sorted(set(re.findall(r"\b\w+\b",block)).intersection(origin)))
    return "\n".join(blocks[k] for k in origin if k in blocks)+"\n"
