import Validator.Showcase.LexerCore.ScanQuotedColor.RoutePaths

/-!
[inferred] Carry the captured source byte, token start and diagnostic column through scalar routing.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — complete candidate setup.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

def Held (c : Config) (byte cursor finish base : Nat) : Prop :=
  Inputs c [("c@1484",u8 byte),("begin@1610",u64 cursor),("end@1289",u64 finish),
    ("bad_col@1360",u32 (cursor-base+1))]

theorem held_of_local (held : Held c byte cursor finish base)
    (frame : t.frame = c.frame) (effect : LocalEffect c.frame routeKeep c.state t.state) :
    Held t byte cursor finish base := by
  apply held.congr frame
  intro name value member
  rw [frame]
  exact effect.2.2.2.2.2 name (by
    simp only [List.mem_cons,List.mem_nil_iff,or_false,Prod.mk.injEq] at member
    rcases member with ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ <;> simp [routeKeep,scanKeep,scanReadonly])

theorem front_column (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available byte : Nat) (rest : List Task)
    (ready : BodyReady a initial current start finish cursor available rest c)
    (selected : QuotedColor byte) (byteEq : byteAt a c.state.mem cursor = byte) :
    ∃ t, Path a initial start finish {c with todo := .stmt body :: c.todo} t ∧
      LiveFrame LaserFragment.fn_934 t ∧ ScanInvariant a t initial current start finish cursor available ∧
      Held t byte cursor finish initial.base ∧ t.todo = .stmt bodyRightTail :: c.todo := by
  rcases ready with ⟨live,inv,flags,bounds,endRead,inside,nonspace,noncomment,markerEq⟩
  let d0 := {c with todo := .stmt body :: c.todo}
  let d1 := {c with todo := .stmt (.seq front bodyLeftTail) :: .stmt bodyRightTail :: c.todo}
  have p1 : Path a initial start finish d0 d1 := seq_path (Split.live_todo live _) (by rfl)
  let d2 := {c with todo := .stmt front :: .stmt bodyLeftTail :: .stmt bodyRightTail :: c.todo}
  have p2 : Path a initial start finish d1 d2 := seq_path (Split.live_todo live _) rfl
  let f := {c with todo := .stmt bodyLeftTail :: .stmt bodyRightTail :: c.todo}
  obtain ⟨r,frontPath,liveR,invR,effR,frontReads⟩ := front_checked a f initial current start finish cursor available byte
    (Split.live_todo live _) inv endRead inside selected byteEq
  have pathF : Path a initial start finish d2 r := checked_path frontPath effR (by simp)
  have endR : Inputs r [("end@1289",u64 finish)] := by
    intro nv hn
    simp only [List.mem_singleton] at hn
    subst nv
    exact (effR.2.2.2.2.2.2.2.1 "end@1289" (by simp [LaserFragment.fn_934,paramNames]) (by simp)).trans
      (endRead ("end@1289",u64 finish) (by simp))
  let col := {r with todo := .stmt bodyRightTail :: c.todo}
  obtain ⟨t,columnPath,liveT,invT,effT,badT,heldT⟩ := column_checked (byte := byte) a col initial current
    start finish cursor available (Split.live_todo liveR _) invR bounds.2
    (fun nv hn => frontReads nv (by simp only [List.mem_cons,List.mem_nil_iff,or_false] at hn; rcases hn with rfl | rfl <;> simp))
    (fun nv hn => frontReads nv (by simp only [List.mem_cons,List.mem_nil_iff,or_false] at hn; rcases hn with rfl | rfl <;> simp))
  have rt : r.todo = .stmt bodyLeftTail :: .stmt bodyRightTail :: c.todo := by cases frontPath.segment <;> assumption
  have pathC : Path a initial start finish r t := by
    have path := checked_path (initial := initial) (start := start) (finish := finish) columnPath effT (by simp [scanMutable])
    simpa only [col,Split.restore_todo rt] using path
  have baseEq : current.base = initial.base := invR.2.2.2.2.2.2.2.2.2.1
  have held : Held t byte cursor finish initial.base := by
    intro nv hn
    simp only [Held,List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl | rfl | rfl
    · exact heldT ("c@1484",u8 byte) (by simp)
    · exact heldT ("begin@1610",u64 cursor) (by simp)
    · exact (effT.2.2.2.2.2.2.2.1 "end@1289" (by simp [LaserFragment.fn_934,paramNames]) (by simp)).trans
        (endR ("end@1289",u64 finish) (by simp))
    · rw [←baseEq]
      exact badT ("bad_col@1360",u32 (cursor-current.base+1)) (by simp)
  have todo : t.todo = .stmt bodyRightTail :: c.todo := by cases columnPath.segment <;> assumption
  exact ⟨t,p1.trans (p2.trans (pathF.trans pathC)),liveT,invT,held,todo⟩

#print axioms front_column
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
