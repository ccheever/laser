#[test]
fn public_stretch() {
    for &(rate, expected) in EXPECTED_STRETCH {
        assert_eq!(exact_game_audio_player::stretch(rate), expected);
    }
}
