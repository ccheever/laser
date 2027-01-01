import Blocks.Core
/-!
# The C for a loop

**This file is trusted**, like `Core.lean`: the C has to do what `Loop.run` says. It is printed from the same object that the checker has
judged. What it has no C for is an error, and then the loop stays plain. `tests/print.py` compares the two on random programs.

A lane of 1 bit is a `bool` by itself, and in a vector a lane that is all ones or all zeros, as wide as what it is about.
The C is for calls with `i + n` below 2^32, and with pieces of memory that don't overlap if one of them changes.
-/
namespace Blocks

abbrev Pr := Except String

/-- For each `tmp` that is there: its lanes, and how wide one is in C. And the names of the turn and of variable `x`. Where a turn works with its number, that is `count`, and C doesn't know that it is the same: see `NOTHING_` in rt.h. -/
structure Env where
  tmps : List (Nat × Nat × Nat) := []
  turn : String := "i"
  count : String := "i + none_"
  var : Nat → String := fun x => s!"v{x}"

def whole (w : Nat) : Bool := w = 8 ∨ w = 16 ∨ w = 32 ∨ w = 64

/-- The width of the C word that holds `w` bits. What is above them is 0. -/
def holds (w : Nat) : Pr Nat :=
  if w ≤ 8 then return 8 else if w ≤ 16 then return 16 else if w ≤ 32 then return 32 else if w ≤ 64 then return 64
  else if w ≤ 128 then return 128 else throw s!"a word of {w} bits"

def ctype (w : Nat) : Pr String := do if w = 1 then return "bool" else return s!"u{← holds w}"

/-- `n` lanes of `w` bits. -/
def vtype (n w : Nat) : Pr String := do
  if whole w ∧ (n = 2 ∨ n = 4 ∨ n = 8 ∨ n = 16 ∨ n = 32 ∨ n = 64) then return s!"L{n}_{w}" else throw s!"{n} lanes of {w} bits"

/-- The head of a block's turns. C is to look for vectors before it writes them out: see `LATER_` in rt.h. -/
def turnsC (k : Nat) : String := (if k > 8 then "LATER_ " else "") ++ s!"for (u32 j = 0; j < {k}; j++) "

/-- Keep the lowest `w` bits. -/
def trim (w : Nat) (e : String) : Pr String := do
  if w = 1 then return s!"(bool)(({e}) & 1)"
  if whole w ∨ w = 128 then return s!"(u{w})({e})"
  if w < 64 then return s!"(u{← holds w})(({e}) & {2 ^ w - 1}ull)"
  return s!"(u128)(({e}) & (((u128)1 << {w}) - 1))"

def number (w v : Nat) : Pr String := do
  if w = 1 then return if v = 1 then "1" else "0"
  if v < 2 ^ 64 then return s!"(({← ctype w}){v}ull)" else return s!"((u128){v / 2 ^ 64}ull << 64 | {v % 2 ^ 64}ull)"

def Op.c : Op → String | .add => "+" | .sub => "-" | .mul => "*" | .and => "&" | .or => "|" | .xor => "^"

/-- The function in blocks.h that does this with lanes of 64 bits: there some Clangs lose half of a word, see `whole_` in rt.h. -/
def Op.sum : Op → Option String | .add => some "add" | .sub => some "sub" | .mul => some "mul" | _ => none

def list (l : List String) : String := ", ".intercalate l

/-- The same in all lanes. -/
def splat (n w : Nat) (e : String) : Pr String := do
  let t ← vtype n w
  return s!"(({t}){lb}} + (u{w}){e})"
where lb := "{" ++ "0"

/-- A mask with lanes of `v` bits as one with lanes of `w`. -/
def mask (n v w : Nat) (e : String) : Pr String := do
  if v = w then return e
  let _ ← vtype n v
  return s!"(({← vtype n w})__builtin_convertvector((S{n}_{v}){e}, S{n}_{w}))"

/-- How wide the lanes of a mask are if nobody asks for a width. 0: any will do. -/
partial def natural (Γ : Sig) (env : Env) : {w : Nat} → Ex Γ w → Nat
  | _, .eq (w := v) a _ | _, .lt (w := v) a _ => if v = 1 then natural Γ env a else v
  | _, .bin _ a b => max (natural Γ env a) (natural Γ env b)
  | _, .pick c a b => max (natural Γ env c) (max (natural Γ env a) (natural Γ env b))
  | _, .tmp x => match env.tmps.lookup x with | some (n, m) => if n = 1 then 0 else m | none => 0
  | _, _ => 0

