import Validator.Showcase.LexerCore.ScanIdentPunct.PunctResult
import Validator.Showcase.LexerCore.ScanIdentPunct.Depth
import Validator.Showcase.LexerCore.ScanIdentPunct.IdentifierPath
import Validator.Showcase.LexerCore.ScanIdentPunct.Carry

/-!
[inferred] Advance and bracket updates execute before the explicit Candidate
join. Only that candidate is passed to the permitted commit callback.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — strict byte charge and bounded bracket depth.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem punct_finish (a : EntryInput) (commit : CommitCorrect a) (c : Config) (initial current : LexState)
    (start finish cursor available code : Nat) (byte : BitVec 8) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (flags : ScanFlags initial current) (bounds : initial.depth ≤ start ∧ initial.base ≤ start)
    (carried : Inputs c (carry byte cursor finish (cursor-initial.base+1)))
    (kindInput : Inputs c [("kind@1773",u32 code)]) (kindBound : code ≤ 41)
    (advance : cursor < cursor+punctStep code) (nextBound : cursor+punctStep code ≤ finish)
    (safe : safeResult .add .unsigned (u64 cursor) (u64 (punctStep code)) 0 9007199254740991 = .ok true)
    (todo : c.todo = .stmt punctuationLast::commitTasks (marker finish cursor rest)) :
    ∃ t, Path a initial start finish c t ∧ Advanced a initial start finish cursor available rest t := by
  have maxInput : a.n ≤ 16777214 := inv.1.1.1.1
  have arithmetic := inv
  obtain ⟨_,_,_,_,ordered,_,finishBound,_,_,_,_,depthCharge,_⟩ := arithmetic
  have depthRoom : current.depth+1 ≤ 16777214 := by have := bounds.1; omega
  let xs : Env := [("kind@1773",u32 code)]
  change c.todo = .stmt punctLast::commitTasks (marker finish cursor rest) at todo
  have p0 := seq_path a c initial start finish punctAdvancePrep punctAdvanceTail
    (commitTasks (marker finish cursor rest)) live (by simpa only [punctLast_shape] using todo)
  let c0 := { c with todo := .stmt punctAdvancePrep::.stmt punctAdvanceTail::commitTasks (marker finish cursor rest) }
  have input : Inputs c0 [("i@1393",u64 cursor),("kind@1773",u32 code)] := by
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact inv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
    · exact kindInput ("kind@1773",u32 code) (by simp)
  obtain ⟨env,exec,has⟩ := punct_advance_prep_exec cursor code kindBound
  obtain ⟨q,pPrep,qLive,qInv,qCarry,qAgree,qTodo⟩ := scalar_carried a c0 initial current start finish cursor available
    (cursor-initial.base+1) byte xs punctAdvancePrep (.stmt punctAdvanceTail::commitTasks (marker finish cursor rest)) _ env
    (Split.live_todo live _) inv (carried.join kindInput) input rfl
    (by simp [Avoids,argsExtra,extra,xs,punctAdvancePrep_shape]) exec
  have prepInputs := inputs_of_agrees qAgree has
  have p1 := seq_path a q initial start finish punctAdd punctDepth (commitTasks (marker finish cursor rest)) qLive
    (by simpa only [punctAdvanceTail_shape] using qTodo)
  let q0 := { q with todo := .stmt punctAdd::.stmt punctDepth::commitTasks (marker finish cursor rest) }
  have addInput : Inputs q0 [("$compoundPlace381",u64 cursor),("$assignmentRhs385",u64 (punctStep code))] := by
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact prepInputs ("$compoundPlace381",u64 cursor) (by simp)
    · exact prepInputs ("$assignmentRhs385",u64 (punctStep code)) (by simp)
  obtain ⟨addEnv,addExec,addHas⟩ := punct_add_exec cursor (punctStep code) safe
  obtain ⟨r,pAdd,rLive,rFrame,rEff,rAgree,rTodo⟩ := pure_path a (postRO++["s@1319.depth","kind@1773"])
    (by intro n hn; exact List.mem_append_left _ (protects_post n hn)) q0 initial start finish punctAdd
    (.stmt punctDepth::commitTasks (marker finish cursor rest)) _ addEnv (Split.live_todo qLive _) (agrees_of_inputs addInput) rfl addExec
  have qFixed : Inputs q0 [("c@1484",.bits .w8 byte),("s@1319.depth",u64 current.depth),("kind@1773",u32 code)] := by
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl | rfl
    · exact qCarry ("c@1484",.bits .w8 byte) (by simp [carry])
    · exact qInv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp [LexState.values])
    · exact prepInputs ("kind@1773",u32 code) (by simp)
  have rFixed := inputs_local qFixed rFrame rEff (by
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl | rfl <;> simp [postRO,extra,scanReadonly])
  have rAdvance : Inputs r [("i@1393",u64 (cursor+punctStep code)),("kind@1773",u32 code)] := by
    have assigned := inputs_of_agrees rAgree addHas
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact assigned ("i@1393",u64 (cursor+punctStep code)) (by simp)
    · exact rFixed ("kind@1773",u32 code) (by simp)
  have p2 := seq_path a r initial start finish punctOpen punctClose (commitTasks (marker finish cursor rest)) rLive
    (by simpa only [punctDepth_shape] using rTodo)
  let r0 := { r with todo := .stmt punctOpen::.stmt punctClose::commitTasks (marker finish cursor rest) }
  let depthRO := postRO++["i@1393","kind@1773"]
  have openInput : Inputs r0 [("c@1484",.bits .w8 byte),("s@1319.depth",u64 current.depth)] := by
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact rFixed ("c@1484",.bits .w8 byte) (by simp)
    · exact rFixed ("s@1319.depth",u64 current.depth) (by simp)
  obtain ⟨openEnv,openExec,openHas⟩ := open_exec byte current.depth depthRoom
  have openRun := (exec_protect ["i@1393","kind@1773"] postRO LaserFragment.fn_934.locals Symbolic.noLengths punctOpen
    (by simp [Avoids,punctOpen_shape,punctOpenPrep_shape,punctOpenYes_shape,punctOk_shape]) _).trans openExec
  obtain ⟨s,pOpen,sLive,sFrame,sEff,sAgree,sTodo⟩ := pure_path a depthRO
    (by intro n hn; exact List.mem_append_left _ (protects_post n hn)) r0 initial start finish punctOpen
    (.stmt punctClose::commitTasks (marker finish cursor rest)) _ openEnv (Split.live_todo rLive _) (agrees_of_inputs openInput) rfl openRun
  have sAdvance := inputs_local rAdvance sFrame sEff (by
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl <;> simp [depthRO])
  have closeInput : Inputs s [("c@1484",.bits .w8 byte),("s@1319.depth",u64 (opened byte current.depth))] := by
    have d := inputs_of_agrees sAgree openHas
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · have x := inputs_local (xs := [("c@1484",.bits .w8 byte)])
        (by intro nv hm; simp only [List.mem_singleton] at hm; subst nv; exact rFixed ("c@1484",.bits .w8 byte) (by simp))
        sFrame sEff (by simp [depthRO,postRO,extra])
      exact x ("c@1484",.bits .w8 byte) (by simp)
    · exact d ("s@1319.depth",u64 (opened byte current.depth)) (by simp)
  obtain ⟨closeEnv,closeExec,closeHas⟩ := close_exec byte (opened byte current.depth)
    (by have h := (depth_bounds byte current.depth).1; omega)
  have closeRun := (exec_protect ["i@1393","kind@1773"] postRO LaserFragment.fn_934.locals Symbolic.noLengths punctClose
    (by simp [Avoids,punctClose_shape,punctClosePrep_shape,punctCloseYes_shape,punctOk_shape]) _).trans closeExec
  obtain ⟨t,pClose,tLive,tFrame,tEff,tAgree,tTodo⟩ := pure_path a depthRO
    (by intro n hn; exact List.mem_append_left _ (protects_post n hn)) s initial start finish punctClose
    (commitTasks (marker finish cursor rest)) _ closeEnv sLive (agrees_of_inputs closeInput) sTodo closeRun
  have tAdvance := inputs_local sAdvance tFrame tEff (by
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl <;> simp [depthRO])
  have tDepth := inputs_of_agrees tAgree closeHas
  have rEff' : LocalEffect q.frame postRO q.state r.state := rEff.restrict (by intro n hn; exact List.mem_append_left _ hn)
  have sEff' : LocalEffect q.frame postRO r.state s.state := by
    simpa only [r0,rFrame,q0] using sEff.restrict (smaller := postRO) (by intro n hn; exact List.mem_append_left _ hn)
  have tEff' : LocalEffect q.frame postRO s.state t.state := by
    simpa only [sFrame,r0,rFrame,q0] using tEff.restrict (smaller := postRO) (by intro n hn; exact List.mem_append_left _ hn)
  have frame : t.frame = q.frame := tFrame.trans (sFrame.trans rFrame)
  have newReads : Inputs t [("i@1393",u64 (cursor+punctStep code)),("kind@1773",u32 code),
      ("s@1319.depth",u64 (closed byte (opened byte current.depth)))] := by
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl | rfl
    · exact tAdvance ("i@1393",u64 (cursor+punctStep code)) (by simp)
    · exact tAdvance ("kind@1773",u32 code) (by simp)
    · exact tDepth ("s@1319.depth",u64 (closed byte (opened byte current.depth))) (by simp)
  have candidate := candidate_local a q t initial current start finish cursor (cursor+punctStep code) available code
    (closed byte (opened byte current.depth)) byte qInv flags bounds tLive frame (rEff'.trans (sEff'.trans tEff'))
      qCarry.append.1 newReads advance nextBound kindBound (depth_bounds byte current.depth).2
  obtain ⟨u,pCommit,uInv,uFlags,uEnd,uTodo⟩ := commit q t initial current start finish cursor (cursor+punctStep code) available code
    (closed byte (opened byte current.depth)) rest candidate tTodo
  have path := p0.trans pPrep
  have path := path.trans p1
  have path := path.trans pAdd
  have path := path.trans p2
  have path := path.trans pOpen
  have path := path.trans pClose
  exact ⟨u,path.trans pCommit,completedToken current code (closed byte (opened byte current.depth)),cursor+punctStep code,
    uInv,uFlags,uEnd,uTodo,advance⟩

#print axioms punct_finish
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
