// A layered window is always measured in device pixels. Integrate the 320px
// offscreen render over each destination pixel to preserve antialiasing on
// 100%, fractional-DPI and Retina-sized displays. All four channels are
// averaged together so a transparent edge stays premultiplied.
pub const SIDE: usize = 320;
pub const BYTES: usize = SIDE * SIDE * 4;

pub struct Scale {
    // For each output coordinate, contributing source coordinates and overlaps.
    axis: Vec<Vec<(usize, u32)>>,
}

impl Scale {
    pub fn new(size: usize) -> Self {
        let axis = (0..size)
            .map(|i| {
                let left = i * SIDE;
                let right = left + SIDE;
                (left / size..=(right - 1) / size)
                    .map(|j| {
                        let overlap = right.min((j + 1) * size) - left.max(j * size);
                        (j, overlap as u32)
                    })
                    .collect()
            })
            .collect();
        Self { axis }
    }

    pub fn apply(&self, src: &[u8], dst: &mut [u8]) {
        assert_eq!(src.len(), BYTES);
        let size = self.axis.len();
        assert_eq!(dst.len(), size * size * 4);
        if size == SIDE {
            dst.copy_from_slice(src);
            return;
        }
        let area = (SIDE * SIDE) as u32;
        for (line, rows) in dst.chunks_exact_mut(size * 4).zip(&self.axis) {
            for (pixel, cols) in line.chunks_exact_mut(4).zip(&self.axis) {
                let mut sum = [0u32; 4];
                for &(y, wy) in rows {
                    for &(x, wx) in cols {
                        let i = (y * SIDE + x) * 4;
                        let weight = wx * wy;
                        for c in 0..4 {
                            sum[c] += weight * u32::from(src[i + c]);
                        }
                    }
                }
                for c in 0..4 {
                    pixel[c] = ((sum[c] + area / 2) / area) as u8;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alpha_and_pixel_order_survive_dpi_changes() {
        let mut src = vec![0; BYTES];
        for p in src[..BYTES / 2].chunks_exact_mut(4) {
            p.copy_from_slice(&[3, 80, 167, 180]);
        }
        for side in [32, 64, 96, 128, 160, 192, 224, 256, 320, 384, 512, 768] {
            let mut dst = vec![0; side * side * 4];
            Scale::new(side).apply(&src, &mut dst);
            assert!(dst[..dst.len() / 2]
                .chunks_exact(4)
                .all(|p| p == [3, 80, 167, 180]));
            assert!(dst[dst.len() / 2..].iter().all(|&v| v == 0));
        }
    }

    #[test]
    fn half_covered_pixel_is_premultiplied() {
        let mut src = vec![0; BYTES];
        src[..4].copy_from_slice(&[50, 80, 100, 128]);
        let mut dst = vec![0; 160 * 160 * 4];
        Scale::new(160).apply(&src, &mut dst);
        assert_eq!(dst[..4], [13, 20, 25, 32]);
        assert!(dst[4..].iter().all(|&v| v == 0));
    }
}