mutual
/-- One word: lane 0. Of what is compared, Clang for x86-64 may not know what it is a part of: see `PART_` in rt.h. -/
partial def one (Γ : Sig) (env : Env) : {w : Nat} → Ex Γ w → Pr String
  | w, .lit v => number w v.toNat
  | _, .var x => return env.var x
  | _, .tmp x => match env.tmps.lookup x with
    | none => throw s!"tmp {x} is not there"
    | some (n, _) => if n = 1 then return s!"t{x}" else if Γ.tmp x = 1 then return s!"(bool)(t{x}[0] & 1)" else return s!"t{x}[0]"
  | _, .turn => return s!"((u64)({env.count}))"
  | _, .len p => return s!"len{p}"
  | w, .bin o a b => do
    let as ← if w ≤ 32 then pure "u32" else ctype w
    if w = 64 ∧ o.sum.isSome then return s!"((u64)(whole_({← one Γ env a}) {o.c} whole_({← one Γ env b})))"
    trim w s!"({as}){← one Γ env a} {o.c} ({as}){← one Γ env b}"
  | _, .eq a b => return s!"(PART_({← one Γ env a}) == PART_({← one Γ env b}))"
  | _, .lt a b => return s!"(PART_({← one Γ env a}) < PART_({← one Γ env b}))"
  | w, .pick c a b => return s!"({← ctype w})({← one Γ env c} ? {← one Γ env a} : {← one Γ env b})"
  | _, .cut (w := w) s v a => do
    if s ≥ w then number v 0
    else
      let x := s!"{← one Γ env a} >> {s}"
      if v = 1 then return s!"(bool)(({x}) & 1)" else if v ≥ w then return s!"({← ctype v})({x})" else trim v x
  | _, .cat (v := v) (w := u) a b => do let t ← ctype (v + u); if v = 0 ∨ u = 0 then throw "no bits" else return s!"({t})(({t}){← one Γ env a} << {u} | {← one Γ env b})"
  | _, .any n (.bin .xor (.lit o) (.eq (w := w) a (.lit z))) => do    -- a lane that is not 0, as `any` and `first` in the source have it
    let no : Ex Γ 1 := .bin .xor (.lit o) (.eq a (.lit z))
    if n = 1 then one Γ env no
    else if o = 1 ∧ z = 0 ∧ whole w then return s!"(PART_(__builtin_reduce_max(ASKED_({← lanes Γ env n a}))) != 0)"
    else return s!"(PART_(__builtin_reduce_max(ASKED_({← bits Γ env n (nat8 (natural Γ env a)) no}))) != 0)"
  | _, .any n a => do if n = 1 then one Γ env a else return s!"(PART_(__builtin_reduce_max(ASKED_({← bits Γ env n (nat8 (natural Γ env a)) a}))) != 0)"
  | w, .sum n a => do
    if n = 1 then one Γ env a
    else if w = 1 then throw "a sum of bits"
    else if w = 64 then return s!"sum{n}_64({← lanes Γ env n a})"
    else match a with
      -- Bytes are added up with 16 bits, which is enough for 64 of them, and needs fewer instructions.
      | .cut (w := v) 0 _ b =>
        if v = 8 ∧ w > 16 then return s!"(({← ctype w})__builtin_reduce_add(ASKED_(__builtin_convertvector({← lanes Γ env n b}, L{n}_16))))"
        else return s!"__builtin_reduce_add(ASKED_({← lanes Γ env n a}))"
      | _ => return s!"__builtin_reduce_add(ASKED_({← lanes Γ env n a}))"
  | _, .first n v (.bin .xor (.lit o) (.eq (w := w) a (.lit z))) => do
    let no : Ex Γ 1 := .bin .xor (.lit o) (.eq a (.lit z))
    if n = 1 then return s!"({← ctype v})({← one Γ env no} ? 0 : 1)"
    else if o = 1 ∧ z = 0 ∧ whole w then trim v s!"first{n}_{w}({← lanes Γ env n a})"
    else let m := nat8 (natural Γ env a); let _ ← vtype n m; trim v s!"first{n}_{m}({← bits Γ env n m no})"
  | _, .first n v a => do
    if n = 1 then return s!"({← ctype v})({← one Γ env a} ? 0 : 1)"
    let m := nat8 (natural Γ env a)
    let _ ← vtype n m
    trim v s!"first{n}_{m}({← bits Γ env n m a})"
  | _, .mix k (j :: _) a b => do
    if k = 1 ∨ j ≥ 2 * k then throw "this mix"
    if j < k then return s!"{← lanes Γ env k a}[{j}]" else return s!"{← lanes Γ env k b}[{j - k}]"
  | _, .join _ | _, .half .. | _, .mix .. => throw "one lane of a vector that was made anew"

