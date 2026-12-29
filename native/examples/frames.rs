//! Reproducible native frames for the WebGL comparison and alpha checks.
use animalcursor::{
    animation::{clip_state, CLIPS, PETS},
    Renderer,
};
use std::{
    fs::{self, File},
    io::{BufWriter, Write},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut r = Renderer::offscreen()?;
    let mut buf = vec![0; 320 * 320 * 4];
    fs::create_dir_all("build/qa")?;
    let clips: Vec<_> = CLIPS
        .iter()
        .map(|(name, _, duration)| (name, duration))
        .collect();
    fs::write("build/qa/native.json", serde_json::to_vec(&clips)?)?;
    for (pet, (name, _)) in PETS.iter().enumerate() {
        let mut out = BufWriter::new(File::create(format!("build/qa/{name}.wgpu"))?);
        for i in 0..CLIPS.len() {
            for (u, heading) in [(0.16, -1.2), (0.4, 0.54), (0.71, 2.65)] {
                r.pixels(pet, &clip_state(i, u, heading), &mut buf)?;
                assert!(buf.chunks_exact(4).filter(|p| p[3] == 255).count() > 3000);
                assert!(buf
                    .chunks_exact(4)
                    .all(|p| p[..3].iter().all(|c| *c <= p[3])));
                assert_eq!(buf[3], 0);
                out.write_all(&buf)?;
            }
        }
        out.flush()?;
        println!("Rendered {name}");
    }
    Ok(())
}
