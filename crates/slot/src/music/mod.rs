//! slotPlus music cart: a cart on the Game Boy Advance shelf that plays the songs in the
//! card's `Music/` folder, in the spirit of the music carts sold for the GBA. Nothing about
//! it loads until it goes in the slot.

pub mod book_scene;
pub mod books;
pub mod chapters;
pub mod cover;
pub mod dance;
pub mod decode;
pub mod library;
pub mod lid_awake;
pub mod lid_keys;
pub mod player;
pub mod playlists;
pub mod screen;
pub mod stretch;

pub use library::{has_music, music_dir, MUSIC_DIR};
pub use player::{playing, MusicPlayer};

use std::path::Path;

use slot_retro::{AvInfo, ButtonMask, CoreError, RetroCore};

/// slotPlus 3.4: the built-in player for slotPlus's audio carts: Play-On, or Book-On when
/// the cart's "ROM" is the `Audiobooks/` folder. Which is known only once it loads.
pub enum AudioCart {
    Music(Box<MusicPlayer>),
    Books(Box<books::BookPlayer>),
}

impl AudioCart {
    pub fn new() -> AudioCart {
        AudioCart::Music(Box::default())
    }

    fn core(&self) -> &dyn RetroCore {
        match self {
            AudioCart::Music(p) => p.as_ref(),
            AudioCart::Books(p) => p.as_ref(),
        }
    }

    fn core_mut(&mut self) -> &mut dyn RetroCore {
        match self {
            AudioCart::Music(p) => p.as_mut(),
            AudioCart::Books(p) => p.as_mut(),
        }
    }
}

impl Default for AudioCart {
    fn default() -> Self {
        AudioCart::new()
    }
}

/// Whether a cart's "ROM" folder is Book-On's.
fn is_books_dir(rom: &Path) -> bool {
    rom.file_name()
        .is_some_and(|n| n == slot_store::music::BOOKS_DIR)
}

impl RetroCore for AudioCart {
    fn takes_xy(&self) -> bool {
        true
    }

    fn load(&mut self, rom: &Path) -> Result<(), CoreError> {
        if is_books_dir(rom) {
            *self = AudioCart::Books(Box::default());
        }
        self.core_mut().load(rom)
    }

    fn run_frame(&mut self, input: ButtonMask) {
        self.core_mut().run_frame(input)
    }

    fn reset(&mut self) {
        self.core_mut().reset()
    }

    fn video_xrgb8888(&self) -> &[u8] {
        self.core().video_xrgb8888()
    }

    fn take_audio(&mut self) -> Vec<i16> {
        self.core_mut().take_audio()
    }

    fn serialize(&mut self) -> Result<Vec<u8>, CoreError> {
        self.core_mut().serialize()
    }

    fn unserialize(&mut self, data: &[u8]) -> Result<(), CoreError> {
        self.core_mut().unserialize(data)
    }

    fn save_ram(&self) -> Option<Vec<u8>> {
        self.core().save_ram()
    }

    fn load_save_ram(&mut self, data: &[u8]) -> Result<(), CoreError> {
        self.core_mut().load_save_ram(data)
    }

    fn av_info(&self) -> AvInfo {
        self.core().av_info()
    }
}
