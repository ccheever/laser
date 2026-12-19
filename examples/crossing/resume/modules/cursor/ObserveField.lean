-- @ref LLP 0050.001.008#moving-the-pc-field
import FieldTrace
open ArmBlock ArmBlock.ByteAccess Laser.Edit Laser.Edit.K.Product
namespace PCs.Machine
set_option maxHeartbeats 1800000
set_option maxRecDepth 4096
variable {f : Field} {ws : Words} {e : Env} {s : State} {v : Views}
  {g : Heap} {d a : View} {w : Laser.Portable.Writes} {r : Row} {atPC op target : Nat}

-- A private typed entry branches to the fused implementation. Use the
-- final instructions' unslid addresses, in bytes. Neither an installed
-- neighbor nor a return to the dispatcher fulfills this request.
def Tail (atPC op target : Nat) :=
  atPC % 4 = 0 ∧ atPC+4 ≤ 2^64 ∧ target % 4 = 0 ∧
    ArmBlock.decode (atPC/4) op = some (.jump (target/4))

def pull (f : Field) (d : View) (g : Heap) : Heap := fun i => g (f.place d i)

theorem sameInput (apart : separate a (f.region d)) (i : Nat) (hi : i < a.len) :
    projected (pull f d g) (a.base+i) = projected g (a.base+i) := by
  simp [projected,pull,f.disjoint d apart hi]

def inert (f : Field) (d : View) (g : Heap) (r : Row)
    (e : Env) (w : Laser.Portable.Writes) :=
  ∀ i, 4*i ≠ e.output → 4*i ≠ e.output+4 →
    (∀ j, j < r.written → 4*i ≠ f.addr d j) →
    (Wide.publish (ArmBlock.Edit.replay e w) (r.see d)).read (4*i) = some (g i).toNat

theorem untouched (scan : Scan (projected g) a d 0 0 (pull f d g) [] r)
    (after : After f d e w r) : inert f d g r e w := by
  intro i lo hi unused
  rw [after,ite_eq_right hi,ite_eq_right lo]
  obtain ⟨_,bound,keep⟩ := PCs.frame scan (Nat.zero_le _)
  have other : f.index d i < d.base+0 ∨ d.base+r.written ≤ f.index d i := by
    apply Classical.byContradiction
    intro h
    let j := f.index d i-d.base
    have inRange : j < r.written := by unfold j; omega
    have lane := f.lane d j (Nat.lt_of_lt_of_le inRange bound)
    rw [show d.base+j = f.index d i by unfold j; omega,f.right] at lane
    exact unused j inRange (congrArg (4*·) lane)
  rw [keep _ other]
  simp [pull,f.right]

-- Available backing is counted in physical words, not logical elements.
structure Ready (f : Field) (ws : Words) (atPC target capacity : Nat)
    (v : Views) (e : Env) (s : State) (g : Heap) : Prop where
  atBody : e.origin = target
  args : Input (v 0) (v 1) (v 2) e s
  legalViews : Ranges (v 0) (v 1) (v 2) e
  storage : Backed f (v 0) (v 1) (v 2) e
  extent : (f.region (v 1)).len ≤ capacity
  live : (v 1).base+capacity ≤ 2^62
  body : Apart ws (f.region (v 1)) e
  entry : separate ⟨atPC,4⟩ (f.region (v 1))
  slot : atPC+4 ≤ e.output ∨ e.output+8 ≤ atPC
  bytes : models e g
  sizes : (v 2).len = 256
  ibex : table (projected g) (v 2) = width

-- @ref LLP 0050.001.008#one-contract-across-store-schedules
-- Keep a path from the actual first word through the last edit to
-- the result store. The final RET must follow that store in this run.
inductive BeforeResult (ws : Words) (allow : Permission) :
    Env → Nat → State → Laser.Portable.Writes → Nat → State → Prop where
  | done {e i s} : BeforeResult ws allow e i s [] i s
  | block {e i s w j t more k u} : ArmBlock.Edit.Runs ws e i s w j t →
      BeforeResult ws allow (ArmBlock.Edit.replay e w) j t more k u →
      BeforeResult ws allow e i s (w++more) k u
  | read {e i s w k u d a b p value} : fetch ws i = some (.loadByte d a b) → s.result = none →
      s.r a + s.r b = p → p < 2^64 → allow a p → atByte e p = some value →
      BeforeResult ws allow e (i+1) (s.set d value) w k u →
      BeforeResult ws allow e i s w k u

