//! slotPlus music cart: the one cart on the Game Boy Advance shelf that isn't a game. It's
//! there whenever the card's `Music/` folder has songs in it, and its "ROM" is that folder.

use std::path::{Path, PathBuf};

use crate::platform::Platform;
use crate::scan::Cart;

pub const MUSIC_DIR: &str = "Music";
/// The cart's name on the card: its save, play time and label go by it.
pub const MUSIC_STEM: &str = "slotPlus Music";
pub const MUSIC_TITLE: &str = "Play-On";
/// Its name under the slot on the shelf (and wherever the shelf names a cart).
pub const MUSIC_CAPTION: &str = "Play-On, Music Cart";

/// The kinds of file the cart plays.
pub const MUSIC_EXTENSIONS: [&str; 6] = ["mp3", "ogg", "oga", "flac", "wav", "m4a"];

pub fn music_dir(root: &Path) -> PathBuf {
    root.join(MUSIC_DIR)
}

pub fn is_song(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| MUSIC_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

fn hidden(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_none_or(|n| n.starts_with('.'))
}

/// Whether a folder holds a song anywhere inside it, looking `depth` folders down. It stops
/// at the first song it finds.
pub fn holds_music(dir: &Path, depth: usize) -> bool {
    let Ok(read) = std::fs::read_dir(dir) else {
        return false;
    };
    let mut folders = Vec::new();
    for entry in read.flatten() {
        let path = entry.path();
        if hidden(&path) {
            continue;
        }
        if path.is_dir() {
            folders.push(path);
        } else if is_song(&path) {
            return true;
        }
    }
    depth > 0 && folders.iter().any(|f| holds_music(f, depth - 1))
}

/// Whether the card has music for the cart to play.
pub fn has_music(root: &Path) -> bool {
    holds_music(&music_dir(root), 3)
}

/// The label slotPlus ships for the cart, in `System/`.
pub const MUSIC_LABEL: &str = "System/music_label.png";
/// The cart's plastic: white.
pub const MUSIC_SHELL: &str = "auto efefea solid";

/// The music cart: the card's own label for it if `Labels/GBA/` has one, or the one slotPlus
/// ships.
pub fn music_cart(root: &Path) -> Cart {
    let own = root
        .join("Labels")
        .join(Platform::Gba.dir_name())
        .join(format!("{MUSIC_STEM}.png"));
    let shipped = root.join(MUSIC_LABEL);
    let label = [own, shipped].into_iter().find(|p| p.is_file());
    Cart {
        platform: Platform::Gba,
        stem: MUSIC_STEM.to_string(),
        rom: music_dir(root),
        label,
        title: MUSIC_TITLE.to_string(),
        code: String::new(),
        shell: crate::ShellChoice::parse(MUSIC_SHELL),
        tags: Vec::new(),
    }
}

/// Whether a cart is one of slotPlus's own audio carts, Play-On or Book-On: they share the
/// built-in player, have no states or achievements, and play on with the lid shut.
pub fn is_music(cart: &Cart) -> bool {
    cart.platform == Platform::Gba
        && (cart.stem == MUSIC_STEM || cart.stem == BOOKS_STEM)
        && cart.rom.is_dir()
}

// slotPlus 3.4: Book-On, an audiobook cart beside Play-On, playing the card's `Audiobooks/`
// folder: a book is a folder of its parts, or one file (an `.m4b` with its chapters).
pub const BOOKS_DIR: &str = "Audiobooks";
pub const BOOKS_STEM: &str = "slotPlus Books";
pub const BOOKS_TITLE: &str = "Book-On";
pub const BOOKS_CAPTION: &str = "Book-On, Audiobook Cart";
pub const BOOKS_LABEL: &str = "System/books_label.png";
/// Its plastic: a warm amber, to tell it from Play-On's white.
pub const BOOKS_SHELL: &str = "auto e0a040 solid";
/// The kinds of file a book can be made of: Play-On's, and `.m4b`.
pub const BOOK_EXTENSIONS: [&str; 7] = ["mp3", "ogg", "oga", "flac", "wav", "m4a", "m4b"];

pub fn books_dir(root: &Path) -> PathBuf {
    root.join(BOOKS_DIR)
}

pub fn is_book_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| BOOK_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

fn holds_books(dir: &Path, depth: usize) -> bool {
    let Ok(read) = std::fs::read_dir(dir) else {
        return false;
    };
    let mut folders = Vec::new();
    for entry in read.flatten() {
        let path = entry.path();
        if hidden(&path) {
            continue;
        }
        if path.is_dir() {
            folders.push(path);
        } else if is_book_file(&path) {
            return true;
        }
    }
    depth > 0 && folders.iter().any(|f| holds_books(f, depth - 1))
}

/// Whether the card has audiobooks for Book-On.
pub fn has_books(root: &Path) -> bool {
    holds_books(&books_dir(root), 4)
}

/// Book-On: the card's own label for it if `Labels/GBA/` has one, or the one slotPlus ships.
pub fn books_cart(root: &Path) -> Cart {
    let own = root
        .join("Labels")
        .join(Platform::Gba.dir_name())
        .join(format!("{BOOKS_STEM}.png"));
    let shipped = root.join(BOOKS_LABEL);
    let label = [own, shipped].into_iter().find(|p| p.is_file());
    Cart {
        platform: Platform::Gba,
        stem: BOOKS_STEM.to_string(),
        rom: books_dir(root),
        label,
        title: BOOKS_TITLE.to_string(),
        code: String::new(),
        shell: crate::ShellChoice::parse(BOOKS_SHELL),
        tags: Vec::new(),
    }
}

/// Whether a cart is Book-On.
pub fn is_books(cart: &Cart) -> bool {
    is_music(cart) && cart.stem == BOOKS_STEM
}

/// The name an audio cart goes by under the slot.
pub fn caption(cart: &Cart) -> &'static str {
    match is_books(cart) {
        true => BOOKS_CAPTION,
        false => MUSIC_CAPTION,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn book_on_is_there_only_with_books_on_the_card() {
        let d = tempfile::tempdir().unwrap();
        assert!(!has_books(d.path()));
        let book = d.path().join("Audiobooks/An Author/A Book");
        std::fs::create_dir_all(&book).unwrap();
        std::fs::write(book.join("cover.jpg"), b"").unwrap();
        assert!(!has_books(d.path()));
        std::fs::write(book.join("Part 1.M4B"), b"").unwrap();
        assert!(has_books(d.path()));
        let cart = books_cart(d.path());
        assert!(is_music(&cart) && is_books(&cart));
        assert_eq!(cart.title, "Book-On");
        assert_eq!(caption(&cart), "Book-On, Audiobook Cart");
        assert!(!is_books(&music_cart(d.path())));
    }

    #[test]
    fn the_cart_is_there_only_with_songs_on_the_card() {
        let d = tempfile::tempdir().unwrap();
        assert!(!has_music(d.path()));
        let deep = d.path().join("Music/Artist/Album/Disc 1");
        std::fs::create_dir_all(&deep).unwrap();
        std::fs::write(deep.join("cover.jpg"), b"").unwrap();
        assert!(!has_music(d.path()), "a picture isn't music");
        std::fs::write(deep.join("01.FLAC"), b"").unwrap();
        assert!(has_music(d.path()));
        let cart = music_cart(d.path());
        assert!(is_music(&cart));
        assert_eq!(cart.title, "Play-On");
        assert_eq!(cart.label, None);
        assert!(cart.shell.is_some(), "a white cart");
        std::fs::create_dir_all(d.path().join("System")).unwrap();
        std::fs::write(d.path().join(MUSIC_LABEL), b"png").unwrap();
        assert_eq!(music_cart(d.path()).label, Some(d.path().join(MUSIC_LABEL)));
        let own = d.path().join("Labels/GBA/slotPlus Music.png");
        std::fs::create_dir_all(own.parent().unwrap()).unwrap();
        std::fs::write(&own, b"png").unwrap();
        assert_eq!(
            music_cart(d.path()).label,
            Some(own),
            "the card's own label first"
        );
    }
}
