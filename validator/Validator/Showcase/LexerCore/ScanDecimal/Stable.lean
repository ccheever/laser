import Validator.Showcase.LexerCore.ScanDecimal.Stages
import Validator.Showcase.LexerCore.ScanLocal
import Validator.Showcase.LexerCore.ScanDecimal.Fraction

/-!
[inferred] Scalar suffixes protect the cursor and token coordinates explicitly.
The resulting paths preserve the scan invariant at its internal numeric cursor.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — stable overflow and kind-assignment paths.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanDecimal
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false

def stableKeep : List Name := Scan.scanKeep ++ ["begin@1610","exponent@2293"]
def stableExec (a : EntryInput) (m : Mem) (e : Env) (s : Stmt) : EvalM (Env × Flow) :=
  execControl (controlReadAtom LaserFragment.fn_934.locals stableKeep (Scan.sourceLengths a)
    (byteFetch "b" a.source (a.n+64) m)) LaserFragment.fn_934.locals stableKeep (Scan.sourceLengths a) e s

def tokenEnv (begin next finish base : Nat) : Env :=
  numberEnv begin next finish ++ [("bad_col@1360",u32 (begin-base+1))]

 theorem token_stable_names (nv : Name × Value) (member : nv ∈ tokenEnv begin next finish base) : nv.1 ∈ stableKeep := by
  simp only [tokenEnv,numberEnv,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with (rfl | rfl | rfl) | rfl <;> simp [stableKeep,Scan.scanKeep,Scan.scanReadonly]

 theorem stable_stage (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (pending : c.todo = .stmt stmt :: tail) (inputs : Inputs c e)
    (run : stableExec a c.state.mem e stmt = .ok (e',.normal)) :
    ∃ t, ScanSplit.Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧ t.todo = tail ∧
      t.frame = c.frame ∧ ReadEffect stableKeep c.frame c.state t.state ∧ Agrees t.frame t.state e' := by
  obtain ⟨t,path,after,todo,frame,effect,agree⟩ := finite_stage (initial := initial) (start := start) (finish := finish) live inv.1 pending inputs run (by
    intro name member immutable
    exact List.mem_append_left _ (List.mem_append_left _ (readonly_names name member immutable)))
  have iInput : Inputs c [("i@1393",u64 cursor)] := by
    intro nv member; have eq := List.mem_singleton.mp member; subst nv
    exact invariant_inputs inv _ (by simp)
  have iAfter := preserved_inputs frame effect iInput (by
    intro nv member; have eq := List.mem_singleton.mp member; subst nv
    simp [stableKeep,Scan.scanKeep])
  have tInv := invariant_after_read inv frame effect
    (fun _ member => List.mem_append_left _ (List.mem_append_left _ member))
    (Nat.le_refl _) (invariant_bounds inv).2.1 (iAfter ("i@1393",u64 cursor) (by simp))
  exact ⟨t,path,after,tInv,todo,frame,effect,agree⟩

end Validator.Showcase.FragmentV1.Lexer.ScanDecimal