partial def nat8 (m : Nat) : Nat := if m = 0 then 8 else m

/-- `n` lanes, at least two. -/
partial def lanes (Γ : Sig) (env : Env) (n : Nat) {w : Nat} (e : Ex Γ w) : Pr String :=
  if w = 1 then bits Γ env n (nat8 (natural Γ env e)) e else wide Γ env n e

partial def wide (Γ : Sig) (env : Env) (n : Nat) : {w : Nat} → Ex Γ w → Pr String
  | _, .tmp x => match env.tmps.lookup x with
    | none => throw s!"tmp {x} is not there"
    | some (m, _) => if m = n then return s!"t{x}" else throw s!"{n} lanes of tmp {x}, which has {m}"
  | w, .bin o a b => do
    let _ ← vtype n w
    let x ← lanes Γ env n a; let y ← lanes Γ env n b
    match o with                                    -- which two vectors some Clangs must not see together, and why, is in rt.h
    | .mul => return s!"mul{n}_{w}({x}, {y})"
    | .and | .or => return s!"({x} {o.c} ONE_OF_({y}))"
    | _ => match o.sum with
      | some f => if w = 64 then return s!"{f}{n}_64({x}, {y})" else return s!"ADDED_({x} {o.c} {y})"
      | none => return s!"({x} {o.c} {y})"
  | w, .pick c a b => do
    let m ← bits Γ env n w c
    return s!"PICK_({m}, {← lanes Γ env n a}, {← lanes Γ env n b})"
  | v, .cut (w := w) s _ a => do
    if s ≥ w then splat n v "0"
    else
      let x ← lanes Γ env n a
      let x := if s = 0 then x else s!"(SHIFTED_({x}) >> {s})"
      let _ ← vtype n w
      if v = w then return x else return s!"__builtin_convertvector({x}, {← vtype n v})"
  | _, .join (w := w) a => return s!"(({← vtype n (w + w)}){← lanes Γ env (2 * n) a})"
  | v, .half _ a => do
    let x ← if n = 2 then one Γ env a else lanes Γ env (n / 2) a
    return s!"(({← vtype n v}){x})"
  | _, .cat (v := v) (w := u) a b => do
    let t ← vtype n (v + u)
    let _ ← vtype n v; let _ ← vtype n u
    return s!"((__builtin_convertvector({← lanes Γ env n a}, {t}) << {u}) | ONE_OF_(__builtin_convertvector({← lanes Γ env n b}, {t})))"
  | w, .mix k t a b => do
    let _ ← vtype n w
    if t.length ≠ n ∨ t.any (· ≥ 2 * k) then throw "this mix"
    if k = 1 then
      if t.any (· ≠ 0) then throw "this mix" else splat n w (← one Γ env a)
    else return s!"__builtin_shufflevector({← lanes Γ env k a}, {← lanes Γ env k b}, {list (t.map toString)})"
  | w, .lit v => do splat n w (← number w v.toNat)
  | _, .var x => do splat n (Γ.var x) (← one Γ env (.var x))
  | w, .sum k a => do splat n w (← one Γ env (.sum k a))
  | w, .first k _ a => do splat n w (← one Γ env (.first k w a))
  | _, .turn => do splat n 64 (← one Γ env .turn)
  | _, .len p => do splat n 64 (← one Γ env (.len p))
  | _, .eq .. | _, .lt .. | _, .any .. => throw "a mask"

