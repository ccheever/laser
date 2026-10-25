import Validator.Showcase.LexerLeaf.Scanners.WriteCall
import Validator.Showcase.LexerLeaf.Simple.Frame

/-!
[inferred] Fresh preparation for C1's frame summary, including writable forwarding.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — summarized template frame pushes.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c : Config} {index : Nat} {depth : BitVec 32}

def frameFrame (k : Nat) (buffers : List Buffer) : Frame :=
  ⟨"frame",[⟨⟨"at@1288",(.int .w64 .unsigned .size),"at@1288"⟩,k+0,k+0⟩,
    ⟨⟨"depth@1298",(.int .w32 .unsigned .machine),"depth@1298"⟩,k+1,k+1⟩,
    ⟨⟨"$index0",(.int .w64 .unsigned .size),"$index0"⟩,k+2,k+2⟩,
    ⟨⟨"$assignmentRhs1",(.int .w32 .unsigned .machine),"$assignmentRhs1"⟩,k+3,k+3⟩,
    ⟨⟨"$index2",(.int .w64 .unsigned .size),"$index2"⟩,k+4,k+4⟩,
    ⟨⟨"$assignmentRhs3",(.int .w32 .unsigned .machine),"$assignmentRhs3"⟩,k+5,k+5⟩,
    ⟨⟨"$index4",(.int .w64 .unsigned .size),"$index4"⟩,k+6,k+6⟩,
    ⟨⟨"$assignmentRhs5",(.int .w32 .unsigned .machine),"$assignmentRhs5"⟩,k+7,k+7⟩,
    ⟨⟨"$index6",(.int .w64 .unsigned .size),"$index6"⟩,k+8,k+8⟩,
    ⟨⟨"$assignmentRhs7",(.int .w32 .unsigned .machine),"$assignmentRhs7"⟩,k+9,k+9⟩],buffers,[]⟩

theorem frame_allocate (s : State) : allocateFrame LaserFragment.fn_946 s =
    .ok (frameFrame s.nextCell [],{s with nextCell := s.nextCell+10}) := rfl

def frameCallee (a : EntryInput) (c : Config) (index : Nat) (depth : BitVec 32) : Config :=
  { state := (({c.state with nextCell := c.state.nextCell+10}).setCell c.state.nextCell (u64 index)).setCell (c.state.nextCell+1) (.bits .w32 depth)
    frame := frameFrame c.state.nextCell (tokenBuffer a :: c.frame.buffers.filter (·.role == .constant))
    todo := []
    callers := ⟨c.frame,c.todo,[]⟩ :: c.callers }

theorem frame_frame_cells (k : Nat) (buffers : List Buffer) :
    (frameFrame k buffers).bindings.map (·.cell) = (List.range 10).map (k+·) := rfl

theorem frame_frame_roots (k : Nat) (buffers : List Buffer) :
    (frameFrame k buffers).bindings.map (·.root) = (List.range 10).map (k+·) := rfl

theorem frame_frame_distinct (k : Nat) (buffers : List Buffer) : CellDistinct (frameFrame k buffers) := by
  rw [CellDistinct,frame_frame_cells]
  exact List.Pairwise.map _ (fun _ _ h he => h (Nat.add_left_cancel he)) List.nodup_range

theorem frame_frame_decl_roots (k : Nat) (buffers : List Buffer) :
    ((frameFrame k buffers).bindings.map (·.decl.root)).Nodup := by
  simp only [frameFrame,List.map_cons,List.map_nil]
  decide

