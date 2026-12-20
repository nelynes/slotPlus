use slot_retro::{AchievementMemory, AchievementRegion};
use std::ffi::{c_char, c_int, c_void, CString};
use std::ptr::NonNull;

unsafe extern "C" {
    fn rc_runtime_alloc() -> *mut c_void;
    fn rc_runtime_destroy(runtime: *mut c_void);
    fn rc_runtime_activate_achievement(
        runtime: *mut c_void,
        id: u32,
        definition: *const c_char,
        lua: *mut c_void,
        funcs: c_int,
    ) -> c_int;
    fn rc_runtime_deactivate_achievement(runtime: *mut c_void, id: u32);
    fn rc_runtime_reset(runtime: *mut c_void);
    fn rc_runtime_activate_richpresence(
        runtime: *mut c_void,
        script: *const c_char,
        lua: *mut c_void,
        funcs: c_int,
    ) -> c_int;
    fn slot_ra_frame(
        runtime: *mut c_void,
        ram: *const u8,
        regions: *const AchievementRegion,
        region_count: usize,
        earned: *mut u32,
        capacity: usize,
        presence: *mut c_char,
        presence_size: usize,
        present: *const u64,
        read: *mut u64,
    ) -> usize;
    fn slot_ra_frame_live(
        runtime: *mut c_void,
        spans: *const slot_retro::LiveSpan,
        span_count: usize,
        earned: *mut u32,
        capacity: usize,
        presence: *mut c_char,
        presence_size: usize,
        want_presence: c_int,
    ) -> usize;
}

pub(crate) struct Runtime {
    ptr: NonNull<c_void>,
    earned: Vec<u32>,
    presence: [u8; 1024],
    script: String,
}

impl Runtime {
    pub fn new() -> Option<Self> {
        Some(Self {
            ptr: NonNull::new(unsafe { rc_runtime_alloc() })?,
            earned: Vec::new(),
            presence: [0; 1024],
            script: String::new(),
        })
    }

    pub fn activate(&mut self, id: u32, definition: &str) -> bool {
        let Ok(definition) = CString::new(definition) else {
            return false;
        };
        let result = unsafe {
            rc_runtime_activate_achievement(
                self.ptr.as_ptr(),
                id,
                definition.as_ptr(),
                std::ptr::null_mut(),
                0,
            )
        };
        if result == 0 {
            self.earned.push(0);
        }
        result == 0
    }

    pub fn activate_presence(&mut self, script: &str) -> bool {
        if !script.is_empty() && script == self.script {
            return true;
        }
        self.presence.fill(0);
        let activate = |script: &str| {
            let Ok(script) = CString::new(script) else {
                return false;
            };
            unsafe {
                rc_runtime_activate_richpresence(
                    self.ptr.as_ptr(),
                    script.as_ptr(),
                    std::ptr::null_mut(),
                    0,
                ) == 0
            }
        };
        if activate(script) {
            self.script = script.into();
            true
        } else {
            // A failed replacement must not continue reporting the previous script.
            activate("Display:\n ");
            self.script.clear();
            false
        }
    }

    pub fn presence(&self) -> String {
        let len = self
            .presence
            .iter()
            .position(|b| *b == 0)
            .unwrap_or(self.presence.len());
        String::from_utf8_lossy(&self.presence[..len])
            .trim()
            .to_owned()
    }

    pub fn deactivate(&mut self, id: u32) {
        unsafe {
            rc_runtime_deactivate_achievement(self.ptr.as_ptr(), id);
        }
    }

    pub fn reset(&mut self) {
        unsafe {
            rc_runtime_reset(self.ptr.as_ptr());
        }
    }

    #[cfg(test)]
    pub fn frame(&mut self, ram: &[u8], valid: &AchievementMemory) -> &[u32] {
        self.frame_in(ram, valid, None, &mut [0; 2])
    }

