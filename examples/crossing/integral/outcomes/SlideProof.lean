namespace Window
def shape (v : Views) : Prop :=
  (v 0).len = (v 1).len ∧ (v 0).len = (v 2).len ∧ (v 0).len % 4 = 0
instance (v : Views) : Decidable (shape v) := by unfold shape; infer_instance

def spec (a : Input) : Decision := if shape a.views then .enter else .stop 0

theorem routes : Direct.RoutesTo spec := by
  refine ⟨by decide +kernel, ⟨emptyInput, emptyValid _ (by decide), rfl⟩, ?_⟩
  intro a hv
  rw [forwarded]
  constructor
  · simp [Direct.caller,dispatch,K.start,K.lit,K.len,K.rem,K.binary,K.disj,K.ne,K.cmp,
          spec,shape]
    by_cases l : (a.views 0).len = (a.views 1).len <;>
      by_cases m : (a.views 0).len = (a.views 2).len <;>
      by_cases n : (a.views 0).len % 4 = 0 <;> simp_all
  · intro he
    refine ⟨hv, ?_⟩
    simp [spec,shape] at he
    simp [Direct.trial,K.accepts,K.start,K.lit,K.len,K.rem,K.binary,K.eq,K.cmp,←he.1,←he.2.1,he.2.2]

def result (a : Input) (i : Nat) : Word :=
  a.heap ((a.views 0).base+i) - a.heap ((a.views 2).base+i) + a.heap ((a.views 1).base+i)
def updated (a : Input) (n : Nat) : Heap :=
  let base := (a.views 0).base
  fun p => if base ≤ p ∧ p < base+n then result a (p-base) else a.heap p
def expect (a : Input) : Answer :=
  if shape a.views then ⟨1,updated a (a.views 0).len⟩ else ⟨0,a.heap⟩

theorem initial (a : Input) : updated a 0 = a.heap := by
  funext p
  simp only [updated]
  split <;> first | rfl | omega

theorem update (a : Input) (i : Nat) :
    write (updated a i) ((a.views 0).base+i) (result a i) = updated a (i+1) := by
  funext p
  simp only [write,updated]
  split
  · subst p
    simp
  · split <;> split <;> first | rfl | omega

structure Ready (a : Input) where
  valid : Laser.Edit.valid Direct.trial.toProfile a.views
  shape : Window.shape a.views

variable {a : Input}

theorem fresh (ctx : Ready a) (j i k : Nat) (hj : j < 3)
    (hi : i ≤ k) (hk : k < (a.views 0).len) :
    updated a i ((a.views j).base+k) = a.heap ((a.views j).base+k) := by
  have eq : (a.views j).len = (a.views 0).len := by
    have hs := ctx.shape
    rcases (show j=0 ∨ j=1 ∨ j=2 by omega) with rfl|rfl|rfl
    · rfl
    · exact hs.1.symm
    · exact hs.2.1.symm
  by_cases he : j=0
  · subst j
    simp only [updated]
    split <;> first | rfl | omega
  have dis : (a.views j).len = 0 ∨ (a.views 0).len = 0 ∨
    (a.views j).base + (a.views j).len ≤ (a.views 0).base ∨
    (a.views 0).base + (a.views 0).len ≤ (a.views j).base := ctx.valid.2.2 j hj he
  simp only [updated]
  split <;> first | rfl | omega

def scalar := K.check [] (K.seq [
  K.read 4 0 (K.get 3), K.read 5 2 (K.get 3), K.read 6 1 (K.get 3),
  K.store 0 (K.get 3) (K.plus (K.minus (K.get 4) (K.get 5)) (K.get 6))])

theorem quoted (fuel : Nat) : Direct.trial.body fuel =
    K.seq [K.counted 3 (K.lit 0) (K.len 0) scalar,K.ret (K.lit 1)] := by
  simp only [Direct.trial,Direct.portable,scalar]

def state (a : Input) (i : Nat) (x : Nat → Nat) : K.State :=
  ⟨a.views,updated a i,x⟩

theorem pixel (ctx : Ready a) (i : Nat) (hi : i < (a.views 0).len) (x : Nat → Nat) :
    ∃ y, scalar ((state a i x).set 3 i) = some (.more (state a (i+1) y)) := by
  have h1 : i < (a.views 1).len := ctx.shape.1 ▸ hi
  have h2 : i < (a.views 2).len := ctx.shape.2.1 ▸ hi
  simp [-BitVec.toNat_add,-BitVec.toNat_sub,scalar,K.check,K.accepts,K.seq,K.read,K.store,K.get,K.plus,K.minus,K.binary,
        K.follow,K.State.set,state,hi,h1,h2,fresh ctx 0 i i (by decide) (Nat.le_refl _) hi,
        fresh ctx 1 i i (by decide) (Nat.le_refl _) hi,fresh ctx 2 i i (by decide) (Nat.le_refl _) hi,
        word]
  exact update a i

