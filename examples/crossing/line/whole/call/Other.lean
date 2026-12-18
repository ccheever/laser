-- @ref LLP 0049.019.007#revised-experiment
import Calls
import Clamp
namespace Two
open ArmBlock ArmBlock.Link Laser.Portable
set_option maxHeartbeats 2500000
set_option maxRecDepth 8192

def area : Area := fun p => p = 512 ∨ p = 516
def empty : Memory := fun _ => none
def start (s : State) : Cpu := ⟨s,empty,2048,none⟩
def headOps : List CallOp := [.push 16,.frame]
def more (d : Nat) : List CallOp := [.offset d 2 4,.load 0 2 0,.move 1 d,.pop 16]
def body (d : Nat) := headOps ++ [.branch true mainEntry.symbol] ++ more d ++
  [.branch false peer0.symbol]
def answer (s : State) := min (W (s.r 0)) (W (s.r 1))
def parity (x : Nat) := W (W x &&& 1)

theorem room : Separated caller linkedEntries 2032 2048 area := by
  have high : ∀ a ∈ linkedEntries, 2048 ≤ a.origin := by
    intro a h
    simp only [linkedEntries,List.mem_cons,List.not_mem_nil,or_false] at h
    rcases h with rfl|rfl <;> decide +kernel
  refine ⟨by decide,by decide,.inl (by decide +kernel),fun a h => .inl (high a h),?_⟩
  intro p ok
  rcases ok with rfl|rfl <;>
    exact ⟨by decide,by decide,.inl (by decide),.inl (by decide +kernel),
      fun a h => .inl (Nat.le_trans (by decide) (high a h))⟩

theorem small (x : Nat) : x%2%4294967296 = x%2 := by omega

theorem finish (b : Cpu) (out : b.regs.r 1 = 516) (clean : b.regs.result = none) :
    ∃ t, Leaf area peer0 b t ∧ t.regs.r 0 = 0 ∧ t.regs.r 29 = b.regs.r 29 ∧
      t.regs.r 30 = b.regs.r 30 ∧ scratch.kept b.regs t.regs ∧
      t.mem = update b.mem 516 (parity (b.regs.r 0)) := by
  let e : Env := ⟨peer0.origin,empty,516⟩
  let op : List Action := [.mov 8 1,.and32 0 0 8,.store 0 1 (.plus 0),.mov 0 0]
  let x := parity (b.regs.r 0)
  let u := {((b.regs.set 8 1).set 0 x).set 0 0 with result := some x}
  have done : ArmBlock.segment e 0 b.regs op = some u := by
    simp [ArmBlock.segment,op,exec,State.set,State.low,Addr.get,out,clean,e,guard,X,u,x,parity,W,small]
  have code : matchesAt peer0.words 0 op = true := by unfold op; decide +kernel
  have access : Access area e b := ⟨clean,fun _ _ h => by contradiction⟩
  refine ⟨b.back u (update b.mem 516 x),.narrow rfl access (.inr rfl) (ArmBlock.compose code done)
    (by unfold op; decide +kernel) rfl,rfl,rfl,rfl,?_,rfl⟩
  refine ⟨fun j h => ?_,fun _ _ => rfl,fun bad => by contradiction⟩
  simp [scratch] at h
  simp [Cpu.back,u,State.set,show j ≠ 0 by omega,show j ≠ 8 by omega]

theorem portable (b : Cpu) :
    run b.mem 1 (initial b.regs.r peer0.source.params 0) peer0.source.body =
      .value (parity (b.regs.r 0)) := by
  simp [peer0,other0,run,tick,initial,Expr.eval,Math.apply,checked,word,W,parity,small]

