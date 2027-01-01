//! A second, click-through layered window, allocated only during a chase.
//! Rasterize the glyph once into a high-contrast cream and cocoa token.
use super::*;
pub(super) struct Treat {
    hwnd: HWND,
    image: Bitmap,
    pet: usize,
    last: Option<(i32, i32)>,
}
impl Treat {
    pub(super) unsafe fn new(pet: usize, size: i32) -> Result<Self, String> {
        let image = Bitmap::new(size)?;
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_TRANSPARENT,
            wide("STATIC").as_ptr(),
            null(),
            WS_POPUP,
            0,
            0,
            size,
            size,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        if hwnd.is_null() {
            return Err(failed("Create food overlay"));
        }
        let font = CreateFontW(
            -size * 6 / 10,
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            DEFAULT_CHARSET.into(),
            0,
            0,
            ANTIALIASED_QUALITY.into(),
            0,
            wide("Segoe UI Emoji").as_ptr(),
        );
        let previous = SelectObject(image.dc, font);
        SetBkMode(image.dc, TRANSPARENT as i32);
        SetTextColor(image.dc, 0xffffff);
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: size,
            bottom: size,
        };
        let mut glyph = wide(activity::FOOD[pet]);
        DrawTextW(
            image.dc,
            glyph.as_mut_ptr(),
            -1,
            &mut rect,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        SelectObject(image.dc, previous);
        DeleteObject(font);
        GdiFlush();
        for (i, px) in std::slice::from_raw_parts_mut(image.bits, (size * size * 4) as usize)
            .chunks_exact_mut(4)
            .enumerate()
        {
            let x = (i as i32 % size) as f64 + 0.5 - size as f64 / 2.;
            let y = (i as i32 / size) as f64 + 0.5 - size as f64 / 2.;
            let r = x.hypot(y) * 2. / size as f64;
            let ink = if r > 0.90 {
                1.
            } else {
                f64::from(px[1]) / 255.
            };
            let alpha = ((1. - r) * size as f64 * 0.5).clamp(0., 1.);
            for (c, (base, dark)) in [(190., 46.), (241., 66.), (255., 100.)]
                .into_iter()
                .enumerate()
            {
                px[c] = ((base + (dark - base) * ink) * alpha) as u8;
            }
            px[3] = (255. * alpha) as u8;
        }
        Ok(Self {
            hwnd,
            image,
            pet,
            last: None,
        })
    }
    pub(super) unsafe fn show(
        slot: &mut Option<Self>,
        pet: usize,
        d: Display,
        g: activity::Guide,
    ) -> Result<(), String> {
        if !g.visible {
            *slot = None;
            return Ok(());
        }
        let size = (36. * d.scale).round() as i32;
        if slot
            .as_ref()
            .is_none_or(|s| s.pet != pet || s.image.size != size)
        {
            *slot = Some(Self::new(pet, size)?);
        }
        let s = slot.as_mut().unwrap();
        let p = d.pixels(Point {
            x: g.food_x,
            y: g.food_y,
        });
        if s.last != Some((p.x, p.y)) {
            s.image.present(s.hwnd, p)?;
            if s.last.is_none() {
                ShowWindow(s.hwnd, SW_SHOWNOACTIVATE);
            }
            s.last = Some((p.x, p.y));
        }
        Ok(())
    }
}
impl Drop for Treat {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.hwnd);
        }
    }
}
