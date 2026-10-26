import S4Shape.V2.RootMemory.StoreLockstep
import S4Shape.V2.RootMemory.ByteLockstep

-- @ref LLP 0002.003#118-s4-the-route — identify and replay every direct store in the two literal roots, with explicit scalar alignment.
namespace S4Shape.V2.RootMemory.LiteralStores
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules.Symbolic (Sound)
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

structure Store where
  buffer : Name
  index : Expr
  field : Name
  expression : Expr
  check : Check

def Store.stmt (s : Store) : Stmt := .store s.buffer s.index s.field s.expression s.check

/-- A syntactic projection of direct scalar stores, excluding callees. This
does not transform statements or inspect the rewrite generator. -/
def direct : Stmt → List Store
  | .store b i f e check => [⟨b,i,f,e,check⟩]
  | .seq a b => direct a ++ direct b
  | .ite p _ y n => direct p ++ direct y ++ direct n
  | .while p _ _ b => direct p ++ direct b
  | _ => []

def frozen : List Store := direct LaserFragment.fn_935.body
def variant : List Store := direct shapeRoot.body

theorem frozen_count : frozen.length = 19 := rfl
theorem variant_count : variant.length = 19 := rfl

def frozenAt (i : Fin 19) : Store := frozen[i.val]'(by rw [frozen_count]; exact i.isLt)
def variantAt (i : Fin 19) : Store := variant[i.val]'(by rw [variant_count]; exact i.isLt)

def Store.metadata (s : Store) : Name × Name × Check := (s.buffer,s.field,s.check)

/-- All nineteen buffer/field/site triples coincide, in traversal order. -/
theorem metadata : frozen.map Store.metadata = variant.map Store.metadata := rfl

theorem metadata_at (i : Fin 19) : (frozenAt i).metadata = (variantAt i).metadata := by
  have equal := congrArg (fun xs => xs[i.val]?) metadata
  simp only [List.getElem?_map,
    List.getElem?_eq_getElem (show i.val < frozen.length by rw [frozen_count]; exact i.isLt),
    List.getElem?_eq_getElem (show i.val < variant.length by rw [variant_count]; exact i.isLt),
    Option.map_some] at equal
  exact Option.some.inj equal

/-- The precise two scalar obligations left at each direct-store boundary.
Private local names and cell numbers are allowed to differ. -/
def Inputs (i : Fin 19) (c d : Config) : Prop :=
  c.frame.buffer (frozenAt i).buffer = d.frame.buffer (frozenAt i).buffer ∧
  Sound (eval c.frame c.state (frozenAt i).index) (eval d.frame d.state (variantAt i).index) ∧
  Sound (eval c.frame c.state (frozenAt i).expression)
    (eval d.frame d.state (variantAt i).expression)

theorem replay (i : Fin 19) (af : EntryInput) (c d t : Config) (restF restV : List Task)
    (before : PublicEqual visible c d) (inputs : Inputs i c d)
    (todoF : c.todo = .stmt (frozenAt i).stmt :: restF)
    (todoV : d.todo = .stmt (variantAt i).stmt :: restV)
    (next : step lexerS3 c = .next t) (safe : SafeTransition lexerS3 af c.state t.state) :
    ∃ u writes, step shapeProgram d = .next u ∧ PublicEqual visible t u ∧
      ScanMemory.Trace c.state t.state writes ∧ ScanMemory.Trace d.state u.state writes := by
  have buffer : (frozenAt i).buffer = (variantAt i).buffer := congrArg Prod.fst (metadata_at i)
  have field : (frozenAt i).field = (variantAt i).field := congrArg (fun x => x.2.1) (metadata_at i)
  apply StoreLockstep.replay_store af c d t restF restV
    (frozenAt i).buffer (variantAt i).buffer (frozenAt i).field (variantAt i).field
    (frozenAt i).index (variantAt i).index (frozenAt i).expression (variantAt i).expression
    (frozenAt i).check (variantAt i).check before todoF todoV next safe
  · intro b fld addr address
    refine ⟨b,?_⟩
    rw [← buffer,← field]
    exact StoreLockstep.write_address_sound _ _ _ _ inputs.1 inputs.2.1 _ address
  · exact inputs.2.2

/-- The byte-footprint part of a root chunk follows once the frozen store's
extent is known. The replay proof itself supplies the literal next state. -/
theorem chunk (i : Fin 19) (af : EntryInput) (c d t : Config) (restF restV : List Task)
    (before : PublicEqual visible c d) (inputs : Inputs i c d)
    (todoF : c.todo = .stmt (frozenAt i).stmt :: restF)
    (todoV : d.todo = .stmt (variantAt i).stmt :: restV)
    (next : step lexerS3 c = .next t) (safe : SafeTransition lexerS3 af c.state t.state)
    (within : ∀ writes, ScanMemory.Trace c.state t.state writes →
      ScanMemory.WritesWithin allowed writes) :
    ∃ u, Nonempty (ByteLockstep.Chunk allowed c d t u) ∧ PublicEqual visible t u := by
  obtain ⟨u,writes,nextV,bytes,frozen,variant⟩ := replay i af c d t restF restV before inputs todoF todoV next safe
  exact ⟨u,⟨⟨1,by decide,.single next,⟨1,.single nextV,variant.byteEffect (within writes frozen)⟩⟩⟩,bytes⟩

#print axioms metadata
#print axioms replay
#print axioms chunk
end S4Shape.V2.RootMemory.LiteralStores
