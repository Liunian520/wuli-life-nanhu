//! One recorded gesture per blade animation marker. See docs/STEEL.md.
//! A switch can cancel a flourish without leaving any queued clicks.
pub(super) fn cue(event: u8, gain: f32) -> Vec<f32> {
    let pcm: &[u8] = match event {
        1 => include_bytes!("../../assets/foley/knife-draw.pcm"),
        2 => include_bytes!("../../assets/foley/knife-pivot.pcm"),
        3 => include_bytes!("../../assets/foley/knife-latch.pcm"),
        4 => include_bytes!("../../assets/foley/knife-cut.pcm"),
        5 => include_bytes!("../../assets/foley/knife-chop.pcm"),
        6 => include_bytes!("../../assets/foley/knife-bounce.pcm"),
        7 => include_bytes!("../../assets/foley/knife-pass.pcm"),
        8 => include_bytes!("../../assets/foley/knife-return.pcm"),
        9 => include_bytes!("../../assets/foley/knife-catch.pcm"),
        10 => include_bytes!("../../assets/foley/knife-spin.pcm"),
        11 => include_bytes!("../../assets/foley/knife-stop.pcm"),
        12 => include_bytes!("../../assets/foley/knife-sweep.pcm"),
        13 => include_bytes!("../../assets/foley/knife-snap.pcm"),
        14 => include_bytes!("../../assets/foley/knife-rustle.pcm"),
        _ => return Vec::new(),
    };
    super::recording(pcm, 1., gain.clamp(0., 0.54))
}

#[test]
fn blade_recordings_fit_the_animation_markers() {
    let ms = [120, 42, 58, 160, 310, 63, 85, 74, 55, 198, 48, 235, 66, 116];
    for (i, duration) in ms.into_iter().enumerate() {
        let event = (i + 1) as u8;
        let sound = cue(event, 0.54);
        assert_eq!(sound.len(), super::RATE as usize * duration / 1000);
        assert_eq!((sound[0], sound[sound.len() - 1]), (0., 0.));
        assert_eq!(sound, cue(event, 1.));
        assert!(cue(event, 0.).iter().all(|s| *s == 0.));
    }
    assert!(cue(0, 0.54).is_empty() && cue(15, 0.54).is_empty());
}