/-- `n` lanes of 1 bit, as a mask with lanes of `m` bits. -/
partial def bits (Γ : Sig) (env : Env) (n m : Nat) : {w : Nat} → Ex Γ w → Pr String
  | _, .lit v => do if v.toNat = 1 then return s!"(~{← splat n m "0"})" else splat n m "0"
  | _, .bin o a b => do
    let a ← bits Γ env n m a; let b ← bits Γ env n m b
    match o with
    | .and | .mul => return s!"({a} & ONE_OF_({b}))"
    | .or => return s!"({a} | ONE_OF_({b}))"
    | .xor | .add | .sub => return s!"({a} ^ {b})"
  | _, .eq (w := v) a b => do
    if v = 1 then return s!"(~({← bits Γ env n m a} ^ {← bits Γ env n m b}))"
    else mask n v m s!"(({← vtype n v})CHOICE_({← lanes Γ env n a} == {← lanes Γ env n b}))"
  | _, .lt (w := v) a b => do
    if v = 1 then return s!"(~{← bits Γ env n m a} & ONE_OF_({← bits Γ env n m b}))"
    else mask n v m s!"(({← vtype n v})CHOICE_({← lanes Γ env n a} < {← lanes Γ env n b}))"
  | _, .pick c a b => do
    return s!"PICK_({← bits Γ env n m c}, {← bits Γ env n m a}, {← bits Γ env n m b})"
  | _, .tmp x => match env.tmps.lookup x with
    | none => throw s!"tmp {x} is not there"
    | some (k, v) => if k = n then mask n v m s!"t{x}" else throw s!"{n} lanes of tmp {x}, which has {k}"
  | _, .any k a => do let _ ← vtype n m; return s!"(({← vtype n m}){lb}} - (u{m}){← one Γ env (.any k a)})"
  | w, _ => throw s!"no mask with {w} bits"
where lb := "{" ++ "0"
end

/-! ## Steps -/

/-- What happens where a step stops the program, or gives up. -/
abbrev Stop := Nat → String

def Ex.sure : Ex Γ 1 → Bool | .lit v => v = 1 | _ => false

/-- Declares `tmp x`. -/
def tmp (Γ : Sig) (env : Env) (x n : Nat) (e : Ex Γ (Γ.tmp x)) : Pr (Env × String) := do
  if (env.tmps.lookup x).isSome then throw s!"tmp {x} twice"
  let w := Γ.tmp x
  if n = 0 then throw "no lanes"
  if n = 1 then return ({ env with tmps := (x, 1, w) :: env.tmps }, s!"const {← ctype w} t{x} = {← one Γ env e};")
  let m := if w = 1 then nat8 (natural Γ env e) else w
  return ({ env with tmps := (x, n, m) :: env.tmps }, s!"const {← vtype n m} t{x} = {← lanes Γ env n e};")

def element (w : Nat) : Pr Unit := if whole w then return () else throw s!"elements of {w} bits"

/-- Is there no room from `i + off` on, `n` elements? -/
def short (env : Env) (p n off : Nat) : String := s!"{env.turn} + {off + n} > len{p}"

