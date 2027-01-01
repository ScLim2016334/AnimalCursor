//! AppKit bridge. See mac/Renderer.h for the shared ABI.
use super::{
    animation::{Player, Pose, CLIPS, PETS},
    Renderer,
};
use std::{
    ffi::{c_char, c_void, CString},
    panic::{catch_unwind, AssertUnwindSafe},
    ptr,
};

struct Engine {
    renderer: Renderer,
    player: Player,
    activity: crate::activity::Activity,
}
#[repr(C)]
struct AnimalFrame {
    t: f64,
    run: f64,
    phase: f64,
    heading: f64,
    rest: f64,
    look: f64,
    gaze: f64,
    tap: f64,
    serial: u64,
    pet: i32,
    action: i32,
    sleeping: bool,
}

#[no_mangle]
unsafe extern "C" fn ac_create(layer: *mut c_void) -> *mut Engine {
    if layer.is_null() {
        return ptr::null_mut();
    }
    catch_unwind(|| match unsafe { Renderer::layer(layer) } {
        Ok(renderer) => Box::into_raw(Box::new(Engine {
            renderer,
            player: Player::default(),
            activity: Default::default(),
        })),
        Err(e) => {
            eprintln!("Metal initialization failed: {e}");
            ptr::null_mut()
        }
    })
    .unwrap_or(ptr::null_mut())
}
#[no_mangle]
unsafe extern "C" fn ac_free(engine: *mut Engine) {
    if !engine.is_null() {
        drop(unsafe { Box::from_raw(engine) })
    }
}
#[no_mangle]
extern "C" fn ac_duration(i: i32) -> f64 {
    CLIPS.get(i as usize).map_or(0., |clip| clip.2)
}
#[no_mangle]
extern "C" fn ac_pet(i: i32, title: bool) -> *const c_char {
    let Some(pet) = PETS.get(i as usize) else {
        return ptr::null();
    };
    CString::new(if title { pet.1 } else { pet.0 })
        .unwrap()
        .into_raw()
}
#[no_mangle]
extern "C" fn ac_clip(i: i32, title: bool) -> *const c_char {
    let Some(clip) = CLIPS.get(i as usize) else {
        return ptr::null();
    };
    CString::new(if title { clip.1 } else { clip.0 })
        .unwrap()
        .into_raw()
}
#[no_mangle]
unsafe extern "C" fn ac_release_string(value: *const c_char) {
    if !value.is_null() {
        drop(unsafe { CString::from_raw(value.cast_mut()) })
    }
}
#[no_mangle]
unsafe extern "C" fn ac_draw(engine: *mut Engine, input: *const AnimalFrame) -> bool {
    let (Some(e), Some(f)) = (unsafe { engine.as_mut() }, unsafe { input.as_ref() }) else {
        return false;
    };
    catch_unwind(AssertUnwindSafe(|| {
        let pose = e.player.sample(
            Pose {
                t: f.t,
                run: f.run,
                phase: f.phase,
                heading: f.heading,
                rest: f.rest,
                look: f.look,
                gaze: f.gaze,
                tap: f.tap,
                sleep: f.sleeping,
                ..Default::default()
            },
            usize::try_from(f.action).ok(),
            f.serial,
        );
        if let Err(error) = e.renderer.present(f.pet as usize, &pose) {
            eprintln!("Metal draw failed: {error}");
            return false;
        }
        true
    }))
    .unwrap_or(false)
}
#[no_mangle]
unsafe extern "C" fn ac_mode(engine: *mut Engine, mode: i32) {
    if let Some(e) = engine.as_mut() {
        e.activity.reset(mode);
    }
}
#[no_mangle]
unsafe extern "C" fn ac_guide(
    engine: *mut Engine,
    f: *mut AnimalFrame,
    x: f64,
    y: f64,
    mx: f64,
    my: f64,
    left: f64,
    top: f64,
    width: f64,
    height: f64,
    scale: f64,
) -> crate::activity::Guide {
    use crate::motion::{Point, Rect};
    let (Some(e), Some(f)) = (engine.as_mut(), f.as_mut()) else {
        return Default::default();
    };
    let g = e.activity.tick(
        f.t,
        f.pet as usize,
        Point { x, y },
        Point { x: mx, y: my },
        Rect {
            x: left,
            y: top,
            width,
            height,
        },
        scale,
    );
    let mut p = Pose {
        run: f.run,
        heading: f.heading,
        phase: f.phase,
        rest: f.rest,
        look: f.look,
        gaze: f.gaze,
        ..Default::default()
    };
    g.animate(&mut p);
    f.heading = p.heading;
    f.run = p.run;
    f.phase = p.phase;
    f.rest = p.rest;
    f.look = p.look;
    f.gaze = p.gaze;
    g
}
#[no_mangle]
extern "C" fn ac_food(pet: i32) -> *const c_char {
    CString::new(
        crate::activity::FOOD
            .get(pet as usize)
            .copied()
            .unwrap_or("🍎"),
    )
    .unwrap()
    .into_raw()
}
#[no_mangle]
unsafe extern "C" fn ac_call(pet: i32, up: bool, out: *mut *const u8) -> u32 {
    let Some(out) = out.as_mut() else { return 0 };
    // Borrowed static audio data remains valid for the lifetime of the process.
    let bytes = crate::calls::call(pet as usize, up);
    *out = bytes.as_ptr();
    bytes.len() as u32
}