def code := Arm.image Direct.trial

theorem decoded : Arm.decode Direct.trial.words = some code.ops := by decide +kernel

def ptr (j : Nat) := Arm.argument Direct.trial (.base j)
def count := Arm.argument Direct.trial (.count 0 4)

def At (a : Input) (i n : Nat) (s : Arm.State) : Prop :=
  s.regs (ptr 0) = .ptr 0 i ∧ s.regs (ptr 1) = .ptr 1 i ∧ s.regs (ptr 2) = .ptr 2 i ∧
  s.regs count = .num n ∧ s.heap = updated a i

def pc (n : Nat) := if n = 0 then code.pc 2 else code.pc 1

set_option linter.unusedSimpArgs false in
theorem group (ctx : Ready a) (i n : Nat) (s : Arm.State)
    (ok : At a i (n+1) s) (hi : i+4 ≤ (a.views 0).len) :
    ∃ t, At a (i+4) n t ∧ ∀ fuel,
      Arm.run code a.views (fuel+code.span 1) (code.pc 1) s =
      Arm.run code a.views fuel (pc n) t := by
  have h1 : i+4 ≤ (a.views 1).len := ctx.shape.1 ▸ hi
  have h2 : i+4 ≤ (a.views 2).len := ctx.shape.2.1 ▸ hi
  apply Arm.block
  unfold pc At
  unfold At at ok
  generalize h : code = body
  cbv at h
  rw [←h]
  simp [ptr,count,Arm.argument,Direct.trial] at ok ⊢
  obtain ⟨hd,hs,ho,hc,mem⟩ := ok
  simp [Arm.Code.span,Arm.Code.pc,Arm.cuts,Arm.check,Arm.step,Arm.access,Arm.move,Arm.State.set,Arm.State.put,
    Arm.Gpr.x,Arm.Gpr.w,hd,hs,ho,hc,mem,hi,h1,h2]
  have freshAt (j k : Nat) (hj : j < 3) (hk : k < 4) :
      updated a i ((a.views j).base+(i+k)) = a.heap ((a.views j).base+(i+k)) :=
    fresh ctx j i (i+k) hj (by omega) (by omega)
  have reads (j : Nat) (hj : j < 3) :
      Arm.fetch (updated a i) ((a.views j).base+i) =
      Arm.fetch a.heap ((a.views j).base+i) := by
    unfold Arm.fetch
    rw [Nat.add_assoc,Nat.add_assoc,Nat.add_assoc,
      fresh ctx j i i hj (Nat.le_refl _) (by omega),freshAt j 1 hj (by decide),
      freshAt j 2 hj (by decide),freshAt j 3 hj (by decide)]
  have step (j : Nat) : updated a (j+1) =
      write (updated a j) ((a.views 0).base+j) (result a j) := (update a j).symm
  simp only [reads 0 (by decide),reads 1 (by decide),reads 2 (by decide)]
  rw [step (i+3),step (i+2),step (i+1),step i]
  simp [Arm.save,Arm.modular,Arm.pack,Arm.fetch,Arm.Q.get,Nat.add_assoc,result,
    BitVec.sub_eq_add_neg,BitVec.neg_add,BitVec.neg_neg]
  repeat' first | constructor | ac_rfl

set_option linter.unusedSimpArgs false in
theorem beginRow (a : Input) (q : Nat → Arm.Q) :
    let n := (a.views 0).len / 4
    ∃ t, At a 0 n t ∧ ∀ fuel,
      Arm.run code a.views (fuel+code.span 0) 0 (Arm.start Direct.trial.entry a q) =
      Arm.run code a.views fuel (pc n) t := by
  dsimp only
  apply Arm.block
  unfold pc At
  generalize h : code = body
  cbv at h
  rw [←h]
  simp [Arm.Code.span,Arm.Code.pc,Arm.cuts,Arm.check,Arm.step,Arm.start,Arm.State.set,
    Arm.Gpr.x,Arm.Gpr.w,ptr,count,Arm.argument,Direct.trial,initial]

def finish (a : Input) : Answer := ⟨1,updated a (a.views 0).len⟩

def remaining (a : Input) (i left : Nat) (x : Nat → Nat) :=
  K.follow (K.seq [K.ret (K.lit 1)]) (K.iterations 3 scalar i left (state a i x))

