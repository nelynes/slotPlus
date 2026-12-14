//! slotPlus 3.3: the player's own PICO-8 at slot's volume.
//!
//! slot sets its volume itself, on the sound it plays, so the sound card's own level never
//! moves. PICO-8 plays through `plug:slotplus` (`System/pico8/run.sh` writes it into the
//! `.asoundrc` PICO-8 is started with): ALSA's softvol in front of the usual output, with a
//! control of its own on the card that `slot --pico8-guard` moves when the volume keys are
//! pressed.

/// The PCM PICO-8 plays through, and the softvol control in it.
pub const PCM: &str = "plug:slotplus";
pub const CONTROL: &str = "slotPlus PICO-8 Volume";
/// softvol's steps, from `min_dB` (run.sh) up to 0 dB.
pub const RESOLUTION: i64 = 256;
pub const MIN_DB: f32 = -60.0;

/// The softvol step for one of slot's volume levels (0 to 100): the same loudness slot plays
/// at, its gain being the level squared, put on softvol's steps, even in decibels. 0 is
/// silent, as softvol mutes its lowest step.
pub fn step(level: u8) -> i64 {
    if level == 0 {
        return 0;
    }
    let gain = crate::audio::volume::gain(level);
    let db = (20.0 * gain.log10()).max(MIN_DB);
    let step = ((db - MIN_DB) / -MIN_DB * (RESOLUTION - 1) as f32).round() as i64;
    step.clamp(1, RESOLUTION - 1)
}

#[cfg(unix)]
mod alsa {
    use std::ffi::{c_char, c_int, c_long, c_uint, c_void, CString};

    use libloading::Library;

    const SND_PCM_STREAM_PLAYBACK: c_int = 0;
    const SND_CTL_ELEM_IFACE_MIXER: c_int = 2;

    type PcmOpen = unsafe extern "C" fn(*mut *mut c_void, *const c_char, c_int, c_int) -> c_int;
    type Close = unsafe extern "C" fn(*mut c_void) -> c_int;
    type CtlOpen = unsafe extern "C" fn(*mut *mut c_void, *const c_char, c_int) -> c_int;
    type ValueMalloc = unsafe extern "C" fn(*mut *mut c_void) -> c_int;
    type ValueFree = unsafe extern "C" fn(*mut c_void);
    type SetInterface = unsafe extern "C" fn(*mut c_void, c_int);
    type SetName = unsafe extern "C" fn(*mut c_void, *const c_char);
    type SetInteger = unsafe extern "C" fn(*mut c_void, c_uint, c_long);
    type ElemWrite = unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int;

    fn lib() -> Option<Library> {
        unsafe { Library::new("libasound.so.2") }
            .or_else(|_| unsafe { Library::new("libasound.so") })
            .ok()
    }

    /// Open and close the PCM, which has softvol put its control on the card: true if it
    /// opened.
    pub fn open_pcm(name: &str) -> bool {
        let Some(lib) = lib() else {
            return false;
        };
        let Ok(name) = CString::new(name) else {
            return false;
        };
        unsafe {
            let (Ok(open), Ok(close)) = (
                lib.get::<PcmOpen>(b"snd_pcm_open\0"),
                lib.get::<Close>(b"snd_pcm_close\0"),
            ) else {
                return false;
            };
            let mut pcm: *mut c_void = std::ptr::null_mut();
            if open(&mut pcm, name.as_ptr(), SND_PCM_STREAM_PLAYBACK, 0) < 0 || pcm.is_null() {
                return false;
            }
            close(pcm);
        }
        true
    }

    /// Set both channels of a mixer control on card 0: true if written.
    pub fn set_control(name: &str, value: i64) -> bool {
        let Some(lib) = lib() else {
            return false;
        };
        let (Ok(card), Ok(name)) = (CString::new("hw:0"), CString::new(name)) else {
            return false;
        };
        unsafe {
            let (Ok(open), Ok(close), Ok(malloc), Ok(free), Ok(iface), Ok(set_name)) = (
                lib.get::<CtlOpen>(b"snd_ctl_open\0"),
                lib.get::<Close>(b"snd_ctl_close\0"),
                lib.get::<ValueMalloc>(b"snd_ctl_elem_value_malloc\0"),
                lib.get::<ValueFree>(b"snd_ctl_elem_value_free\0"),
                lib.get::<SetInterface>(b"snd_ctl_elem_value_set_interface\0"),
                lib.get::<SetName>(b"snd_ctl_elem_value_set_name\0"),
            ) else {
                return false;
            };
            let (Ok(set_integer), Ok(write)) = (
                lib.get::<SetInteger>(b"snd_ctl_elem_value_set_integer\0"),
                lib.get::<ElemWrite>(b"snd_ctl_elem_write\0"),
            ) else {
                return false;
            };
            let mut ctl: *mut c_void = std::ptr::null_mut();
            if open(&mut ctl, card.as_ptr(), 0) < 0 || ctl.is_null() {
                return false;
            }
            let mut v: *mut c_void = std::ptr::null_mut();
            if malloc(&mut v) < 0 || v.is_null() {
                close(ctl);
                return false;
            }
            iface(v, SND_CTL_ELEM_IFACE_MIXER);
            set_name(v, name.as_ptr());
            set_integer(v, 0, value as c_long);
            set_integer(v, 1, value as c_long);
            let written = write(ctl, v) >= 0;
            free(v);
            close(ctl);
            written
        }
    }
}

/// Put PICO-8's volume at one of slot's levels (0 when muted).
#[cfg(unix)]
pub fn set(level: u8) -> bool {
    let written = alsa::set_control(CONTROL, step(level));
    if !written {
        eprintln!("slot: pico8 sound: could not set {CONTROL}");
    }
    written
}

#[cfg(not(unix))]
pub fn set(_level: u8) -> bool {
    false
}

/// `slot --pico8-sound ROOT`, from run.sh before PICO-8 starts: open `plug:slotplus` once, so
/// its control is on the card, and put it at slot's volume, so PICO-8's first sound is already
/// as loud as slot's. 0 if PICO-8 can play through it; otherwise run.sh leaves PICO-8 on the
/// usual output, at the card's own level.
#[cfg(unix)]
pub fn prepare(root: &std::path::Path) -> i32 {
    use slot_power::Platform;
    if !alsa::open_pcm(PCM) {
        eprintln!("slot: pico8 sound: {PCM} does not open");
        return 1;
    }
    let state = slot_store::read_slot_state(root);
    let headphones = slot_power::DevicePlatform::new(root.to_path_buf()).headphones();
    let (level, muted) = match headphones {
        true => (state.volume_hp, state.muted_hp),
        false => (state.volume, state.muted),
    };
    let level = if muted {
        0
    } else {
        level.min(slot_store::volume_cap(&state))
    };
    match set(level) {
        true => {
            eprintln!("slot: pico8 sound: {PCM} at {level}");
            0
        }
        false => 1,
    }
}

#[cfg(not(unix))]
pub fn prepare(_root: &std::path::Path) -> i32 {
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn softvol_steps_follow_slots_volume() {
        assert_eq!(step(0), 0);
        assert_eq!(step(100), RESOLUTION - 1);
        // Half slot's level is a quarter of the gain, -12 dB: a fifth of the way down.
        assert_eq!(step(50), 204);
        // The quietest levels stay above softvol's silent step.
        assert_eq!(step(1), 1);
        assert_eq!(step(5), 34);
        let steps: Vec<i64> = (0..=100).step_by(5).map(step).collect();
        assert!(steps.windows(2).all(|w| w[0] <= w[1]));
    }
}