theorem frame_ready (live : Live c) : FrameReady LaserFragment.fn_946 (frameCallee a c index depth) := by
  refine ⟨rfl,rfl,rfl,frame_frame_distinct _ _,?_,?_,?_,?_,?_,?_⟩
  · intro b hb
    change b ∈ (frameFrame c.state.nextCell _).bindings at hb
    simp only [frameFrame,List.mem_cons,List.mem_nil_iff,or_false] at hb
    rcases hb with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    all_goals
      refine ⟨by dsimp [frameCallee,State.setCell]; omega,by dsimp [frameCallee,State.setCell]; omega,?_⟩
      intro v hv
      simp (disch := omega) [frameCallee,State.setCell,live.fresh,Ty.accepts,u64] at hv ⊢
      all_goals cases hv; rfl
  · intro b hb d hd
    apply roots_coherent _ (frame_frame_decl_roots _ _) b d hb hd
    rw [frame_frame_roots]
    exact List.Pairwise.map _ (fun _ _ h he => h (Nat.add_left_cancel he)) List.nodup_range
  · intro n hn
    change n ∈ ["at@1288","depth@1298"] at hn
    rcases List.mem_cons.mp hn with rfl | hn
    · exact ⟨u64 index,by simp (disch := omega) [frameCallee,frameFrame,Frame.read,Frame.binding,List.find?,
        State.setCell,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]⟩
    · have he : n = "depth@1298" := List.mem_singleton.mp hn
      subst n
      exact ⟨.bits .w32 depth,by simp (disch := omega) [frameCallee,frameFrame,Frame.read,Frame.binding,List.find?,
        State.setCell,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]⟩
  · intro b hb hn
    change b.decl.name ∉ ["at@1288","depth@1298"] at hn
    change b ∈ (frameFrame c.state.nextCell _).bindings at hb
    simp only [frameFrame,List.mem_cons,List.mem_nil_iff,or_false] at hb
    rcases hb with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    all_goals simp (disch := omega) [frameCallee,paramNames,State.setCell,live.fresh] at hn ⊢
  · intro cell hc
    change c.state.nextCell+10 ≤ cell at hc
    have h0 : cell ≠ c.state.nextCell := by omega
    have h1 : cell ≠ c.state.nextCell+1 := by omega
    simp [frameCallee,State.setCell,live.fresh cell (by omega),h0,h1]
  · intro caller hc
    change caller ∈ ⟨c.frame,c.todo,[]⟩ :: c.callers at hc
    rcases List.mem_cons.mp hc with rfl | hc
    · exact live.rank
    · exact live.ranks caller hc

theorem toks_pool_names (tokens : Tokens a c) : ∀ b ∈ c.frame.buffers.filter (·.role == .constant), b.name ≠ "toks" := by
  intro b hb hn
  obtain ⟨hb,hr⟩ := List.mem_filter.mp hb
  have same := buffer_name_injective (distinct_nodup tokens.1.2.1) hb (Hoare.buffer_member tokens.2) hn
  rw [same] at hr
  contradiction

theorem frame_tokens (tokens : Tokens a c) : Tokens a (frameCallee a c index depth) := by
  constructor
  · apply context_restrict (t := frameCallee a c index depth) tokens.1 rfl rfl
    · apply nodup_distinct
      change ("toks" :: (c.frame.buffers.filter (·.role == .constant)).map (·.name)).Nodup
      refine List.nodup_cons.mpr ⟨?_,?_⟩
      · intro hb
        obtain ⟨b,hb,hn⟩ := List.mem_map.mp hb
        exact toks_pool_names tokens b hb hn
      · exact (distinct_nodup tokens.1.2.1).sublist (List.Sublist.map _ List.filter_sublist)
    · intro b hb
      change b ∈ _ :: _ at hb
      rcases List.mem_cons.mp hb with rfl | hb
      · exact Hoare.buffer_member tokens.2
      · exact (List.mem_filter.mp hb).1
  · rfl

theorem frame_inputs (a : EntryInput) (c : Config) (index : Nat) (depth : BitVec 32) :
    Inputs (frameCallee a c index depth) [("at@1288",u64 index),("depth@1298",.bits .w32 depth)] := by
  intro pair hp
  simp only [List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with rfl | rfl <;>
    simp (disch := omega) [frameCallee,frameFrame,Frame.read,Frame.binding,List.find?,State.setCell,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms frame_ready
end Validator.Showcase.FragmentV1.Lexer.Scanners
