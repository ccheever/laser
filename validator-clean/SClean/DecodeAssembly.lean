import SClean.DecodeFacts

namespace SClean.DecodeAssembly
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc SPromote.DecodeSound DecodeFacts
-- @ref LLP 0002.003#34-producers — bounded kernel checks, not producer assertions.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem from094 : decodePrefix (tail bundle.words 94) (tail bundle.code 94) := by
  rw [tail_cons bundle.words 94 (by decide +kernel),tail_cons bundle.code 94 (by decide +kernel)]
  have empty : tail bundle.code 95 = [] := by decide +kernel
  rw [empty,List.append_nil]
  exact decodePrefix_append _ _ _ block094

theorem from093 : decodePrefix (tail bundle.words 93) (tail bundle.code 93) :=
  join bundle.words bundle.code 93 (by decide +kernel) (by decide +kernel) (by decide +kernel) block093 from094

theorem from092 : decodePrefix (tail bundle.words 92) (tail bundle.code 92) :=
  join bundle.words bundle.code 92 (by decide +kernel) (by decide +kernel) (by decide +kernel) block092 from093

theorem from091 : decodePrefix (tail bundle.words 91) (tail bundle.code 91) :=
  join bundle.words bundle.code 91 (by decide +kernel) (by decide +kernel) (by decide +kernel) block091 from092

theorem from090 : decodePrefix (tail bundle.words 90) (tail bundle.code 90) :=
  join bundle.words bundle.code 90 (by decide +kernel) (by decide +kernel) (by decide +kernel) block090 from091

theorem from089 : decodePrefix (tail bundle.words 89) (tail bundle.code 89) :=
  join bundle.words bundle.code 89 (by decide +kernel) (by decide +kernel) (by decide +kernel) block089 from090

theorem from088 : decodePrefix (tail bundle.words 88) (tail bundle.code 88) :=
  join bundle.words bundle.code 88 (by decide +kernel) (by decide +kernel) (by decide +kernel) block088 from089

theorem from087 : decodePrefix (tail bundle.words 87) (tail bundle.code 87) :=
  join bundle.words bundle.code 87 (by decide +kernel) (by decide +kernel) (by decide +kernel) block087 from088

theorem from086 : decodePrefix (tail bundle.words 86) (tail bundle.code 86) :=
  join bundle.words bundle.code 86 (by decide +kernel) (by decide +kernel) (by decide +kernel) block086 from087

theorem from085 : decodePrefix (tail bundle.words 85) (tail bundle.code 85) :=
  join bundle.words bundle.code 85 (by decide +kernel) (by decide +kernel) (by decide +kernel) block085 from086

theorem from084 : decodePrefix (tail bundle.words 84) (tail bundle.code 84) :=
  join bundle.words bundle.code 84 (by decide +kernel) (by decide +kernel) (by decide +kernel) block084 from085

theorem from083 : decodePrefix (tail bundle.words 83) (tail bundle.code 83) :=
  join bundle.words bundle.code 83 (by decide +kernel) (by decide +kernel) (by decide +kernel) block083 from084

theorem from082 : decodePrefix (tail bundle.words 82) (tail bundle.code 82) :=
  join bundle.words bundle.code 82 (by decide +kernel) (by decide +kernel) (by decide +kernel) block082 from083

theorem from081 : decodePrefix (tail bundle.words 81) (tail bundle.code 81) :=
  join bundle.words bundle.code 81 (by decide +kernel) (by decide +kernel) (by decide +kernel) block081 from082

theorem from080 : decodePrefix (tail bundle.words 80) (tail bundle.code 80) :=
  join bundle.words bundle.code 80 (by decide +kernel) (by decide +kernel) (by decide +kernel) block080 from081

theorem from079 : decodePrefix (tail bundle.words 79) (tail bundle.code 79) :=
  join bundle.words bundle.code 79 (by decide +kernel) (by decide +kernel) (by decide +kernel) block079 from080

theorem from078 : decodePrefix (tail bundle.words 78) (tail bundle.code 78) :=
  join bundle.words bundle.code 78 (by decide +kernel) (by decide +kernel) (by decide +kernel) block078 from079

