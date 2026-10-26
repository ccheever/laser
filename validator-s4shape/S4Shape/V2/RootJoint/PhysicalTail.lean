import S4Shape.V2.RootJoint.TrimPosition

-- @ref LLP 0002.003#118-s4-the-route — eliminate trim and both searches from the physical residual; retain only actual blank/comment routing.
namespace S4Shape.V2.RootJoint.Physical
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootMemory
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def BlankReplay (a : EntryInput) : Prop := ∀ (h : RootSplit.Head) c d physical finish pos tab,
  RootSplit.HeaderInv a h → h.s.base < a.n → h.s.base ≤ finish → finish ≤ physical → physical ≤ a.n →
  h.s.base < RootPhysical.nextValue a physical → h.s.base ≤ pos → pos ≤ finish →
  (pos = finish ∨ spaceByte (byteAt a c.state.mem pos) = false) →
  Ready a (RootPhysical.raised h.s) h.count h.previous
    (RootPhysical.lineLocals pos finish (RootPhysical.nextValue a physical) tab)
    (RootPhysical.lineLocals pos finish (RootPhysical.nextValue a physical) tab) c d →
  RootSplit.Path a h.c c → c.state.mem = h.c.state.mem → c.state.initialized = h.c.state.initialized →
  c.todo = .stmt RootPhysical.blankBranch :: .stmt RootPhysical.indentSetup :: .stmt RootSplit.lineTail :: RootSplit.marker h.s.base a.n →
  d.todo = .stmt blankBranch :: .stmt indentSetup :: .stmt Stages.lineTail :: Stages.marker h.s.base a.n →
  ∃ t u, RootSplit.Path a c t ∧ Nonempty (ByteLockstep.Prefix (rootWrites a) d u) ∧
    Stages.To a Stages.PhysicalExit t u

