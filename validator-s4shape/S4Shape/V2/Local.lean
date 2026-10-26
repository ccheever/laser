import S4Shape.Local
import S4Shape.V2.Program

-- @ref LLP 0002.003#118-s4-the-route — retain the exact session-1 local relation for the table-free program.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

def PoolsReady (a : EntryInput) (c : Config) : Prop :=
  ∀ pool ∈ shapeProgram.constants,
    ∃ placement, a.pools.find? (·.name == pool.name) = some placement ∧
      c.frame.buffer pool.name = .ok ⟨pool.name, pool.name, .constant,
        placement.base, pool.bytes.length, "u8", false⟩ ∧
      ∀ j, j < pool.bytes.length →
        c.state.mem (placement.base + BitVec.ofNat 64 j) = pool.bytes[j]! ∧
        c.state.initialized (placement.base + BitVec.ofNat 64 j) = true

/-- Exact local relation from session 1, instantiated at V2. -/
def FunctionRefines (fn vn : Function) (P : EntryInput → Config → Prop)
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name) : Prop :=
  ∀ af av c d, P af c → ∀ entries : EntryPair fn vn (Public af) c d,
    FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem →
    InputContract shapeProgram av d.state.mem → PoolsReady av d →
    ∃ vs t u n k,
      Segment lexerS3 fn.body c .returned vs t n ∧
      Segment shapeProgram vn.body d .returned vs u k ∧
      AccessSafe lexerS3 af n { c with todo := .stmt fn.body :: c.todo } ∧
      AccessSafe shapeProgram av k { d with todo := .stmt vn.body :: d.todo } ∧
      ImmutablePreserved lexerS3 af c.state.mem t.state.mem ∧
      ImmutablePreserved shapeProgram av d.state.mem u.state.mem ∧
      ExitPair fn vn (Public af) (writes af c) mutable c d entries t u

def EmitRefines : Prop := FunctionRefines LaserFragment.fn_933 shapeEmit EmitPre
  (fun a c => TokenRange a (localNat c "s@989.ntok") (if localNat c "s@989.nref" = 0 then 1 else 0))
  ["s@989.ntok"]

def IdentRefines : Prop := FunctionRefines LaserFragment.fn_945 shapeIdent IdentPre
  (fun _ _ _ => False) []

def ScanRefines : Prop := FunctionRefines LaserFragment.fn_934 shapeScan ScanPre
  (fun a c => scanWrites a
    ⟨localNat c "s@1319.ntok", localNat c "s@1319.nref", localNat c "s@1319.depth",
      localNat c "s@1319.line", localNat c "s@1319.base", localNat c "s@1319.seen",
      localNat c "s@1319.first", localNat c "s@1319.second"⟩
    (localNat c "start@1300") (localNat c "end@1289")) scanMutable

/-- The root additionally includes the actual return and checked observation,
not only the scope-local segment used for helpers. -/
def RootRefines : Prop :=
  ∀ af av c d, RootPre af c →
    ∀ entries : EntryPair LaserFragment.fn_935 shapeRoot (Public af) c d,
    FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem →
    InputContract shapeProgram av d.state.mem → PoolsReady av d →
    d.todo = [.stmt shapeRoot.body] →
    ∃ vs t u nf nv observation,
      run lexerS3 nf c = t ∧ run shapeProgram nv d = u ∧
      t.outcome = .returned vs ∧ u.outcome = .returned vs ∧
      observeResult af t = some observation ∧ observeResult av u = some observation ∧
      AccessSafe lexerS3 af nf c ∧ AccessSafe shapeProgram av nv d ∧
      ImmutablePreserved lexerS3 af c.state.mem t.config.state.mem ∧
      ImmutablePreserved shapeProgram av d.state.mem u.config.state.mem ∧
      ExitPair LaserFragment.fn_935 shapeRoot (Public af) (rootWrites af) [] c d entries t.config u.config

end S4Shape.V2