def Returned (ws : Words) (allow : Permission) (e : Env) (pc : Nat) (s : State)
    (w : Laser.Portable.Writes) (u : State) (x link : Nat) :=
  u.r 0 = 0 ∧ u.result = some x ∧ u.r 30 = link ∧
  ∃ i t d a off k, BeforeResult ws allow e pc s w i t ∧ t.result = none ∧
    fetch ws i = some (.output64 d a off) ∧ off.get t (t.r a) = e.output ∧ X (t.r d) = x ∧
    ArmBlock.Edit.Runs ws (Wide.publish (ArmBlock.Edit.replay e w) x) (i+1)
      {t with result := some x} [] k u ∧ fetch ws k = some .ret

theorem status {allow pc x u} (run : Run ws allow e pc s w x u) :
    Returned ws allow e pc s w u x (u.r 30) := by
  induction run with
  | finish done =>
    obtain ⟨nil,_,_,_,k,_,code,addr,val,last,final,ok,result,rfl⟩ := done
    exact ⟨ok,result,rfl,_,_,_,_,_,k,.done,nil,code,addr,val,last,final⟩
  | block step _ ih =>
    obtain ⟨ok,result,link,_,_,_,_,_,_,prior,nil,code,addr,val,last,final⟩ := ih
    refine ⟨ok,result,link,_,_,_,_,_,_,.block step prior,nil,code,addr,val,?_,final⟩
    rw [ArmBlock.Edit.replay_append]
    exact last
  | read step free p small safe cell _ ih =>
    obtain ⟨ok,result,link,_,_,_,_,_,_,prior,tail⟩ := ih
    exact ⟨ok,result,link,_,_,_,_,_,_,.read step free p small safe cell prior,tail⟩

-- Exclude physical stores even if their value was already present.
def Protected (text : View) (e : Env) (w : Laser.Portable.Writes) :=
  (text.base+text.len ≤ e.output ∨ e.output+8 ≤ text.base) ∧
    ∀ p x, (p,x) ∈ w → p+4 ≤ text.base ∨ text.base+text.len ≤ p

theorem protect {n} (live : n ≤ d.len)
    (writes : w.map Prod.fst = (List.range n).map (f.addr d))
    (positive : 0 < a.len) (apart : separate a (f.region d))
    (out : a.base+a.len ≤ e.output ∨ e.output+8 ≤ a.base) : Protected a e w := by
  refine ⟨out,?_⟩
  intro p x hit
  have member : p ∈ (List.range n).map (f.addr d) := by
    rw [← writes]
    exact List.mem_map.mpr ⟨(p,x),hit,rfl⟩
  obtain ⟨i,hi,rfl⟩ := List.mem_map.mp member
  have span := f.live d (Nat.lt_of_lt_of_le (List.mem_range.mp hi) live)
  have base : (f.region d).base = d.base := rfl
  unfold separate at apart
  omega

theorem loans (safe : Ranges (v 0) (v 1) (v 2) e) :
    borrows Quoted.modes1 1 v ∧ borrows Authored.modes0 1 v := by
  constructor
  · refine ⟨rfl,safe.code.2.1,safe.code.2.2.2.1,?_⟩
    intro i ok diff
    change i < 2 at ok
    have : i = 0 := by omega
    subst i
    exact ⟨rfl,safe.code⟩
  · refine ⟨rfl,safe.code.2.1,safe.code.2.2.2.1,?_⟩
    intro i ok diff
    change i < 3 at ok
    have : i = 0 ∨ i = 2 := by omega
    rcases this with rfl|rfl
    exact ⟨rfl,safe.code⟩
    exact ⟨rfl,safe.sizes⟩

