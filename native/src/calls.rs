//! Individually edited calls and foley. WAV data lives in the executable, so
//! neither desktop host needs files on disk, an audio service or a synth loop.
use crate::animation::PETS;

pub fn call(pet: usize, up: bool) -> &'static [u8] {
    macro_rules! sounds {
        ($($id:literal),+ $(,)?) => {
            match PETS.get(pet).map(|p| p.0) {
                $(Some($id) => if up {
                    include_bytes!(concat!("../audio/", $id, "-up.wav"))
                } else {
                    include_bytes!(concat!("../audio/", $id, "-down.wav"))
                },)+
                _ => &[],
            }
        };
    }
    sounds!(
        "redpanda",
        "bunny",
        "otter",
        "duck",
        "capybara",
        "fox",
        "monkey",
        "cockatiel",
        "penguin",
        "bee",
        "ladybug",
        "orca",
        "octopus",
        "greensnake",
        "cobra",
    )
}

/// The mastered files are 24 kHz, 16-bit mono PCM with a canonical WAV header.
pub fn duration(wav: &[u8]) -> f64 {
    wav.len().saturating_sub(44) as f64 / 48000.
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn check_embedded_pcm_and_level_pairs() {
        for (index, (name, _)) in PETS.iter().enumerate() {
            let mut levels = vec![];
            for up in [true, false] {
                let wav = call(index, up);
                assert!((0.25..=1.05).contains(&duration(wav)), "{name}");
                assert_eq!(&wav[8..16], b"WAVEfmt ");
                assert_eq!(&wav[20..24], &[1, 0, 1, 0]);
                assert_eq!(&wav[24..28], &24000u32.to_le_bytes());
                assert_eq!(&wav[34..36], &16u16.to_le_bytes());
                assert_eq!(&wav[36..40], b"data");
                let samples: Vec<_> = wav[44..]
                    .chunks_exact(2)
                    .map(|x| i16::from_le_bytes([x[0], x[1]]) as f64)
                    .collect();
                assert!(samples[0].abs() < 2. && samples.last().unwrap().abs() < 2.);
                let power = samples.iter().map(|x| x * x).sum::<f64>() / samples.len() as f64;
                levels.push(power);
            }
            assert!(
                levels[1] < levels[0],
                "{name} volume down needs to be softer"
            );
        }
        assert!(call(usize::MAX, true).is_empty());
    }
}
