import SDscan.Split.HelperIdent.TuneFrameChecks.G11

/-! [observed] Aggregate the frame-base transfer checks. -/
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem tune_frames (chunk : Nat) (bound : chunk < 95) : tuneFrameChunk chunk = true := by
  match chunk with
  | 0 => exact tune_frame_000
  | 1 => exact tune_frame_001
  | 2 => exact tune_frame_002
  | 3 => exact tune_frame_003
  | 4 => exact tune_frame_004
  | 5 => exact tune_frame_005
  | 6 => exact tune_frame_006
  | 7 => exact tune_frame_007
  | 8 => exact tune_frame_008
  | 9 => exact tune_frame_009
  | 10 => exact tune_frame_010
  | 11 => exact tune_frame_011
  | 12 => exact tune_frame_012
  | 13 => exact tune_frame_013
  | 14 => exact tune_frame_014
  | 15 => exact tune_frame_015
  | 16 => exact tune_frame_016
  | 17 => exact tune_frame_017
  | 18 => exact tune_frame_018
  | 19 => exact tune_frame_019
  | 20 => exact tune_frame_020
  | 21 => exact tune_frame_021
  | 22 => exact tune_frame_022
  | 23 => exact tune_frame_023
  | 24 => exact tune_frame_024
  | 25 => exact tune_frame_025
  | 26 => exact tune_frame_026
  | 27 => exact tune_frame_027
  | 28 => exact tune_frame_028
  | 29 => exact tune_frame_029
  | 30 => exact tune_frame_030
  | 31 => exact tune_frame_031
  | 32 => exact tune_frame_032
  | 33 => exact tune_frame_033
  | 34 => exact tune_frame_034
  | 35 => exact tune_frame_035
  | 36 => exact tune_frame_036
  | 37 => exact tune_frame_037
  | 38 => exact tune_frame_038
  | 39 => exact tune_frame_039
  | 40 => exact tune_frame_040
  | 41 => exact tune_frame_041
  | 42 => exact tune_frame_042
  | 43 => exact tune_frame_043
  | 44 => exact tune_frame_044
  | 45 => exact tune_frame_045
  | 46 => exact tune_frame_046
  | 47 => exact tune_frame_047
  | 48 => exact tune_frame_048
  | 49 => exact tune_frame_049
  | 50 => exact tune_frame_050
  | 51 => exact tune_frame_051
  | 52 => exact tune_frame_052
  | 53 => exact tune_frame_053
  | 54 => exact tune_frame_054
  | 55 => exact tune_frame_055
  | 56 => exact tune_frame_056
  | 57 => exact tune_frame_057
  | 58 => exact tune_frame_058
  | 59 => exact tune_frame_059
  | 60 => exact tune_frame_060
  | 61 => exact tune_frame_061
  | 62 => exact tune_frame_062
  | 63 => exact tune_frame_063
  | 64 => exact tune_frame_064
  | 65 => exact tune_frame_065
  | 66 => exact tune_frame_066
  | 67 => exact tune_frame_067
  | 68 => exact tune_frame_068
  | 69 => exact tune_frame_069
  | 70 => exact tune_frame_070
  | 71 => exact tune_frame_071
  | 72 => exact tune_frame_072
  | 73 => exact tune_frame_073
  | 74 => exact tune_frame_074
  | 75 => exact tune_frame_075
  | 76 => exact tune_frame_076
  | 77 => exact tune_frame_077
  | 78 => exact tune_frame_078
  | 79 => exact tune_frame_079
  | 80 => exact tune_frame_080
  | 81 => exact tune_frame_081
  | 82 => exact tune_frame_082
  | 83 => exact tune_frame_083
  | 84 => exact tune_frame_084
  | 85 => exact tune_frame_085
  | 86 => exact tune_frame_086
  | 87 => exact tune_frame_087
  | 88 => exact tune_frame_088
  | 89 => exact tune_frame_089
  | 90 => exact tune_frame_090
  | 91 => exact tune_frame_091
  | 92 => exact tune_frame_092
  | 93 => exact tune_frame_093
  | 94 => exact tune_frame_094
  | n+95 => omega

theorem tune_frame (index : Nat) (bound : index < 6027) : tuneFrame index = true := by
  have whole := List.all_eq_true.mp (tune_frames (index/64) (by omega)) (index%64) (List.mem_range.mpr (by omega))
  have eq : 64*(index/64)+index%64 = index := by omega
  simpa only [eq] using whole

end SDscan.Split.HelperIdent.FrameScope
