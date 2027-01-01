//! Only read endpoint gain. PlaySound uses the normal Windows mixer.
//! Keep PCM storage alive until asynchronous playback has stopped.
use std::ptr::{null, null_mut};
use windows::Win32::{
    Media::Audio::{
        eMultimedia, eRender, Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator,
        MMDeviceEnumerator,
    },
    System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
    },
};
use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};

#[derive(Default)]
pub struct Calls {
    initialized: bool,
    endpoint: Option<IAudioEndpointVolume>,
    previous: Option<f32>,
    next_read: f64,
    next_route: f64,
    next_call: f64,
}
impl Calls {
    unsafe fn attach(&mut self) -> Option<IAudioEndpointVolume> {
        if !self.initialized {
            self.initialized = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        }
        let devices: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let device = devices.GetDefaultAudioEndpoint(eRender, eMultimedia).ok()?;
        device.Activate(CLSCTX_ALL, None).ok()
    }
    pub unsafe fn silence(&mut self) {
        if self.next_call > 0. {
            PlaySoundW(null(), null_mut(), 0);
            self.next_call = 0.;
        }
        self.previous = None;
    }
    pub unsafe fn poll(&mut self, t: f64, pet: usize) {
        if t < self.next_read {
            return;
        }
        self.next_read = t + 0.09;
        // Re-resolve the default endpoint occasionally for headphone changes.
        if t >= self.next_route {
            self.next_route = t + 3.;
            let next = self.attach();
            if next != self.endpoint {
                self.previous = None;
            }
            self.endpoint = next;
        }
        let Some(device) = &self.endpoint else { return };
        let Ok(level) = device.GetMasterVolumeLevelScalar() else {
            self.previous = None;
            return;
        };
        let Some(old) = self.previous.replace(level) else {
            return;
        };
        if level <= 0.
            || (old - level).abs() < 0.0001
            || t < self.next_call
            || device.GetMute().map_or(true, |v| v.as_bool())
        {
            return;
        }
        self.play(t, pet, level > old);
    }
    pub unsafe fn play(&mut self, t: f64, pet: usize, up: bool) {
        let wav = animalcursor::calls::call(pet, up);
        if !wav.is_empty()
            && PlaySoundW(
                wav.as_ptr().cast(),
                null_mut(),
                SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
            ) != 0
        {
            self.next_call = t + animalcursor::calls::duration(wav);
        }
    }
}
impl Drop for Calls {
    fn drop(&mut self) {
        unsafe {
            self.silence();
            self.endpoint = None;
            if self.initialized {
                CoUninitialize();
            }
        }
    }
}
