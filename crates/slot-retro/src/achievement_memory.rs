use std::ops::Range;

pub const ACHIEVEMENT_RAM_SIZE: usize = 0x58000;
/// slotPlus (GKD): the N64's 8 MB of RDRAM (4 MB, and the Expansion Pak's 4 more), which
/// RetroAchievements numbers from 0. Only an N64 game's snapshots are this big.
pub const N64_ACHIEVEMENT_RAM_SIZE: usize = 0x800000;
/// The RetroAchievements console ID of the N64 (rcheevos rc_consoles.h).
pub const N64_CONSOLE: u32 = 2;

/// The RetroAchievements console ID of the 32X (rcheevos rc_consoles.h).
pub const X32_CONSOLE: u32 = 10;
/// slotPlus (GKD): a 32X snapshot: the 68000's 64 KB, the 32X's 256 KB of SDRAM from 0x10000,
/// and the cart's save RAM from 0x50000 (rcheevos consoleinfo.c). A little more than the
/// others'.
pub const X32_ACHIEVEMENT_RAM_SIZE: usize = 0x60000;

/// slotPlus (GKD): an N64 snapshot is copied in blocks of this size, only those its
/// achievement set reads: copying all 8 MB every frame cost the emulator time and pushed its
/// own data out of the cache (2026-12-15).
pub const ACHIEVEMENT_BLOCK: usize = 0x10000;
/// One bit for each block of an N64 snapshot: 128 blocks.
pub type AchievementBlocks = [u64; N64_ACHIEVEMENT_RAM_SIZE / ACHIEVEMENT_BLOCK / 64];

/// slotPlus (GKD): whether a console's snapshots are copied by block. Only the N64's are big
/// enough for it to matter; the others' are 352 KB at most and copied whole.
pub fn copies_by_block(console: u32) -> bool {
    console == N64_CONSOLE
}

/// slotPlus (GKD): the size of a snapshot of a console's memory, as RetroAchievements numbers it.
pub fn achievement_ram_size(console: u32) -> usize {
    match console {
        N64_CONSOLE => N64_ACHIEVEMENT_RAM_SIZE,
        X32_CONSOLE => X32_ACHIEVEMENT_RAM_SIZE,
        _ => ACHIEVEMENT_RAM_SIZE,
    }
}

/// slotPlus 3.4: RetroAchievements' console ID for the Nintendo DS, whose memory is checked
/// where the core keeps it (`RetroCore::achievement_spans`) instead of copied every frame.
pub const DS_CONSOLE: u32 = 18;

/// slotPlus 3.4: a stretch of RetroAchievements' address space for a console checked live,
/// and where the core keeps it. Laid out as `slot_live_span` in the achievements runtime.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiveSpan {
    pub start: usize,
    pub len: usize,
    pub ptr: *const u8,
}

// The memory belongs to the core, which lives on the emulator's thread; a span is only read
// there, between frames.
unsafe impl Send for LiveSpan {}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AchievementRegion {
    pub start: usize,
    pub len: usize,
}

/// Valid spans in a snapshot indexed by RetroAchievements addresses.
/// Fixed storage keeps per-frame snapshots free of metadata allocations.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AchievementMemory {
    regions: [AchievementRegion; 16],
    count: usize,
}

impl AchievementMemory {
    pub fn new(ranges: impl IntoIterator<Item = Range<usize>>) -> Self {
        let mut memory = Self::default();
        for range in ranges {
            memory.push(range);
        }
        memory
    }

    pub(crate) fn push(&mut self, range: Range<usize>) {
        assert!(range.start <= range.end && range.end <= N64_ACHIEVEMENT_RAM_SIZE);
        if range.is_empty() {
            return;
        }
        self.regions[self.count] = AchievementRegion {
            start: range.start,
            len: range.end - range.start,
        };
        self.count += 1;
    }

    pub fn regions(&self) -> &[AchievementRegion] {
        &self.regions[..self.count]
    }
}
