import S4Shape.V2.FunctionSplit
import S4Shape.Effects

/-!
[inferred] Program-parametric versions of the existing local rows. The frozen
side, entry predicates, public regions and cell relation are unchanged.
-- @ref LLP 0002.003#118-s4-the-route — reuse function-local refinement across separately constructed variants.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

structure SameInterface (q : Program) : Prop where
  layouts : q.layouts = lexerS3.layouts
  constants : q.constants = lexerS3.constants
  entry : q.entry = lexerS3.entry

def PoolsReady (q : Program) (a : EntryInput) (c : Config) : Prop :=
  ∀ pool ∈ q.constants,
    ∃ placement, a.pools.find? (·.name == pool.name) = some placement ∧
      c.frame.buffer pool.name = .ok ⟨pool.name, pool.name, .constant,
        placement.base, pool.bytes.length, "u8", false⟩ ∧
      ∀ j, j < pool.bytes.length →
        c.state.mem (placement.base + BitVec.ofNat 64 j) = pool.bytes[j]! ∧
        c.state.initialized (placement.base + BitVec.ofNat 64 j) = true

def FunctionRefines (q : Program) (fn vn : Function) (P : EntryInput → Config → Prop)
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name) : Prop :=
  ∀ af av c d, P af c → ∀ entries : EntryPair fn vn (Public af) c d,
    FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem →
    InputContract q av d.state.mem → PoolsReady q av d →
    ∃ vs t u n k,
      Segment lexerS3 fn.body c .returned vs t n ∧
      Segment q vn.body d .returned vs u k ∧
      AccessSafe lexerS3 af n { c with todo := .stmt fn.body :: c.todo } ∧
      AccessSafe q av k { d with todo := .stmt vn.body :: d.todo } ∧
      ImmutablePreserved lexerS3 af c.state.mem t.state.mem ∧
      ImmutablePreserved q av d.state.mem u.state.mem ∧
      ExitPair fn vn (Public af) (writes af c) mutable c d entries t u

def AtEntries (q : Program) (fn vn : Function) (P : EntryInput → Config → Prop)
    (Q : ∀ (af av : EntryInput) (c d : Config), EntryPair fn vn (Public af) c d → Prop) : Prop :=
  ∀ af av c d, P af c → ∀ entries : EntryPair fn vn (Public af) c d,
    FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem →
    InputContract q av d.state.mem → PoolsReady q av d → Q af av c d entries

def EmitRefines (q : Program) (emit : Function) : Prop :=
  FunctionRefines q LaserFragment.fn_933 emit EmitPre emitWrites ["s@989.ntok"]

def IdentRefines (q : Program) (ident : Function) : Prop :=
  FunctionRefines q LaserFragment.fn_945 ident IdentPre (fun _ _ _ => False) []

def VendorPre (a : EntryInput) (c : Config) : Prop :=
  ∃ start limit : Nat, Entry LaserFragment.fn_949 c c ∧ Source a c ∧
    start ≤ limit ∧ limit ≤ a.n ∧
    Inputs c [("start@3890",u64 start),("limit@3903",u64 limit)]

def VendorRefines (q : Program) : Prop :=
  FunctionRefines q LaserFragment.fn_949 LaserFragment.fn_949 VendorPre
    (fun _ _ _ => False) []

def ScanRefines (q : Program) (scan : Function) : Prop :=
  FunctionRefines q LaserFragment.fn_934 scan ScanPre scanWritesFor scanMutable

/-- A local root row; the actual root return/observation is a separate row. -/
def RootFunctionRefines (q : Program) (root : Function) : Prop :=
  FunctionRefines q LaserFragment.fn_935 root RootPre (fun a _ => rootWrites a) []

/-- Actual root execution, including checked observation and the explicit
pending-body premise of the repaired V2 interface. -/
def RootRefines (q : Program) (root : Function) : Prop :=
  ∀ af av c d, RootPre af c →
    ∀ entries : EntryPair LaserFragment.fn_935 root (Public af) c d,
    FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem →
    InputContract q av d.state.mem → PoolsReady q av d →
    d.todo = [.stmt root.body] →
    ∃ vs t u nf nv observation,
      run lexerS3 nf c = t ∧ run q nv d = u ∧
      t.outcome = .returned vs ∧ u.outcome = .returned vs ∧
      observeResult af t = some observation ∧ observeResult av u = some observation ∧
      AccessSafe lexerS3 af nf c ∧ AccessSafe q av nv d ∧
      ImmutablePreserved lexerS3 af c.state.mem t.config.state.mem ∧
      ImmutablePreserved q av d.state.mem u.config.state.mem ∧
      ExitPair LaserFragment.fn_935 root (Public af) (rootWrites af) [] c d entries t.config u.config

theorem poolsReady_v2 : PoolsReady V2.shapeProgram = V2.PoolsReady := rfl

theorem functionRefines_v2 : FunctionRefines V2.shapeProgram = V2.FunctionRefines := rfl

theorem atEntries_v2 : AtEntries V2.shapeProgram = V2.AtEntries := rfl

theorem emitRefines_v2 : EmitRefines V2.shapeProgram V2.shapeEmit = V2.EmitRefines := rfl

theorem identRefines_v2 : IdentRefines V2.shapeProgram V2.shapeIdent = V2.IdentRefines := rfl

theorem scanRefines_v2 : ScanRefines V2.shapeProgram V2.shapeScan = V2.ScanRefines := rfl

theorem rootRefines_v2 : RootRefines V2.shapeProgram V2.shapeRoot = V2.RootRefines := rfl

#print axioms functionRefines_v2
#print axioms emitRefines_v2
#print axioms identRefines_v2
#print axioms scanRefines_v2
#print axioms rootRefines_v2
end S4Shape.Callee