theorem tail_of_blank (calls : TrimCalls) (blank : BlankReplay a) : TailReplay a := by
  intro h c d physical inv inside lower upper advanced ready reached memory initialized pair inputs todoF todoV
  let restF := Task.stmt RootSplit.lineTail :: RootSplit.marker h.s.base a.n
  let restV := Task.stmt Stages.lineTail :: Stages.marker h.s.base a.n
  let beforeF := {c with todo := .stmt RootPhysical.routeTail :: restF}
  let beforeV := {d with todo := .stmt routeTail :: restV}
  obtain ⟨p,q,trimF,trimV,finish,finishLower,finishUpper,positioned⟩ := trim_position_normal (s := RootPhysical.raised h.s) (count := h.count)
    (next := RootPhysical.nextValue a physical) (previous := h.previous) calls lower upper beforeF beforeV
    (ready_stable _ _ _ _ ⟨ready,pair,inputs⟩)
  have trimPathF : RootSplit.Path a c p := by
    have path := trimF.path (Split.live_todo ready.1.2.1 beforeF.todo)
    change RootSplit.Path a {c with todo := .stmt RootPhysical.trimPosition :: .stmt RootPhysical.routeTail :: restF} p at path
    rw [Split.restore_todo todoF] at path
    exact path
  have trimPathV : ByteLockstep.Prefix (rootWrites a) d q := by
    have path := trimV.prefix
    change ByteLockstep.Prefix (rootWrites a) {d with todo := .stmt trimPosition :: .stmt routeTail :: restV} q at path
    rw [Split.restore_todo todoV] at path
    exact path
  have pTodo : p.todo = .stmt RootPhysical.routeTail :: restF := by cases trimF.checked.segment <;> assumption
  have qTodo : q.todo = .stmt routeTail :: restV := by cases trimV.checked.segment <;> assumption
  let midF := {p with todo := .stmt (.seq RootPhysical.tabSetup (.seq RootPhysical.spaceLoop RootPhysical.blankBranch)) :: .stmt RootPhysical.indentSetup :: restF}
  let midV := {q with todo := .stmt (.seq tabSetup (.seq spaceLoop blankBranch)) :: .stmt indentSetup :: restV}
  let tabsF := {p with todo := .stmt (.seq RootPhysical.spaceLoop RootPhysical.blankBranch) :: .stmt RootPhysical.indentSetup :: restF}
  let tabsV := {q with todo := .stmt (.seq spaceLoop blankBranch) :: .stmt indentSetup :: restV}
  have openF : step lexerS3 p = .next midF := by
    have law := step_seq lexerS3 {p with todo := restF}
      (.seq RootPhysical.tabSetup (.seq RootPhysical.spaceLoop RootPhysical.blankBranch)) RootPhysical.indentSetup
    change step lexerS3 {p with todo := .stmt RootPhysical.routeTail :: restF} = .next midF at law
    rw [Split.restore_todo pTodo] at law
    exact law
  have openV : step shapeProgram q = .next midV := by
    have law := step_seq shapeProgram {q with todo := restV} (.seq tabSetup (.seq spaceLoop blankBranch)) indentSetup
    change step shapeProgram {q with todo := .stmt routeTail :: restV} = .next midV at law
    rw [Split.restore_todo qTodo] at law
    exact law
  have enterF : step lexerS3 midF = .next {tabsF with todo := .stmt RootPhysical.tabSetup :: tabsF.todo} := by rfl
  have enterV : step shapeProgram midV = .next {tabsV with todo := .stmt tabSetup :: tabsV.todo} := by rfl
  obtain ⟨r,v,tabF,tabV,tabbed⟩ := tab_normal (RootPhysical.raised h.s) h.count (RootPhysical.nextValue a physical) finish tabsF tabsV
    (ready_stable _ _ _ _ positioned)
  have rTodo : r.todo = .stmt (.seq RootPhysical.spaceLoop RootPhysical.blankBranch) :: .stmt RootPhysical.indentSetup :: restF := by cases tabF.checked.segment <;> assumption
  have vTodo : v.todo = .stmt (.seq spaceLoop blankBranch) :: .stmt indentSetup :: restV := by cases tabV.checked.segment <;> assumption
  let spaceF := {r with todo := .stmt RootPhysical.blankBranch :: .stmt RootPhysical.indentSetup :: restF}
  let spaceV := {v with todo := .stmt blankBranch :: .stmt indentSetup :: restV}
  have spaceEnterF : step lexerS3 r = .next {spaceF with todo := .stmt RootPhysical.spaceLoop :: spaceF.todo} := by
    have law := step_seq lexerS3 {r with todo := .stmt RootPhysical.indentSetup :: restF} RootPhysical.spaceLoop RootPhysical.blankBranch
    change step lexerS3 {r with todo := .stmt (.seq RootPhysical.spaceLoop RootPhysical.blankBranch) :: .stmt RootPhysical.indentSetup :: restF} = _ at law
    rw [Split.restore_todo rTodo] at law
    exact law
  have spaceEnterV : step shapeProgram v = .next {spaceV with todo := .stmt spaceLoop :: spaceV.todo} := by
    have law := step_seq shapeProgram {v with todo := .stmt indentSetup :: restV} spaceLoop blankBranch
    change step shapeProgram {v with todo := .stmt (.seq spaceLoop blankBranch) :: .stmt indentSetup :: restV} = _ at law
    rw [Split.restore_todo vTodo] at law
    exact law
  obtain ⟨t,u,spaceRunF,spaceRunV,pos,tab,posLower,posUpper,stopped,after⟩ :=
    space_normal (RootPhysical.raised h.s) h.count (RootPhysical.nextValue a physical) finish finishLower
      (Nat.le_trans finishUpper upper) spaceF spaceV (ready_stable _ _ _ _ tabbed)
  have liveP := positioned.1.1.2.1
  have splitPathF : RootSplit.Path a p {tabsF with todo := .stmt RootPhysical.tabSetup :: tabsF.todo} := (Split.Path.todoStep a liveP openF).trans
    (Split.Path.todoStep a (Split.live_todo liveP _) enterF)
  have tabPathF := tabF.path (Split.live_todo positioned.1.1.2.1 tabsF.todo)
  have bodyPathF : RootSplit.Path a r t := (Split.Path.todoStep a tabbed.1.1.2.1 spaceEnterF).trans (spaceRunF.path (Split.live_todo tabbed.1.1.2.1 spaceF.todo))
  have prefixF := trimPathF.trans (splitPathF.trans (tabPathF.trans bodyPathF))
  have splitPathV : ByteLockstep.Prefix (rootWrites a) q {tabsV with todo := .stmt tabSetup :: tabsV.todo} :=
    ⟨2,.cons openV (.single enterV),.refl _ _⟩
  have prefixV := trimPathV.trans (splitPathV.trans (tabV.prefix.trans
    ((⟨1,.single spaceEnterV,.refl _ _⟩ : ByteLockstep.Prefix (rootWrites a) _ _).trans spaceRunV.prefix)))
  have tTodo : t.todo = .stmt RootPhysical.blankBranch :: .stmt RootPhysical.indentSetup :: restF := by cases spaceRunF.checked.segment <;> assumption
  have uTodo : u.todo = .stmt blankBranch :: .stmt indentSetup :: restV := by cases spaceRunV.checked.segment <;> assumption
  obtain ⟨finalF,finalV,rest,⟨last⟩,aligned⟩ := blank h t u physical finish pos tab inv inside finishLower finishUpper upper advanced posLower posUpper stopped after
    (reached.trans prefixF) (spaceRunF.effect.memory.trans (tabF.effect.memory.trans (trimF.effect.memory.trans memory)))
    (spaceRunF.effect.initialized.trans (tabF.effect.initialized.trans (trimF.effect.initialized.trans initialized))) tTodo uTodo
  exact ⟨finalF,finalV,prefixF.trans rest,⟨prefixV.trans last⟩,aligned⟩

#print axioms tail_of_blank
end S4Shape.V2.RootJoint.Physical