def line (Γ : Sig) (stop : Stop) (env : Env) : Step Γ → Pr (Env × String)
  | .tmp x n e => tmp Γ env x n e
  | .load on l x n p off _ => do
    if (env.tmps.lookup x).isSome then throw s!"tmp {x} twice"
    let w := Γ.mem p
    element w
    let (t, get) ← if n = 1 then pure (s!"u{w}", s!"m{p}[{env.turn} + {off}]") else do
      let t ← vtype n w; pure (t, s!"*(const {t}_ *)(m{p} + {env.turn} + {off})")
    let env' := { env with tmps := (x, n, w) :: env.tmps }
    if on.sure then return (env', s!"if (RARE({short env p n off})) {stop l} const {t} t{x} = {get};")
    return (env', s!"{t} t{x} = {if n = 1 then "0" else "{0}"}; if ({← one Γ env on}) {ob} if (RARE({short env p n off})) {stop l} t{x} = {get}; }")
  | .need on l c => do
    let bad := s!"!{← one Γ env c}"
    let on ← if on.sure then pure "1" else one Γ env on
    return (env, s!"if (RARE({on} && {bad})) {stop l}")
  | .set on x e => do return (env, s!"{← when env on}{env.var x} = {← one Γ env e};")
  | .store on l p n off e => do
    element (Γ.mem p)
    let put ← if n = 1 then pure s!"m{p}[{env.turn} + {off}] = {← one Γ env e};" else
      pure s!"*({← vtype n (Γ.mem p)}_ *)(m{p} + {env.turn} + {off}) = {← lanes Γ env n e};"
    return (env, s!"{← when env on}{ob} if (RARE({short env p n off})) {stop l} {put} }")
  | .ret on e => do                                                   -- a loop returns once at most
    let on ← if on.sure then pure "1" else one Γ env on
    return (env, s!"if (RARE({on})) {ob} *ret = {← one Γ env e}; return 1; }")
where
  ob := "{"
  when (env : Env) (on : Ex Γ 1) : Pr String := do if on.sure then return "" else return s!"if ({← one Γ env on}) "

def lines (Γ : Sig) (stop : Stop) : Env → List (Step Γ) → Pr (List String)
  | _, [] => return []
  | env, s :: r => do let (env, l) ← line Γ stop env s; return l :: (← lines Γ stop env r)

/-- `yes` where the step does something, and `no` elsewhere. -/
def cond (Γ : Sig) (env : Env) (on : Ex Γ 1) (yes no : String) : Pr String := do
  if on.sure then return yes else return s!"{← one Γ env on} ? {yes} : {no}"

/-! ## The compiler's own block -/

/-- A failure goes into a flag that is as wide as what it is about, so that vectors have room for both. -/
def raise (Γ : Sig) (env : Env) (e : Ex Γ 1) (text : String) : String :=
  let m := nat8 (wide e)
  s!"bad{m} |= {text};"
where
  wide : {w : Nat} → Ex Γ w → Nat
    | _, .eq (w := v) _ _ | _, .lt (w := v) _ _ => if v ≤ 8 then 8 else if v ≤ 16 then 16 else if v ≤ 32 then 32 else 64
    | _, .bin _ a b => max (wide a) (wide b)
    | _, _ => 0

def ownLine (Γ : Sig) (env : Env) : Step Γ → Pr (Env × String)
  | .tmp x n e => tmp Γ env x n e
  | .load on _ x n p off _ => do
    if (env.tmps.lookup x).isSome then throw s!"tmp {x} twice"
    if n ≠ 1 then throw "a vector in a plain turn"
    let w := Γ.mem p
    element w
    let get := s!"m{p}[{env.turn} + {off}]"
    return ({ env with tmps := (x, 1, w) :: env.tmps }, s!"const u{w} t{x} = {← cond Γ env on get "0"};")
  | .need on _ c => do
    let bad := s!"!{← one Γ env c}"
    let on ← if on.sure then pure "1" else one Γ env on
    return (env, raise Γ env c s!"{on} & {bad}")
  | .set on x e => do
    let v := env.var x
    return (env, s!"{v} = {← cond Γ env on (← one Γ env e) v};")
  | .store on _ p n off e => do
    if n ≠ 1 then throw "a vector in a plain turn"
    element (Γ.mem p)
    return (env, s!"new{p}[j] = {← cond Γ env on (← one Γ env e) s!"m{p}[{env.turn} + {off}]"};")
  | .ret on _ => do return (env, raise Γ env on (← one Γ env on))

def ownLines (Γ : Sig) : Env → List (Step Γ) → Pr (List String)
  | _, [] => return []
  | env, s :: r => do let (env, l) ← ownLine Γ env s; return l :: (← ownLines Γ env r)

/-- How far behind `i` a step reaches, in which piece. -/
def Step.reach : Step Γ → Option (Nat × Nat)
  | .load _ _ _ n p off _ | .store _ _ p n off _ => some (p, off + n)
  | _ => none

def own (Γ : Sig) (vars : List Nat) (k : Nat) (body : List (Step Γ)) (up : String) : Pr (List String) := do
  if k = 0 then throw "no turns"
  let reach := body.filterMap Step.reach
  let room := (reach.map (·.1)).eraseDups.map fun p => s!"i + {k - 1 + (reach.filterMap fun r => if r.1 = p then some r.2 else none).foldl max 0} > len{p}"
  let set := vars.filter fun x => body.any fun | .set _ y _ => x = y | _ => false
  let stores := body.filterMap fun | .store _ _ p _ off _ => some (p, off) | _ => none
  if (stores.map (·.1)).eraseDups.length ≠ stores.length then throw "two stores into one piece"
  let env : Env := { turn := "(i + j)", count := "i + j + none_", var := fun x => if set.contains x then s!"w{x}" else s!"v{x}" }
  return room.map (fun c => s!"if ({c}) {up}")
    ++ ["u8 bad8 = 0; u16 bad16 = 0; u32 bad32 = 0; u64 bad64 = 0;"]
    ++ (← set.mapM fun x => return s!"{← ctype (Γ.var x)} w{x} = v{x};")
    ++ stores.map (fun (p, _) => s!"u{Γ.mem p} new{p}[{k}];")
    ++ [turnsC k ++ "{"] ++ (← ownLines Γ env body) ++ ["}", s!"if (bad8 | bad16 | bad32 | bad64) {up}"]
    ++ set.map (fun x => s!"v{x} = w{x};")
    ++ stores.map (fun (p, off) => s!"memcpy(m{p} + i + {off}, new{p}, sizeof new{p});")

/-! ## The loop

Level `l` tries blocks of `k` turns until `end l`. Where one gives up, the next level gets just these turns: that is `rest` in `blocks`. -/

/-- The C function `name`. It gives 0 if the loop came to its end, 1 if it returned something, and 2 more than the place where it stopped. The variables are then what they were there: a stop in
JavaScript leaves behind what was written before. -/
def Loop.print {Γ : Sig} (l : Loop Γ) (name : String) (vars mems : Nat) : Pr String := do
  let all := List.range vars
  let block (p : Nat × Option (List (Step Γ))) (up : String) (at' : String) : Pr (List String) := do
    match p.2 with
    | some b => return [s!"\{ const u64 lo_ = i;{if at' = "i" then "" else s!" i = {at'};"}"] ++ (← lines Γ (fun _ => s!"\{ i = lo_; {up} }") {} b) ++ ["i = lo_; }"]
    | none => return [s!"\{ const u64 lo_ = i;{if at' = "i" then "" else s!" i = {at'};"}"] ++ (← own Γ all p.1 l.body s!"\{ i = lo_; {up} }") ++ ["i = lo_; }"]
  let levels := l.parts.length
  let back (n : Nat) : String := if n = 0 then "goto done;" else s!"goto top{n - 1};"
  let mut out : List String := []
  for (p, n) in l.parts.zipIdx do
    if p.1 = 0 then throw "no turns"
    out := out ++ [s!"top{n}: while (end{n} - i >= {p.1}) \{"] ++ (← block p s!"goto up{n};" "i") ++ [s!"i += {p.1}; continue;", s!"up{n}: end{n + 1} = i + {p.1}; goto level{n + 1};", "}",
      s!"if (i == end{n}) {back n}", s!"end{n + 1} = end{n};", s!"level{n + 1}:;"]
  match l.early, l.parts.getLast? with
  | true, some p =>
    out := out ++ [s!"if (i != end{levels} && end{levels} - i <= {p.1} && end{levels} - lo >= {p.1}) \{"] ++ (← block p "goto plain;" s!"end{levels} - {p.1}")
      ++ [s!"i = end{levels}; {back levels}", "}"]
  | _, _ => pure ()
  out := out ++ [s!"plain: for (; i < end{levels}; i++) \{"] ++ (← lines Γ (fun a => s!"\{ at_ = {a + 2}; goto done; }") {} l.body) ++ ["}", back levels]
  let params := ["u64 i", "u64 n"] ++ (← all.mapM fun x => return s!"{← ctype (Γ.var x)} *v{x}_")
    ++ (← (List.range mems).mapM fun p => do element (Γ.mem p); return s!"u{Γ.mem p}_ *restrict m{p}, u64 len{p}") ++ [s!"{← ctype Γ.ret} *ret"]
  let first := if l.first = 0 then [] else
    [s!"{(List.range levels).foldl (fun s n => s ++ s!"end{n + 1} = ") ""}n < {l.first} ? i + n : i + {l.first}; goto plain;"]
  return "\n".intercalate ([s!"static INLINE u32 {name}({list params}) \{", "const u64 lo = i, none_ = (u64)NOTHING_;", "u32 at_ = 0;",
    s!"u64 {list ((List.range (levels + 1)).map fun n => if n = 0 then "end0 = i + n" else s!"end{n}")};"]
    ++ (← all.mapM fun x => return s!"{← ctype (Γ.var x)} v{x} = *v{x}_;") ++ first ++ out
    ++ ["done:;"] ++ all.map (fun x => s!"*v{x}_ = v{x};") ++ ["return at_;", "}", ""])

end Blocks