theorem from077 : decodePrefix (tail bundle.words 77) (tail bundle.code 77) :=
  join bundle.words bundle.code 77 (by decide +kernel) (by decide +kernel) (by decide +kernel) block077 from078

theorem from076 : decodePrefix (tail bundle.words 76) (tail bundle.code 76) :=
  join bundle.words bundle.code 76 (by decide +kernel) (by decide +kernel) (by decide +kernel) block076 from077

theorem from075 : decodePrefix (tail bundle.words 75) (tail bundle.code 75) :=
  join bundle.words bundle.code 75 (by decide +kernel) (by decide +kernel) (by decide +kernel) block075 from076

theorem from074 : decodePrefix (tail bundle.words 74) (tail bundle.code 74) :=
  join bundle.words bundle.code 74 (by decide +kernel) (by decide +kernel) (by decide +kernel) block074 from075

theorem from073 : decodePrefix (tail bundle.words 73) (tail bundle.code 73) :=
  join bundle.words bundle.code 73 (by decide +kernel) (by decide +kernel) (by decide +kernel) block073 from074

theorem from072 : decodePrefix (tail bundle.words 72) (tail bundle.code 72) :=
  join bundle.words bundle.code 72 (by decide +kernel) (by decide +kernel) (by decide +kernel) block072 from073

theorem from071 : decodePrefix (tail bundle.words 71) (tail bundle.code 71) :=
  join bundle.words bundle.code 71 (by decide +kernel) (by decide +kernel) (by decide +kernel) block071 from072

theorem from070 : decodePrefix (tail bundle.words 70) (tail bundle.code 70) :=
  join bundle.words bundle.code 70 (by decide +kernel) (by decide +kernel) (by decide +kernel) block070 from071

theorem from069 : decodePrefix (tail bundle.words 69) (tail bundle.code 69) :=
  join bundle.words bundle.code 69 (by decide +kernel) (by decide +kernel) (by decide +kernel) block069 from070

theorem from068 : decodePrefix (tail bundle.words 68) (tail bundle.code 68) :=
  join bundle.words bundle.code 68 (by decide +kernel) (by decide +kernel) (by decide +kernel) block068 from069

theorem from067 : decodePrefix (tail bundle.words 67) (tail bundle.code 67) :=
  join bundle.words bundle.code 67 (by decide +kernel) (by decide +kernel) (by decide +kernel) block067 from068

theorem from066 : decodePrefix (tail bundle.words 66) (tail bundle.code 66) :=
  join bundle.words bundle.code 66 (by decide +kernel) (by decide +kernel) (by decide +kernel) block066 from067

theorem from065 : decodePrefix (tail bundle.words 65) (tail bundle.code 65) :=
  join bundle.words bundle.code 65 (by decide +kernel) (by decide +kernel) (by decide +kernel) block065 from066

theorem from064 : decodePrefix (tail bundle.words 64) (tail bundle.code 64) :=
  join bundle.words bundle.code 64 (by decide +kernel) (by decide +kernel) (by decide +kernel) block064 from065

theorem from063 : decodePrefix (tail bundle.words 63) (tail bundle.code 63) :=
  join bundle.words bundle.code 63 (by decide +kernel) (by decide +kernel) (by decide +kernel) block063 from064

theorem from062 : decodePrefix (tail bundle.words 62) (tail bundle.code 62) :=
  join bundle.words bundle.code 62 (by decide +kernel) (by decide +kernel) (by decide +kernel) block062 from063

theorem from061 : decodePrefix (tail bundle.words 61) (tail bundle.code 61) :=
  join bundle.words bundle.code 61 (by decide +kernel) (by decide +kernel) (by decide +kernel) block061 from062

theorem from060 : decodePrefix (tail bundle.words 60) (tail bundle.code 60) :=
  join bundle.words bundle.code 60 (by decide +kernel) (by decide +kernel) (by decide +kernel) block060 from061

theorem from059 : decodePrefix (tail bundle.words 59) (tail bundle.code 59) :=
  join bundle.words bundle.code 59 (by decide +kernel) (by decide +kernel) (by decide +kernel) block059 from060

theorem from058 : decodePrefix (tail bundle.words 58) (tail bundle.code 58) :=
  join bundle.words bundle.code 58 (by decide +kernel) (by decide +kernel) (by decide +kernel) block058 from059