-- atPC protects the actual linking instruction on a direct path,
-- or the entry branch on a two-edge path. Only the latter runs Tail.
def Delivered (f : Field) (ws : Words) (atPC target : Nat) (v : Views)
    (e : Env) (s : State) (g : Heap) (text : View) :=
  let h := pull f (v 1) g
  let b := projected g
  (borrows Quoted.modes1 1 v ∧ borrows Authored.modes0 1 v) ∧
  ∃ r w u, Scan b (v 0) (v 1) 0 0 h [] r ∧
    Quoted.closed0 b (PCs.args v 0 1) h = some r.out ∧
    Quoted.closed1 b v h = some (watch (v 1) r.count r.heap) ∧
    Authored.closed0 b v h = some (r.fused (v 1)) ∧
    (r.status ≠ 0 → r.count = 0 ∧ r.see (v 1) = limit) ∧
    r.written ≤ (v 1).len ∧
    Run ws (permits (v 0) (v 2)) e 0 s w (r.see (v 1)) u ∧ frame.kept s u ∧
    Returned ws (permits (v 0) (v 2)) e 0 s w u (r.see (v 1)) (s.r 30) ∧
    Protected ⟨target,4*ws.length⟩ e w ∧ Protected ⟨atPC,4⟩ e w ∧ Protected text e w ∧
    r.events = w.reverse.map (f.event (v 1)) ∧
    w.map Prod.fst = (List.range r.written).map (f.addr (v 1)) ∧
    ArmBlock.Edit.SlotFor 8 e w ∧ After f (v 1) e w r ∧ inert f (v 1) g r e w

def Fulfilled (f : Field) (ws : Words) (atPC op target : Nat) (v : Views)
    (e : Env) (s : State) (g : Heap) (text : View) :=
  (ArmBlock.decode (atPC/4) op).bind (next e (atPC/4) s) = some (target/4,s) ∧
  Delivered f ws atPC target v e s g text

def Installed (f : Field) (ws : Words) (atPC op target : Nat) :=
  Fits ws target ∧ Tail atPC op target ∧
  (atPC+4 ≤ target ∨ target+4*ws.length ≤ atPC) ∧
  Quoted.site1_0 = ⟨ascii "decode.decode_pcs",0,2,[0,1]⟩ ∧
  Quoted.closed1 = Quoted.open1 Quoted.closed0 ∧
  ∀ {capacity v e s g} {text : View}, Ready f ws atPC target capacity v e s g →
    0 < text.len → separate text (f.region (v 1)) →
    (text.base+text.len ≤ e.output ∨ e.output+8 ≤ text.base) →
    Fulfilled f ws atPC op target v e s g text

