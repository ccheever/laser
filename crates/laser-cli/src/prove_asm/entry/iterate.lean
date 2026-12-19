-- @ref LLP 0049.017.012.000#a-cut-in-the-instruction-graph
-- Only numerals and closed constructors cross the Rust/Lean boundary.
structure Cut where
  pc : Nat
  index : Nat
  remaining : Nat
  carried : List (Nat × List Nat)
  keep : List (Nat × Option Nat × Nat)

-- @ref LLP 0049.017.012.000#four-word-registers-at-the-cut
def Cut.physical (c : Cut) := c.carried.flatMap Prod.snd ++ c.keep.map Prod.fst

def Cut.facts (c : Cut) : Group.Facts :=
  let first := 2 + (c.carried.flatMap Prod.snd).length
  c.keep.zipIdx.map fun ((_,base,k),j) => ⟨first+j,base,k⟩

structure RangeCode where
  setup : List Stmt
  iv : Nat
  root : Nat
  body : List Stmt
  result : Term

structure View where
  base : Nat
  edit : Bool
  out : Nat

def viewFor (ps : List Param) (id : Nat) : Option View := do
  let .addr a edit ← (start true 0 ps).lookup id | none
  let [out] := (start false 0 ps).filterMap fun (r, v) =>
    match v with | .out => some r | _ => none
    | none
  guard (ps.countP (fun p => match p with | .view .. => true | _ => false) = 1)
  return ⟨a, edit, out⟩

def arguments (ids : List Nat) : Env :=
  ids.zipIdx.map fun (id,j) => (id, .data (.arg (2+j)))

def setupLocals (env : Env) : List Stmt → Option Env
  | [] => some env
  | .bind id v :: tail => do setupLocals ((id,.data (← v.resolve env)) :: env) tail
  | _ => none

-- The IV and original view come from the checked range. No binding
-- for the remaining machine count or the view length enters this env.
def sourceTrip (p : RangeCode) (edit : Bool) (ids : List Nat)
    (fuel : Nat) (env : Env) (n : Nat) (body : List Stmt) : Option Trip := do
  let fuel+1 := fuel | none
  let s :: tail := body | return .again advance consume (← ids.mapM (datum env))
  match s with
  | .finish _ => none
  | .bind id v =>
    guard (id ≠ p.iv)
    sourceTrip p edit ids fuel ((id,.data (← v.resolve env)) :: env) n tail
  | .load id root i =>
    guard (root = p.root ∧ i = p.iv ∧ id ≠ p.iv)
    let next := (id, Value.data (.sample n)) :: env
    return .read (← datum env i) (← sourceTrip p edit ids fuel next (n+1) tail)
  | .store root i v =>
    guard (edit && root == p.root && i == p.iv)
    return .write (← datum env i) (← v.resolve env) (← sourceTrip p edit ids fuel env n tail)
  | .branch v yes no =>
    return .test (← v.resolve env) (← sourceTrip p edit ids fuel env n (yes ++ tail))
      (← sourceTrip p edit ids fuel env n (no ++ tail))

def counted (ps : List Param) (p : RangeCode) (cut : Cut) : Option Counted := do
  let view ← viewFor ps p.root
  let ids := cut.carried.map Prod.fst
  guard (List.Nodup (p.iv :: p.root :: ids))
  let origin ← setupLocals (start true 0 ps) p.setup
  let values := arguments ids
  let body ← sourceTrip p view.edit ids 257 ((p.iv, .data (.arg 0)) :: values) 0 p.body
  return ⟨← ids.mapM (datum origin), body, ← p.result.resolve values⟩

inductive Code where
  | basic (ins : Instr)
  | quad (op : Quad)
  | bound (lower : Bool) (dst : Nat)
  | indexed (load : Bool) (d base index : Nat)
  deriving DecidableEq

def decodeWord (pc w : Nat) : Option Code := do
  -- Only LO and HS with a nonzero signed word displacement.
  let field := w / 32 % 524288
  if w = 0x54000002 + 32*field ∨ w = 0x54000003 + 32*field then
    return .bound (w % 2 == 1) (← relative pc 19 field)
  if let some op := Quad.decode w then return .quad op
  if let some op := decode pc w then return .basic op
  let d := w % 32
  let a := w / 32 % 32
  let b := w / 65536 % 32
  guard (d < 16 ∧ a < 16 ∧ b < 16)
  let fields := b * 65536 + a * 32 + d
  if w = 0xb8605800 + fields then return .indexed true d a b
  guard (w = 0xb8205800 + fields)
  return .indexed false d a b

def decodeAll (ws : List Nat) := ws.zipIdx.mapM fun (w, i) => decodeWord i w