theorem from057 : decodePrefix (tail bundle.words 57) (tail bundle.code 57) :=
  join bundle.words bundle.code 57 (by decide +kernel) (by decide +kernel) (by decide +kernel) block057 from058

theorem from056 : decodePrefix (tail bundle.words 56) (tail bundle.code 56) :=
  join bundle.words bundle.code 56 (by decide +kernel) (by decide +kernel) (by decide +kernel) block056 from057

theorem from055 : decodePrefix (tail bundle.words 55) (tail bundle.code 55) :=
  join bundle.words bundle.code 55 (by decide +kernel) (by decide +kernel) (by decide +kernel) block055 from056

theorem from054 : decodePrefix (tail bundle.words 54) (tail bundle.code 54) :=
  join bundle.words bundle.code 54 (by decide +kernel) (by decide +kernel) (by decide +kernel) block054 from055

theorem from053 : decodePrefix (tail bundle.words 53) (tail bundle.code 53) :=
  join bundle.words bundle.code 53 (by decide +kernel) (by decide +kernel) (by decide +kernel) block053 from054

theorem from052 : decodePrefix (tail bundle.words 52) (tail bundle.code 52) :=
  join bundle.words bundle.code 52 (by decide +kernel) (by decide +kernel) (by decide +kernel) block052 from053

theorem from051 : decodePrefix (tail bundle.words 51) (tail bundle.code 51) :=
  join bundle.words bundle.code 51 (by decide +kernel) (by decide +kernel) (by decide +kernel) block051 from052

theorem from050 : decodePrefix (tail bundle.words 50) (tail bundle.code 50) :=
  join bundle.words bundle.code 50 (by decide +kernel) (by decide +kernel) (by decide +kernel) block050 from051

theorem from049 : decodePrefix (tail bundle.words 49) (tail bundle.code 49) :=
  join bundle.words bundle.code 49 (by decide +kernel) (by decide +kernel) (by decide +kernel) block049 from050

theorem from048 : decodePrefix (tail bundle.words 48) (tail bundle.code 48) :=
  join bundle.words bundle.code 48 (by decide +kernel) (by decide +kernel) (by decide +kernel) block048 from049

theorem from047 : decodePrefix (tail bundle.words 47) (tail bundle.code 47) :=
  join bundle.words bundle.code 47 (by decide +kernel) (by decide +kernel) (by decide +kernel) block047 from048

theorem from046 : decodePrefix (tail bundle.words 46) (tail bundle.code 46) :=
  join bundle.words bundle.code 46 (by decide +kernel) (by decide +kernel) (by decide +kernel) block046 from047

theorem from045 : decodePrefix (tail bundle.words 45) (tail bundle.code 45) :=
  join bundle.words bundle.code 45 (by decide +kernel) (by decide +kernel) (by decide +kernel) block045 from046

theorem from044 : decodePrefix (tail bundle.words 44) (tail bundle.code 44) :=
  join bundle.words bundle.code 44 (by decide +kernel) (by decide +kernel) (by decide +kernel) block044 from045

theorem from043 : decodePrefix (tail bundle.words 43) (tail bundle.code 43) :=
  join bundle.words bundle.code 43 (by decide +kernel) (by decide +kernel) (by decide +kernel) block043 from044

theorem from042 : decodePrefix (tail bundle.words 42) (tail bundle.code 42) :=
  join bundle.words bundle.code 42 (by decide +kernel) (by decide +kernel) (by decide +kernel) block042 from043

theorem from041 : decodePrefix (tail bundle.words 41) (tail bundle.code 41) :=
  join bundle.words bundle.code 41 (by decide +kernel) (by decide +kernel) (by decide +kernel) block041 from042

theorem from040 : decodePrefix (tail bundle.words 40) (tail bundle.code 40) :=
  join bundle.words bundle.code 40 (by decide +kernel) (by decide +kernel) (by decide +kernel) block040 from041

theorem from039 : decodePrefix (tail bundle.words 39) (tail bundle.code 39) :=
  join bundle.words bundle.code 39 (by decide +kernel) (by decide +kernel) (by decide +kernel) block039 from040

theorem from038 : decodePrefix (tail bundle.words 38) (tail bundle.code 38) :=
  join bundle.words bundle.code 38 (by decide +kernel) (by decide +kernel) (by decide +kernel) block038 from039