    /// slotPlus (GKD): as `frame`, for a snapshot holding only the blocks in `present`
    /// (`slot_retro::ACHIEVEMENT_BLOCK` bytes each); a read outside them voids the frame. The
    /// blocks it read are marked in `read`.
    pub fn frame_in(
        &mut self,
        ram: &[u8],
        valid: &AchievementMemory,
        present: Option<&slot_retro::AchievementBlocks>,
        read: &mut slot_retro::AchievementBlocks,
    ) -> &[u32] {
        // Every region rcheevos may read is inside the snapshot.
        assert!(valid.regions().iter().all(|r| r.start + r.len <= ram.len()));
        let count = unsafe {
            slot_ra_frame(
                self.ptr.as_ptr(),
                ram.as_ptr(),
                valid.regions().as_ptr(),
                valid.regions().len(),
                self.earned.as_mut_ptr(),
                self.earned.len(),
                self.presence.as_mut_ptr().cast(),
                self.presence.len(),
                present.map_or(std::ptr::null(), |p| p.as_ptr()),
                read.as_mut_ptr(),
            )
        };
        &self.earned[..count]
    }
}

impl Runtime {
    /// slotPlus 3.4: a frame checked against the core's memory where it lies (see
    /// `slot_ra_frame_live`); the rich presence is worked out only when asked for.
    pub fn frame_live(&mut self, spans: &[slot_retro::LiveSpan], presence: bool) -> &[u32] {
        let count = unsafe {
            slot_ra_frame_live(
                self.ptr.as_ptr(),
                spans.as_ptr(),
                spans.len(),
                self.earned.as_mut_ptr(),
                self.earned.len(),
                self.presence.as_mut_ptr().cast(),
                self.presence.len(),
                c_int::from(presence),
            )
        };
        &self.earned[..count]
    }
}

// slotPlus 3.4: a game's runtime moves between the achievements worker and, for a console
// checked live, the emulator's thread; a lock keeps them from using it at once.
unsafe impl Send for Runtime {}

impl Drop for Runtime {
    fn drop(&mut self) {
        unsafe {
            rc_runtime_destroy(self.ptr.as_ptr());
        }
    }
}

#[cfg(test)]
mod live_tests {
    use super::*;
    use slot_retro::LiveSpan;

    fn spans(main: &[u8], dtcm: &[u8]) -> [LiveSpan; 2] {
        [
            LiveSpan {
                start: 0,
                len: main.len(),
                ptr: main.as_ptr(),
            },
            LiveSpan {
                start: 0x100_0000,
                len: dtcm.len(),
                ptr: dtcm.as_ptr(),
            },
        ]
    }

    #[test]
    fn a_ds_achievement_is_earned_from_memory_where_it_lies() {
        let mut runtime = Runtime::new().unwrap();
        // One in main RAM, high up where a copied frame never reached; one in DTCM.
        assert!(runtime.activate(1, "0xH3ffff0=5"));
        assert!(runtime.activate(2, "0xH1000010=7"));
        let mut main = vec![0u8; 0x40_0000];
        let mut dtcm = vec![0u8; 0x4000];
        for _ in 0..3 {
            assert!(runtime.frame_live(&spans(&main, &dtcm), false).is_empty());
        }
        main[0x3f_fff0] = 5;
        assert_eq!(runtime.frame_live(&spans(&main, &dtcm), false), &[1]);
        dtcm[0x10] = 7;
        assert_eq!(runtime.frame_live(&spans(&main, &dtcm), true), &[2]);
    }

    #[test]
    fn a_read_outside_the_ds_memory_earns_nothing() {
        let mut runtime = Runtime::new().unwrap();
        // Past the end of DTCM: the core has no such memory.
        assert!(runtime.activate(1, "0xH1004000=0"));
        let (main, dtcm) = (vec![0u8; 0x40_0000], vec![0u8; 0x4000]);
        for _ in 0..4 {
            assert!(runtime.frame_live(&spans(&main, &dtcm), false).is_empty());
        }
    }
}
