//! Capture preview portraits and check each new animation on the real GPU.
use animalcursor::{
    animation::{clip_state, CLIPS, PETS},
    Renderer,
};
use std::fs;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut renderer = Renderer::offscreen()?;
    let mut bytes = vec![0; 320 * 320 * 4];
    fs::create_dir_all("build/roster")?;
    fs::write("build/roster/pets.json", serde_json::to_vec(PETS)?)?;
    for (i, (id, _)) in PETS.iter().enumerate() {
        for (clip, (name, _, _)) in CLIPS.iter().enumerate() {
            if i < 6 && clip != 0 {
                continue;
            }
            let mut last = vec![];
            let mut changed = false;
            for (j, u) in [0., 0.16, 0.32, 0.48, 0.64, 0.8, 0.96]
                .into_iter()
                .enumerate()
            {
                let angle = if j == 4 {
                    1.42
                } else if j == 5 {
                    2.78
                } else {
                    0.43
                };
                renderer.pixels(i, &clip_state(clip, u, angle), &mut bytes)?;
                let occupied = bytes.chunks_exact(4).filter(|c| c[3] > 128).count();
                assert!(occupied > 3000, "{id} {name} {j} empty");
                assert!(
                    bytes.chunks_exact(4).enumerate().all(|(k, c)| c[3] == 0
                        || (k / 320 > 0 && k / 320 < 319 && k % 320 > 0 && k % 320 < 319)),
                    "{id} {name} {j} clipped"
                );
                if j == 0 {
                    last = bytes.clone()
                }
                if (1..=3).contains(&j) && last != bytes {
                    changed = true
                }
                if j == 2 && clip == 0
                    || i >= 6
                        && matches!(*name, "idle" | "nap" | "wave" | "run" | "roll")
                        && [2, 4, 5].contains(&j)
                {
                    fs::write(format!("build/roster/{id}-{name}-{j}.bgra"), &bytes)?;
                }
            }
            assert!(changed, "{id} {name} frozen");
        }
        println!("{id} passed");
    }
    Ok(())
}