theorem deliver (body : WritesField f ws 0) (fit : Fits ws target)
    {capacity : Nat} {text : View} (ready : Ready f ws atPC target capacity v e s g)
    (size : 0 < text.len) (disjoint : separate text (f.region (v 1)))
    (out : text.base+text.len ≤ e.output ∨ e.output+8 ≤ text.base) :
    Delivered f ws atPC target v e s g text := by
  let h := pull f (v 1) g
  have safe := ready.legalViews.code
  obtain ⟨r,scan⟩ := total (projected g) (v 0) (v 1) 0 0 h [] (Nat.zero_le _) (Nat.zero_le _)
  have tab : table (projected h) (v 2) = width := by
    rw [← ready.ibex]
    funext x
    unfold table
    rw [sameInput ready.storage.widths _ (by rw [ready.sizes]; exact x.isLt)]
  have path := rebase (b' := projected h) scan (sameInput ready.storage.bytes)
  have initial : f.models (v 1) e h := fun _ => ready.bytes _
  obtain ⟨w,u,run,log,mem,slot⟩ :=
    body.2 ready.args ready.legalViews ready.storage initial ready.sizes tab path
  rw [List.append_nil] at log
  have after := afterField mem
  have live := (PCs.frame scan (Nat.zero_le _)).2.1
  have writes := addresses path run log
  have ret := status run
  rw [(run.kept body.1).1 30 (by decide)] at ret
  have bodyApart := ready.body
  unfold Apart at bodyApart
  rw [ready.atBody] at bodyApart
  refine ⟨loans ready.legalViews,r,w,u,scan,
    provider _ _ _ r safe scan,observe safe scan,
    supplied ready.sizes safe (by rw [ready.ibex]; exact scan),?_,
    live,run,run.kept body.1,ret,
    protect live writes (Nat.mul_pos (by decide) fit.1) bodyApart.1 bodyApart.2,
    protect live writes (Nat.succ_pos 3) ready.entry ready.slot,
    protect live writes size disjoint out,log,writes,slot,after,untouched scan after⟩
  intro bad
  simp [Row.see,Row.count,bad,last]

theorem install (body : WritesField f ws 0) (fit : Fits ws target)
    (edge : Tail atPC op target) (apart : atPC+4 ≤ target ∨ target+4*ws.length ≤ atPC) :
    Installed f ws atPC op target := by
  refine ⟨fit,edge,apart,rfl,rfl,?_⟩
  intro capacity v e s g text ready size disjoint out
  exact ⟨by rw [edge.2.2.2]; rfl,deliver body fit ready size disjoint out⟩

-- A direct BL at the host's actual call site. Evaluate its signed
-- displacement at the linked address. BL writes only X30. The branch
-- and body proof start in this state and return through the same link.
def invoke (pc word : Nat) (s : State) : Option (Nat × State) := do
  guard (pc%4 == 0 && pc+4 < 2^64 && word/2^26 == 37)
  let dest ← relative (pc/4) 26 (word%2^26)
  return (4*dest,s.set 30 (pc+4))

def Reaches (call word entry : Nat) :=
  call%4 = 0 ∧ call+4 < 2^64 ∧ word/2^26 = 37 ∧
    (relative (call/4) 26 (word%2^26)).map (4*·) = some entry

def Segments (call atPC target words : Nat) :=
  call+8 ≤ 2^64 ∧ (call+8 ≤ atPC ∨ atPC+4 ≤ call) ∧
    (call+8 ≤ target ∨ target+4*words ≤ call)

def Called (f : Field) (ws : Words) (call word atPC op target : Nat) :=
  Installed f ws atPC op target ∧ Reaches call word atPC ∧ Segments call atPC target ws.length ∧
  ∀ {capacity v e s g}, Ready f ws atPC target capacity v e s g →
    separate ⟨call,8⟩ (f.region (v 1)) → (call+8 ≤ e.output ∨ e.output+8 ≤ call) →
    invoke call word s = some (atPC,s.set 30 (call+4)) ∧
    Fulfilled f ws atPC op target v e (s.set 30 (call+4)) g ⟨call,8⟩

theorem called {call word} (checked : Installed f ws atPC op target)
    (reaches : Reaches call word atPC) (split : Segments call atPC target ws.length) :
    Called f ws call word atPC op target := by
  refine ⟨checked,reaches,split,?_⟩
  intro capacity v e s g ready apart slot
  obtain ⟨aligned,fit,bl,dest⟩ := reaches
  obtain ⟨q,step,eq⟩ := Option.map_eq_some_iff.mp dest
  refine ⟨by simp [invoke,guard,aligned,fit,bl,step,eq],?_⟩
  have args : Input (v 0) (v 1) (v 2) e (s.set 30 (call+4)) := by
    obtain ⟨a,b,c,d,h,i,j,k⟩ := ready.args
    exact ⟨a,b,c,d,h,i,j,k⟩
  exact checked.2.2.2.2.2 (capacity := capacity) { ready with args } (Nat.succ_pos 7) apart slot

def Direct (f : Field) (ws : Words) (call word target : Nat) :=
  Fits ws target ∧ Reaches call word target ∧ call+8 ≤ 2^64 ∧
  (call+8 ≤ target ∨ target+4*ws.length ≤ call) ∧
  Quoted.site1_0 = ⟨ascii "decode.decode_pcs",0,2,[0,1]⟩ ∧
  Quoted.closed1 = Quoted.open1 Quoted.closed0 ∧
  ∀ {capacity v e s g}, Ready f ws call target capacity v e s g →
    separate ⟨call,8⟩ (f.region (v 1)) → (call+8 ≤ e.output ∨ e.output+8 ≤ call) →
    invoke call word s = some (target,s.set 30 (call+4)) ∧
    Delivered f ws call target v e (s.set 30 (call+4)) g ⟨call,8⟩

theorem direct {call word} (body : WritesField f ws 0) (fit : Fits ws target)
    (reaches : Reaches call word target) (inside : call+8 ≤ 2^64)
    (split : call+8 ≤ target ∨ target+4*ws.length ≤ call) :
    Direct f ws call word target := by
  refine ⟨fit,reaches,inside,split,rfl,rfl,?_⟩
  intro capacity v e s g ready apart slot
  obtain ⟨aligned,fitBL,bl,dest⟩ := reaches
  obtain ⟨q,step,eq⟩ := Option.map_eq_some_iff.mp dest
  refine ⟨by simp [invoke,guard,aligned,fitBL,bl,step,eq],?_⟩
  have args : Input (v 0) (v 1) (v 2) e (s.set 30 (call+4)) := by
    obtain ⟨a,b,c,d,h,i,j,k⟩ := ready.args
    exact ⟨a,b,c,d,h,i,j,k⟩
  exact deliver body fit (capacity := capacity) { ready with args } (Nat.succ_pos 7) apart slot

#print axioms direct
#print axioms called
#print axioms install
#print axioms untouched
end PCs.Machine