theorem from037 : decodePrefix (tail bundle.words 37) (tail bundle.code 37) :=
  join bundle.words bundle.code 37 (by decide +kernel) (by decide +kernel) (by decide +kernel) block037 from038

theorem from036 : decodePrefix (tail bundle.words 36) (tail bundle.code 36) :=
  join bundle.words bundle.code 36 (by decide +kernel) (by decide +kernel) (by decide +kernel) block036 from037

theorem from035 : decodePrefix (tail bundle.words 35) (tail bundle.code 35) :=
  join bundle.words bundle.code 35 (by decide +kernel) (by decide +kernel) (by decide +kernel) block035 from036

theorem from034 : decodePrefix (tail bundle.words 34) (tail bundle.code 34) :=
  join bundle.words bundle.code 34 (by decide +kernel) (by decide +kernel) (by decide +kernel) block034 from035

theorem from033 : decodePrefix (tail bundle.words 33) (tail bundle.code 33) :=
  join bundle.words bundle.code 33 (by decide +kernel) (by decide +kernel) (by decide +kernel) block033 from034

theorem from032 : decodePrefix (tail bundle.words 32) (tail bundle.code 32) :=
  join bundle.words bundle.code 32 (by decide +kernel) (by decide +kernel) (by decide +kernel) block032 from033

theorem from031 : decodePrefix (tail bundle.words 31) (tail bundle.code 31) :=
  join bundle.words bundle.code 31 (by decide +kernel) (by decide +kernel) (by decide +kernel) block031 from032

theorem from030 : decodePrefix (tail bundle.words 30) (tail bundle.code 30) :=
  join bundle.words bundle.code 30 (by decide +kernel) (by decide +kernel) (by decide +kernel) block030 from031

theorem from029 : decodePrefix (tail bundle.words 29) (tail bundle.code 29) :=
  join bundle.words bundle.code 29 (by decide +kernel) (by decide +kernel) (by decide +kernel) block029 from030

theorem from028 : decodePrefix (tail bundle.words 28) (tail bundle.code 28) :=
  join bundle.words bundle.code 28 (by decide +kernel) (by decide +kernel) (by decide +kernel) block028 from029

theorem from027 : decodePrefix (tail bundle.words 27) (tail bundle.code 27) :=
  join bundle.words bundle.code 27 (by decide +kernel) (by decide +kernel) (by decide +kernel) block027 from028

theorem from026 : decodePrefix (tail bundle.words 26) (tail bundle.code 26) :=
  join bundle.words bundle.code 26 (by decide +kernel) (by decide +kernel) (by decide +kernel) block026 from027

theorem from025 : decodePrefix (tail bundle.words 25) (tail bundle.code 25) :=
  join bundle.words bundle.code 25 (by decide +kernel) (by decide +kernel) (by decide +kernel) block025 from026

theorem from024 : decodePrefix (tail bundle.words 24) (tail bundle.code 24) :=
  join bundle.words bundle.code 24 (by decide +kernel) (by decide +kernel) (by decide +kernel) block024 from025

theorem from023 : decodePrefix (tail bundle.words 23) (tail bundle.code 23) :=
  join bundle.words bundle.code 23 (by decide +kernel) (by decide +kernel) (by decide +kernel) block023 from024

theorem from022 : decodePrefix (tail bundle.words 22) (tail bundle.code 22) :=
  join bundle.words bundle.code 22 (by decide +kernel) (by decide +kernel) (by decide +kernel) block022 from023

theorem from021 : decodePrefix (tail bundle.words 21) (tail bundle.code 21) :=
  join bundle.words bundle.code 21 (by decide +kernel) (by decide +kernel) (by decide +kernel) block021 from022

theorem from020 : decodePrefix (tail bundle.words 20) (tail bundle.code 20) :=
  join bundle.words bundle.code 20 (by decide +kernel) (by decide +kernel) (by decide +kernel) block020 from021

theorem from019 : decodePrefix (tail bundle.words 19) (tail bundle.code 19) :=
  join bundle.words bundle.code 19 (by decide +kernel) (by decide +kernel) (by decide +kernel) block019 from020