-- @ref LLP 0049.017.012.002#consecutive-ranges-in-one-entry
-- Keep the original view through the transfer. Each source range
-- independently bounds writes. Results are terminal, in offset order.
def explore (values permit markJumps : Bool) (fields : Nat) (code : Nat → Option Code) (writes : List Nat) (view : View) (target : Nat → Option (Nat × Cut))
    (fuel pc : Nat) (first : Bool) (regs : Env) (n : Nat) (out : List E) (flag : Zero) : Option Trip := do
  if let some (dest,cut) := (if first then none else target pc) then
    guard out.isEmpty
    let .addr a edit ← regs.lookup view.base | none
    guard (a = view.base ∧ edit = view.edit)
    let .out ← regs.lookup view.out | none
    return .again (← datum regs cut.index) (← datum regs cut.remaining)
      (← cut.physical.mapM (datum regs)) dest
  let fuel+1 := fuel | none
  let op ← code pc
  let step := explore values permit markJumps fields code writes view target fuel (pc+1) false
  let next := fun env count result => step env count result flag
  let setReg := fun d v => do
    guard (writes.contains d)
    next (assignReg regs d (.data v)) n out
  let data := fun (word : Bool) d v => setReg d (if word then .clip v else v)
  match op with
  | .quad ins =>
    guard out.isEmpty
    ins.apply writes view.base permit regs n fun env count => next env count []
  | .bound lower dst =>
    guard out.isEmpty
    let .pending _ (some (v,k)) := flag | none
    guard (k > 0)
    let take ← explore values permit markJumps fields code writes view target fuel dst false regs n [] .unset
    let fall ← step regs n [] .unset
    return if lower then .less v k take fall else .less v k fall take
  | .indexed load d a i =>
    guard out.isEmpty
    let .addr base edit ← regs.lookup a | none
    guard (base = view.base)
    let idx ← datum regs i
    if load then
      guard (writes.contains d)
      return .read idx (← next (assignReg regs d (.data (.sample n))) (n+1) [])
    guard (edit && permit)
    return .write idx (← datum regs d) (← next regs n [])
  | .basic ins =>
    match ins with
    | .decision op =>
      guard out.isEmpty
      op.apply writes regs flag Trip.test (fun env z => step env n [] z) values
    | .ret =>
      guard (out.length == fields)
      let x :: xs := out | none
      return .done (← datum regs 0) x xs
    | .jump dst =>
      let body ← explore values permit markJumps fields code writes view target fuel dst false regs n out flag
      -- @ref LLP 0049.017.012.002#independent-edits-under-a-single-loan
      -- A zero-width span at zero is transparent to execution. Keep
      -- it through normalization so exchanges cannot cross a jump.
      return if markJumps then .span (.lit 0) 0 body else body
    | .test r zero dst =>
      guard out.isEmpty
      let v ← datum regs r
      let taken ← explore values permit markJumps fields code writes view target fuel dst false regs n out flag
      let fall ← next regs n out
      return if zero then .test v taken fall else .test v fall taken
    | .imm _ d k => setReg d (.lit k)
    | .copy word d a => data word d (← datum regs a)
    | .offset word op d a k => data word d (.calc op (← datum regs a) (.lit k))
    | .binary word op d a b => data word d (.calc op (← datum regs a) (← datum regs b))
    | .mem load d a i =>
      guard (!load && i == out.length && i < fields)
      let .out ← regs.lookup a | none
      next regs n (out ++ [← datum regs d])

theorem sameExplore (values permit markJumps : Bool) (fields : Nat) (xs : List Code) :
    explore values permit markJumps fields (CodeIndex.read xs) =
      explore values permit markJumps fields (fun i => xs[i]?) :=
  congrArg (explore values permit markJumps fields) (CodeIndex.listRead xs)

def headerEnv (v : View) (cut : Cut) : Option Env := do
  guard (cut.pc > 0)
  let physical := cut.physical
  guard (cut.index < 16 && cut.remaining < 16 && physical.all Quad.valid)
  guard (cut.carried.all fun item => !item.2.isEmpty)
  guard (List.Nodup (v.base :: v.out :: cut.index :: cut.remaining :: physical))
  let kept := [(v.base, Value.addr v.base v.edit), (v.out, .out),
    (cut.index, .data (.arg 0)), (cut.remaining, .data (.arg 1))]
  return kept ++ arguments physical

def cycleFor (values : Bool) (ps : List Param) (root : Nat) (cut : Cut) (writes : List Nat)
    (code : List Code) : Option Cycle := do
  let v ← viewFor ps root
  let regs ← headerEnv v cut
  let walk := explore values true false 1 (CodeIndex.read code) writes v
    (fun pc => if pc == cut.pc then some (0,cut) else none) (min code.length 256)
  return ⟨← walk 0 true (start false 0 ps) 0 [] .unset,
          ← walk cut.pc true regs 0 [] .unset⟩
