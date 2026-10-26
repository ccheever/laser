import S4Shape.V2.Scan.DecimalLoops

/-!
[inferred] Literal V2 instance of S3's decimal composition; frozen numerical
models and actual interpreter execution remain the boundary.
-- @ref LLP 0002.003#118-s4-the-route — per-instance decimal replay over quoted statements.
-/
namespace S4Shape.V2.ScanProgress.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open ScanDecimal (Loop line admit endpoint endpoint_spec endpoint_unique fractionEnd fractionOK numberEnd exponentOK exponentBegin signOK markerOK)
open S4Shape.V2.IdentProof
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

variable {c : Config} {flow : Flow} {e : Hoare.Symbolic.Env} {name : Name} {n : Nat}

private def loopName : Stmt → Nat | .while _ _ ann _ => ann.site.line | _ => 0
 theorem loopCode_injective : Function.Injective loopCode := by
  intro k l eq
  have names := congrArg loopName eq
  have code (q : Loop) : loopName (loopCode q) = line q := by cases q <;> rfl
  rw [code,code] at names
  cases k <;> cases l <;> first | rfl | (simp [line] at names)

noncomputable def selectLoop (s : Stmt) : Option Loop := by
  classical
  exact if s = loopCode .whole then some .whole
    else if s = loopCode .fraction then some .fraction
    else if s = loopCode .exponent then some .exponent else none

 theorem selectLoop_code (k : Loop) : selectLoop (loopCode k) = some k := by
  classical
  have ne (k l : Loop) (different : k ≠ l) : loopCode k ≠ loopCode l := fun h => different (loopCode_injective h)
  have fw := ne .fraction .whole (by decide)
  have ew := ne .exponent .whole (by decide)
  have ef := ne .exponent .fraction (by decide)
  cases k <;> simp [selectLoop,fw,ew,ef]

 theorem selectLoop_sound (h : selectLoop s = some k) : s = loopCode k := by
  classical
  unfold selectLoop at h
  split at h
  · cases h; assumption
  · split at h
    · cases h; assumption
    · split at h
      · cases h; assumption
      · contradiction

def sizeRead (e : Hoare.Symbolic.Env) (name : Name) : EvalM Nat :=
  match Symbolic.read e name with
  | .ok (.bits .w64 x) => .ok x.toNat
  | _ => .error "decimal loop requires a size local"

 theorem sizeRead_sound (h : sizeRead e name = .ok n) (agree : Agrees c.frame c.state e) :
    c.frame.read c.state name = .ok (u64 n) := by
  unfold sizeRead at h
  cases read : Symbolic.read e name with
  | error msg => simp only [read] at h; contradiction
  | ok v =>
    cases v with
    | bits w x =>
      cases w <;> simp only [read] at h
      all_goals first | contradiction | (cases h; simpa [u64,Width.bits,BitVec.ofNat_toNat,BitVec.setWidth_eq] using agree _ _ read)
    | _ => simp only [read] at h; contradiction

 theorem read_cons (e : Hoare.Symbolic.Env) (n m : Name) (v : Value) :
    Symbolic.read ((n,v)::e) m = if n = m then .ok v else Symbolic.read e m := by
  by_cases h : n = m
  · subst m; simp [Symbolic.read,Option.toExcept]
  · have ne : (n == m) = false := by simpa using h
    simp [Symbolic.read,List.find?,Option.toExcept,h,ne]

 theorem read_filter_keep (e : Hoare.Symbolic.Env) (n : Name) :
    Symbolic.read (e.filter (fun nv => decide (nv.1 ∈ keep))) n =
      if n ∈ keep then Symbolic.read e n else .error "symbolic read not supplied" := by
  induction e with
  | nil => simp [Symbolic.read,Option.toExcept]
  | cons nv e ih =>
    rcases nv with ⟨name,value⟩
    by_cases hk : name ∈ keep <;> by_cases hn : n ∈ keep <;> by_cases he : name = n <;>
      simp [List.filter_cons,hk,hn,he,read_cons,ih] at *