theorem two (s : State) (lrOk : ReturnLink s) (slot : s.r 2 = 512) (clean : s.result = none) :
    ∃ t, Run caller linkedEntries 2032 area (start s) t ∧
      t.mem = update (update empty 512 (answer s)) 516 (parity (answer s)) ∧
      ∃ b, Leaf area peer0 b t ∧ b.mem 512 = some (answer s) ∧ b.regs.r 0 = W (answer s) ∧
        run b.mem 1 (initial b.regs.r peer0.source.params 0) peer0.source.body =
          .value (parity (answer s)) := by
  let f : Cpu := ⟨s.set 29 2032,empty,2032,some ⟨16,s.r 29,s.r 30,empty⟩⟩
  let link := caller.origin + 4*headOps.length + 4
  let a := f.set 30 link
  let e : Env := ⟨mainEntry.origin,empty,512⟩
  obtain ⟨_,_,_,v,run,ret,status,result,keep⟩ := Clamp.agreement e a.regs clean slot (by decide)
  let mid := a.back v (update empty 512 (answer s))
  have first : Leaf area mainEntry a mid :=
    .narrow (e:=e) rfl ⟨clean,fun _ _ h => by contradiction⟩ (.inl rfl) run ret result
  have addr : v.r 2 = 512 := (keep.1 2 (by decide +kernel)).trans slot
  have live : v.r 30 = link := keep.1 30 (by decide +kernel)
  have layout : caller.ops = body 9 ∨ caller.ops = body 13 := by decide +kernel
  obtain ⟨d,ops,choice⟩ : ∃ d, caller.ops = body d ∧ (d = 9 ∨ d = 13) := by
    rcases layout with l|r
    · exact ⟨9,l,.inl rfl⟩
    · exact ⟨13,r,.inr rfl⟩
  let y := (((mid.regs.set d 516).set 0 (W (answer s))).set 1 516).set 29 (s.r 29)
  let b : Cpu := ⟨y.set 30 (s.r 30),mid.mem,2048,none⟩
  have steps : Link.segment 2032 mid (more d) = some b := by
    rcases choice with rfl|rfl <;>
      simp [Link.segment,more,localStep,mid,Cpu.back,Cpu.set,State.set,a,f,addr,guard,X,b,y,update]
  obtain ⟨t,second,zero,fp,lr,last,mem⟩ := finish b rfl rfl
  change t.regs.r 30 = s.r 30 at lr
  have front : scratch.kept s a.regs :=
    (scalarSet (d:=29) (f:=scratch) (by decide) 2032).chain (scalarSet (d:=30) (by decide) link)
  have moves : scratch.kept v b.regs := by
    refine ⟨fun j ok => ?_,fun _ _ => rfl,fun bad => by contradiction⟩
    simp [scratch] at ok
    have diff : j ≠ 0 ∧ j ≠ 1 ∧ j ≠ d := by omega
    simp [b,y,State.set,mid,Cpu.back,ok,diff] <;> grind
  have preserved := (front.chain (Link.stable (a:=mainEntry) (by decide +kernel) keep)).chain
    (moves.chain last)
  refine ⟨t,⟨callerWords,room,fun _ _ h => by contradiction,rfl,?_,?_,?_,fp,lr,zero,lrOk,preserved⟩,
    ?_,b,second,rfl,rfl,?_⟩
  · rw [ops]
    change Goes _ _ _ _ (headOps ++ .branch true mainEntry.symbol ::
      (more d ++ [.branch false peer0.symbol])) _ (s.r 30) _
    rw [← lr]
    have save : Link.segment 2032 (start s) headOps = some f := by
      simp [Link.segment,headOps,start,f,localStep,guard,Cpu.set]; rfl
    exact .localOps save (.invoke (.head _) (by change 2032%16 = 0; decide) first live status
      (.localOps steps (.tail (List.Mem.tail _ (.head _)) (by change 2048%16 = 0; decide) second)))
  · cases second <;> rfl
  · cases second <;> rfl
  · change t.mem = update (update empty 512 (answer s)) 516 (parity (answer s))
    rw [mem]
    change update _ _ (parity (W (answer s))) = _
    simp [parity,W,b,mid,Cpu.back]
  · rw [portable]
    change Outcome.value (parity (W (answer s))) = _
    simp [parity,W]

#print axioms portable
#print axioms two
end Two
