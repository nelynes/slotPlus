use std::ops::Range;

pub const ACHIEVEMENT_RAM_SIZE: usize = 0x58000;
/// slotPlus (GKD): the N64's 8 MB of RDRAM (4 MB, and the Expansion Pak's 4 more), which
/// RetroAchievements numbers from 0. Only an N64 game's snapshots are this big.
pub const N64_ACHIEVEMENT_RAM_SIZE: usize = 0x800000;
/// The RetroAchievements console ID of the N64 (rcheevos rc_consoles.h).
pub const N64_CONSOLE: u32 = 2;

/// slotPlus (GKD): the size of a snapshot of a console's memory, as RetroAchievements numbers it.
pub fn achievement_ram_size(console: u32) -> usize {
    match console {
        N64_CONSOLE => N64_ACHIEVEMENT_RAM_SIZE,
        _ => ACHIEVEMENT_RAM_SIZE,
    }
}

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
