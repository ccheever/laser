import STune.ValueSound
import STune.Split.Memory.Boolean

/-!
[inferred] Ordinary-register replay follows actual callees and every call
continuation. All ordinary bytes are retained; only link words use distinct
code-address interpretations. The proposal is checked independently below.
-- @ref LLP 0002.003#34-producers — remove call-summary assumptions from the memory replay.
-/
namespace STune.Split.Memory.ScalarReplay
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions Certificate Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

structure Site where
  source : List Nat
  target : List Nat
  next : List Nat
  deriving Repr, Inhabited

deriving instance ToExpr for Site

syntax (name := scalarDemandSnapshot) "memory_scalar_demand%" : term
open Meta Elab Term in
@[term_elab scalarDemandSnapshot] unsafe def elabScalarDemandSnapshot : TermElab := fun _ _ => do
  let json ← IO.ofExcept (Json.parse (← IO.FS.readFile "STune/Split/Memory/raw/scalar-demand-all.json"))
  let source ← IO.ofExcept (json.getObjValAs? (Array (List Nat)) "source")
  let target ← IO.ofExcept (json.getObjValAs? (Array (List Nat)) "target")
  let next ← IO.ofExcept (json.getObjValAs? (Array (List Nat)) "next")
  let rows := source.zipIdx.map fun (live,index) => Site.mk live (target[index]?.getD []) (next[index]?.getD [])
  return toExpr ((Array.range ((rows.size+63)/64)).map fun b => rows.extract (64*b) (64*(b+1)))

def demands : Array (Array Site) := memory_scalar_demand%
def site (index : Nat) : Site := (demands[index/64]?.getD #[])[index%64]?.getD default

abbrev Pair := STune.Symbolic.Pair
abbrev Values := Nat → SClean.Expressions.Term
abbrev atom := SClean.Symbolic.atom

def initial (block : Block) : Pair :=
  let first := site block.start
  let common := fun q => q = 30 ∨ q = 33 ∨ (q ∈ first.source ∧ q ∈ first.target)
  let flags := if block.flagsEqual then atom 0 0 32 else atom 1 0 32
  let value := fun q => match block.claims.find? (fun claim => claim.1 == q) with
    | none => atom 0 0 q
    | some claim => Symbolic.norm (.select .x64 .csinc (BitVec.ofNat 4 claim.2)) zero zero zero flags
  ⟨fun q => if q = 32 then atom 0 0 32 else value q,
   fun q => if q = 32 then flags else if common q then value q else atom 1 0 q⟩

def cache (values : Values) : Values :=
  let low := (Array.range 34).map values
  fun q => if h : q < 34 then low[q]'(by simpa only [low,Array.size_map,Array.size_range] using h) else values q

theorem cache_eq (values : Values) : cache values = values := by
  funext q
  unfold cache
  split
  · simp only [Array.getElem_map,Array.getElem_range]
  · rfl

structure Snapshot where
  source : Array SClean.Expressions.Term
  target : Array SClean.Expressions.Term

def snapshot (values : Pair) : Snapshot :=
  ⟨(Array.range 34).map (fun q => Boolean.canonical (values.source q)),
   (Array.range 34).map (fun q => Boolean.canonical (values.target q))⟩

def interpret (values : Snapshot) : Pair :=
  ⟨fun q => values.source[q]?.getD zero,fun q => values.target[q]?.getD zero⟩

def tracePrefix (block : Block) (count : Nat) : Option Snapshot :=
  (List.range count).foldlM (fun values offset => do
    let next ← Symbolic.step (block.start+offset) (interpret values)
    pure (snapshot next)) (snapshot (initial block))

def execute (block : Block) : Option Pair :=
  (tracePrefix block (block.stop-block.start)).map interpret

def incoming (block : Block) (values : Pair) : Bool :=
  (!block.flagsEqual || decide (values.source 32 = values.target 32)) &&
  block.claims.all (fun claim => decide (values.source claim.1 =
    Symbolic.norm (.select .x64 .csinc (BitVec.ofNat 4 claim.2)) zero zero zero (values.target 32)))

def output (block : Block) (values : Pair) : Bool :=
  (site (block.stop-1)).next.all (fun index =>
    let live := site index
    (live.source.filter (fun q => q ≠ 32 ∧ q ∈ live.target)).all
      (fun q => decide (values.source q = values.target q)) &&
    match proposal.blocks.find? (fun b => b.start == index) with
    | some next => incoming next values
    | none => false)

def check (block : Block) : Bool :=
  match execute block with | none => false | some values => output block values

end STune.Split.Memory.ScalarReplay