theorem from018 : decodePrefix (tail bundle.words 18) (tail bundle.code 18) :=
  join bundle.words bundle.code 18 (by decide +kernel) (by decide +kernel) (by decide +kernel) block018 from019

theorem from017 : decodePrefix (tail bundle.words 17) (tail bundle.code 17) :=
  join bundle.words bundle.code 17 (by decide +kernel) (by decide +kernel) (by decide +kernel) block017 from018

theorem from016 : decodePrefix (tail bundle.words 16) (tail bundle.code 16) :=
  join bundle.words bundle.code 16 (by decide +kernel) (by decide +kernel) (by decide +kernel) block016 from017

theorem from015 : decodePrefix (tail bundle.words 15) (tail bundle.code 15) :=
  join bundle.words bundle.code 15 (by decide +kernel) (by decide +kernel) (by decide +kernel) block015 from016

theorem from014 : decodePrefix (tail bundle.words 14) (tail bundle.code 14) :=
  join bundle.words bundle.code 14 (by decide +kernel) (by decide +kernel) (by decide +kernel) block014 from015

theorem from013 : decodePrefix (tail bundle.words 13) (tail bundle.code 13) :=
  join bundle.words bundle.code 13 (by decide +kernel) (by decide +kernel) (by decide +kernel) block013 from014

theorem from012 : decodePrefix (tail bundle.words 12) (tail bundle.code 12) :=
  join bundle.words bundle.code 12 (by decide +kernel) (by decide +kernel) (by decide +kernel) block012 from013

theorem from011 : decodePrefix (tail bundle.words 11) (tail bundle.code 11) :=
  join bundle.words bundle.code 11 (by decide +kernel) (by decide +kernel) (by decide +kernel) block011 from012

theorem from010 : decodePrefix (tail bundle.words 10) (tail bundle.code 10) :=
  join bundle.words bundle.code 10 (by decide +kernel) (by decide +kernel) (by decide +kernel) block010 from011

theorem from009 : decodePrefix (tail bundle.words 9) (tail bundle.code 9) :=
  join bundle.words bundle.code 9 (by decide +kernel) (by decide +kernel) (by decide +kernel) block009 from010

theorem from008 : decodePrefix (tail bundle.words 8) (tail bundle.code 8) :=
  join bundle.words bundle.code 8 (by decide +kernel) (by decide +kernel) (by decide +kernel) block008 from009

theorem from007 : decodePrefix (tail bundle.words 7) (tail bundle.code 7) :=
  join bundle.words bundle.code 7 (by decide +kernel) (by decide +kernel) (by decide +kernel) block007 from008

theorem from006 : decodePrefix (tail bundle.words 6) (tail bundle.code 6) :=
  join bundle.words bundle.code 6 (by decide +kernel) (by decide +kernel) (by decide +kernel) block006 from007

theorem from005 : decodePrefix (tail bundle.words 5) (tail bundle.code 5) :=
  join bundle.words bundle.code 5 (by decide +kernel) (by decide +kernel) (by decide +kernel) block005 from006

theorem from004 : decodePrefix (tail bundle.words 4) (tail bundle.code 4) :=
  join bundle.words bundle.code 4 (by decide +kernel) (by decide +kernel) (by decide +kernel) block004 from005

theorem from003 : decodePrefix (tail bundle.words 3) (tail bundle.code 3) :=
  join bundle.words bundle.code 3 (by decide +kernel) (by decide +kernel) (by decide +kernel) block003 from004

theorem from002 : decodePrefix (tail bundle.words 2) (tail bundle.code 2) :=
  join bundle.words bundle.code 2 (by decide +kernel) (by decide +kernel) (by decide +kernel) block002 from003

theorem from001 : decodePrefix (tail bundle.words 1) (tail bundle.code 1) :=
  join bundle.words bundle.code 1 (by decide +kernel) (by decide +kernel) (by decide +kernel) block001 from002

theorem from000 : decodePrefix (tail bundle.words 0) (tail bundle.code 0) :=
  join bundle.words bundle.code 0 (by decide +kernel) (by decide +kernel) (by decide +kernel) block000 from001

theorem image_decodePrefix : decodePrefix cleanImage.words cleanImage.intentions := from000

#print axioms image_decodePrefix
end SClean.DecodeAssembly