theorem four (ctx : Ready a) (i left : Nat) (x : Nat → Nat)
    (hi : i+4 ≤ (a.views 0).len) :
    ∃ y, remaining a i (left+4) x = remaining a (i+4) left y := by
  obtain ⟨b,hb⟩ := pixel ctx i (by omega) x
  obtain ⟨c,hc⟩ := pixel ctx (i+1) (by omega) b
  obtain ⟨d,hd⟩ := pixel ctx (i+2) (by omega) c
  obtain ⟨e,he⟩ := pixel ctx (i+3) (by omega) d
  refine ⟨e,?_⟩
  unfold remaining
  simp only [K.iterations,K.follow,hb,hc,hd,he]

abbrev Cursor := Nat × (Nat → Nat)
def rel (a : Input) (n : Nat) (k : Cursor) (s : Arm.State) :=
  k.1+4*n = (a.views 0).len ∧ At a k.1 n s
def done (a : Input) (k : Cursor) (s : Arm.State) :=
  let left := (a.views 0).len-k.1
  remaining a k.1 left k.2 = some (.done (finish a)) ∧
    ∃ fuel, Arm.run code a.views fuel (pc (left/4)) s = some (finish a)

theorem loop (ctx : Ready a) :
    ∀ n k s, rel a n k s → done a k s := by
  apply simulate
  · rintro ⟨i,x⟩ s ⟨hi,st⟩
    change i+4*0 = (a.views 0).len at hi
    have eq : (a.views 0).len = i := hi.symm
    dsimp only [done]
    rw [eq,Nat.sub_self]
    constructor
    · unfold finish
      rw [eq]
      rfl
    · refine ⟨code.span 2, ?_⟩
      have hm := st.2.2.2.2
      unfold pc
      generalize h : code = body
      cbv at h
      rw [←h]
      simp [Arm.run,Arm.step,Arm.Gpr.w,Arm.State.set,Arm.Code.span,Arm.Code.pc,Arm.cuts,finish,eq,hm]
  · rintro n ⟨i,x⟩ s ⟨hi,st⟩
    change i+4*(n+1) = (a.views 0).len at hi
    have h : i+4 ≤ (a.views 0).len := by omega
    obtain ⟨y,ky⟩ := four ctx i (4*n) x h
    obtain ⟨t,ht,run⟩ := group ctx i n s st h
    refine ⟨(i+4,y),t,⟨?_,ht⟩,?_⟩
    · dsimp; omega
    · simp only [done]
      rw [show (a.views 0).len-(i+4) = 4*n by omega,
          show (a.views 0).len-i = 4*n+4 by omega,
          show (4*n+4)/4=n+1 by omega, show (4*n)/4=n by omega, ky]
      rintro ⟨hK,fuel,hA⟩
      exact ⟨hK,fuel+code.span 1,(run fuel).trans hA⟩

theorem agrees (ctx : Ready a) : Direct.trial.agrees a (finish a) := by
  let n := (a.views 0).len / 4
  have h : 0 + 4*n = (a.views 0).len := by
    have := ctx.shape.2.2
    unfold n
    omega
  constructor
  · obtain ⟨s,ok,_⟩ := beginRow a (fun _ => ⟨0,0,0,0⟩)
    have hp := (loop ctx n (0,fun _ => 0) s ⟨h,ok⟩).1
    unfold remaining state at hp
    rw [initial] at hp
    exact ⟨0,by rw [quoted];exact hp⟩
  · refine ⟨code.ops,decoded,?_⟩
    intro q
    obtain ⟨s,ok,run⟩ := beginRow a q
    obtain ⟨fuel,hf⟩ := (loop ctx n (0,fun _ => 0) s ⟨h,ok⟩).2
    exact ⟨fuel+code.span 0,(run fuel).trans hf⟩

theorem verified : Direct.ConnectedTo spec expect := by
  refine ⟨routes, ?_⟩
  intro a hv
  rw [forwarded]
  by_cases h : shape a.views
  · simp only [spec,expect,h,ite_true]
    exact agrees ⟨hv,h⟩
  · simp [spec,expect,h]

theorem equivalent : Direct.AllEdits := by
  have ok : Direct.trial.allows emptyInput := by
    have h := (routes.2.2 emptyInput (emptyValid _ (by decide))).2 rfl
    rwa [forwarded] at h
  refine ⟨by decide +kernel, ⟨emptyInput,ok⟩, ?_⟩
  intro a h
  refine ⟨finish a, agrees ⟨h.1, ?_⟩⟩
  have he := h.2
  simp [Direct.trial,K.accepts,K.start,K.lit,K.len,K.rem,K.binary,K.eq,K.cmp] at he
  exact ⟨he.2.1,he.2.2,he.1⟩

#print axioms equivalent
#print axioms verified
end Window
