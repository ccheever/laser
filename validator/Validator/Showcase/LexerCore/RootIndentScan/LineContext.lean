import Validator.Showcase.LexerCore.RootIndentScan.RegionTransport
import Validator.Showcase.LexerCore.RootIndentScan.StoreEffect
import Validator.Showcase.LexerCore.RootIndentScan.ScanTail

/-!
[inferred] The common line facts and saved snapshot persist through checked
indentation operations; live-stack charge is proved separately by each arm.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — frame and region transport at indentation boundaries.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules
variable {c t : Config}
set_option maxRecDepth 65536
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

def carryNames : List Name := ["pos@5780","end@5725","next@5638","tab@5805","consumed@5293",
  "saved_count@6571","saved_depth@6599"]

structure LineContext (a : EntryInput) (c : Config) (l : Line) (s : LexState) (count savedDepth : Nat) : Prop where
  facts : LineFacts a c l
  current : Current a c s count
  saved : SavedSnapshot a c l.header.count savedDepth s.base
  nref : s.nref = l.header.s.nref
  line : s.line = l.header.s.line+1
  base : s.base = l.header.s.base
  depth : s.depth = savedDepth
  depthBound : savedDepth ≤ s.base

theorem context_of_ready (ready : SnapshotReady a c l s savedDepth) :
    LineContext a c l s l.header.count savedDepth :=
  ⟨ready.1,ready.2.1,ready.2.2.2.2.2.2.2.2.2.1,ready.2.2.1,ready.2.2.2.1,
    ready.2.2.2.2.1,ready.2.2.2.2.2.1,ready.2.2.2.2.2.2.1⟩

theorem current_effect (before : Current a c s count) (effect : Effect LaserFragment.fn_935 c t writes)
    (immutable : ImmutablePreserved lexerS3 a c.state.mem t.state.mem) (bounded : after.Bounded a)
    (inputs : Inputs t (after.values "s@5117" ++ [("count@5214",u64 newCount)]))
    (tokens : TokenPrefix a t after.ntok) (refusals : RefusalPrefix a t after.nref) :
    Current a t after newCount := by
  have constants : Inputs t [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)] := by
    intro nv member
    rw [effect.2.2.2.2.2.2.2.1 nv.1 (by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl <;> simp [LaserFragment.fn_935,paramNames]) (by simp)]
    exact before.2.2.2.2.1 nv (by simp only [List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl <;> simp)
  have allInputs : Inputs t (after.values "s@5117" ++ [("count@5214",u64 newCount),
      ("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)]) := by
    simpa only [List.append_assoc,List.cons_append,List.nil_append] using inputs.join constants
  exact ⟨⟨context_of_immutable before.1.1 effect.1 effect.2.2.2.2.2.1 immutable,
      by simpa only [effect.1] using before.1.2⟩,
    Split.live_after before.2.1 effect,effect.2.1.trans before.2.2.1,bounded,allInputs,tokens,refusals⟩

theorem LineContext.move (before : LineContext a c l s count savedDepth)
    (path : Path a c t) (current : Current a t after newCount)
    (nref : after.nref = s.nref) (line : after.line = s.line) (base : after.base = s.base)
    (depth : after.depth = s.depth) (savedMemory : RegionMemory (savedRegion a) c t)
    (reads : ∀ name ∈ carryNames, t.frame.read t.state name = c.frame.read c.state name) :
    LineContext a t l after newCount savedDepth := by
  rcases before.facts with ⟨header,inside,basePos,posFinish,finishNext,nextBound,advance,nonspace,noncomment,lineInputs⟩
  let source : Region := ⟨"b",.source,a.source,a.n+64,1,false⟩
  have sourceMember : source ∈ entryRegions lexerS3 a := List.mem_cons_self
  have bytes (i : Nat) (bound : i < a.n+64) : byteAt a t.state.mem i = byteAt a c.state.mem i := by
    apply congrArg BitVec.toNat
    exact path.immutable source sourceMember rfl _
      (region_contains_byte source (region_nowrap before.current.1 source sourceMember) i bound)
  have movedInputs (xs : List (Name × Value)) (inputs : Inputs c xs)
      (names : ∀ nv ∈ xs, nv.1 ∈ carryNames) : Inputs t xs := by
    intro nv member; rw [reads nv.1 (names nv member)]; exact inputs nv member
  have facts : LineFacts a t l :=
    ⟨header,inside,basePos,posFinish,finishNext,nextBound,advance,
      by simpa only [bytes l.pos (by omega)] using nonspace,
      by simpa only [bytes l.pos (by omega),bytes (l.pos+1) (by omega)] using noncomment,
      movedInputs _ lineInputs (by simp [carryNames])⟩
  have saved : SavedSnapshot a t l.header.count savedDepth after.base := by
    refine ⟨?_,by rw [base]; exact before.depthBound,
      movedInputs _ before.saved.2.2 (by simp [carryNames])⟩
    rw [base]
    simpa only [savedRegion] using region_stack before.current.1 savedMemory (saved_region_member a) rfl
      path.effect.2.2.2.2.2.1 before.saved.1
  exact ⟨facts,current,saved,nref.trans before.nref,line.trans before.line,base.trans before.base,
    depth.trans before.depth,by rw [base]; exact before.depthBound⟩

theorem carry_read_effect (effect : ReadEffect readonly c.frame c.state t.state) (frame : t.frame = c.frame)
    (protectedNames : ∀ name ∈ carryNames, name ∈ readonly) :
    ∀ name ∈ carryNames, t.frame.read t.state name = c.frame.read c.state name := by
  intro name member; rw [frame]; exact effect.1.2.2.2.2.2 name (protectedNames name member)

theorem carry_store_relation (rel : Hoare.StoreRelation c readonly t.frame t.state model)
    (protectedNames : ∀ name ∈ carryNames, name ∈ readonly) :
    ∀ name ∈ carryNames, t.frame.read t.state name = c.frame.read c.state name := by
  intro name member
  have same := rel.2.1.2.2.2.2.2 name (protectedNames name member)
  change t.frame.read t.state name = t.frame.read c.state name at same
  simpa only [rel.1] using same

#print axioms LineContext.move
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
