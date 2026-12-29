use animalcursor::{
    animation::{clip_state, cycles, Player, Pose, CLIPS, PETS},
    rig::rig,
};

#[test]
fn every_preview_runs_full_length_then_returns_to_the_parked_pose() {
    for (i, &(name, _, duration)) in CLIPS.iter().enumerate() {
        let mut player = Player::default();
        let parked = |t| Pose {
            t,
            sleep: true,
            rest: 1.,
            heading: 0.6,
            ..Default::default()
        };
        let total = duration * cycles(name);
        let first = player.sample(parked(10.), Some(i), 1);
        assert_eq!(first.rest, 1.);
        for step in 1..20 {
            let t = total * step as f64 / 20.;
            let actual = player.sample(parked(10. + t), Some(i), 1);
            if t.min(total - t) > 0.17 && name != "nap" {
                assert_eq!(actual.rest, 0., "{name}");
            }
            let expected = clip_state(i, ((10. + t - 10.) / duration).fract(), 0.6);
            assert_eq!(actual.phase, expected.phase, "{name}");
            assert_eq!(actual.t, 10. + t);
        }
        let end = player.sample(parked(10. + total + 0.001), Some(i), 1);
        assert!(end.sleep && end.rest == 1. && end.phase == 0., "{name}");
    }
}

#[test]
fn rig_is_finite_and_keeps_its_materials_and_detail() {
    assert_eq!((PETS.len(), CLIPS.len()), (14, 21));
    for (name, _) in PETS {
        for i in 0..CLIPS.len() {
            for step in 0..24 {
                let u = step as f64 / 24.;
                let model = rig(name, &clip_state(i, u, u * std::f64::consts::TAU));
                assert!((16..=64).contains(&model.parts.len()));
                for part in model.parts {
                    assert!(part.basis.is_finite() && part.origin.is_finite());
                    assert!((part.basis.determinant() - 1.).abs() < 1e-10);
                    assert!(part.size.is_finite() && part.size.min_element() > 0.);
                    assert!(part.mat <= 14 && part.col <= 0xffffff);
                }
            }
        }
    }
}

#[test]
fn tap_double_tap_and_wake_use_the_live_action_clock() {
    let mut player = Player::default();
    let sample = |t, tap, sleep| Pose {
        t,
        tap,
        sleep,
        ..Default::default()
    };
    player.sample(sample(0., 1., false), None, 0);
    let swat = player.sample(sample(0.20, 0.5, false), None, 0);
    assert!(swat.strike > 0.95 && swat.tap == 0.);
    player.sample(sample(0.25, 1., false), None, 0);
    let second = player.sample(sample(0.78, 0., false), None, 0);
    assert!(second.other > 0.95);
    player.sample(sample(6., 0., true), None, 0);
    player.sample(sample(7., 0., false), None, 0);
    assert!(player.sample(sample(7.5, 0., false), None, 0).bow > 0.7);
}