def loopOutput (e : Hoare.Symbolic.Env) (next : Nat) : Hoare.Symbolic.Env :=
  ("i@1393",u64 next) :: e.filter (fun nv => decide (nv.1 ∈ keep))

noncomputable def loopAtom (a : EntryInput) (m : Mem) (e : Hoare.Symbolic.Env) (s : Stmt) : EvalM (Hoare.Symbolic.Env × Flow) := do
  let _ ← (selectLoop s).toExcept "not a frozen decimal loop"
  let cursor ← sizeRead e "i@1393"
  let finish ← sizeRead e "end@1289"
  if cursor ≤ finish ∧ finish ≤ a.n then
    pure (loopOutput e (endpoint a m cursor finish),.normal)
  else throw "decimal loop bounds not supplied"

 theorem loopAtom_code (k : Loop) : loopAtom a m e (loopCode k) = (do
    let cursor ← sizeRead e "i@1393"
    let finish ← sizeRead e "end@1289"
    if cursor ≤ finish ∧ finish ≤ a.n then
      pure (loopOutput e (endpoint a m cursor finish),.normal)
    else throw "decimal loop bounds not supplied") := by
  simp only [loopAtom,selectLoop_code,Option.toExcept,Bind.bind,Except.bind]

 theorem loopAtom_sound (a : EntryInput) (c : Config) (e e' : Hoare.Symbolic.Env) (s : Stmt)
    (shape : c.frame.bindings.map (·.decl) = shapeScan.locals)
    (distinct : CellDistinct c.frame) (src : VSource a c) (agree : Agrees c.frame c.state e)
    (run : loopAtom a c.state.mem e s = .ok (e',flow)) :
    ∃ t, Checked shapeProgram a s c flow.exit flow.values t ∧ t.frame = c.frame ∧
      ReadEffect keep c.frame c.state t.state ∧ Agrees t.frame t.state e' ∧ ExitStack flow c t := by
  have selected : ∃ k, selectLoop s = some k := by
    cases h : selectLoop s with
    | none => simp [loopAtom,h,Option.toExcept,Bind.bind,Except.bind] at run
    | some k => exact ⟨k,rfl⟩
  obtain ⟨k,hk⟩ := selected
  have same := selectLoop_sound hk
  subst s
  rw [loopAtom_code] at run
  rcases (bind_ok (x := sizeRead e "i@1393")).mp run with ⟨cursor,hcursor,run⟩
  rcases (bind_ok (x := sizeRead e "end@1289")).mp run with ⟨finish,hfinish,run⟩
  by_cases bounds : cursor ≤ finish ∧ finish ≤ a.n
  · simp only [bounds,↓reduceIte,Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
    rcases run with ⟨rfl,rfl⟩
    have cursorRead := sizeRead_sound (c := c) hcursor agree
    have finishRead := sizeRead_sound (c := c) hfinish agree
    have facts : Facts a c cursor finish := ⟨shape,distinct,src,by
      intro nv member
      simp only [env,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl
      · exact cursorRead
      · exact finishRead⟩
    obtain ⟨t,path,frame,effect,read⟩ := digit_loop_exact k a c cursor finish facts bounds.1 bounds.2
    refine ⟨t,path,frame,effect,?_,trivial⟩
    intro name value input
    simp only [loopOutput,read_cons] at input
    split at input
    · next h => subst name; cases input; exact read
    · rw [read_filter_keep] at input
      split at input
      · next member =>
        rw [frame]
        have preserved : c.frame.read t.state name = c.frame.read c.state name :=
          effect.1.2.2.2.2.2 name member
        exact preserved.trans (agree _ _ input)
      · contradiction
  · simp only [bounds,↓reduceIte] at run
    contradiction

#print axioms loopAtom_sound
end S4Shape.V2.ScanProgress.Decimal
