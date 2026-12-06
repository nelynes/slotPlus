mod common;

use std::time::{Duration, Instant};

use slot::app::Phase;
use slot::session::Session;
use slot_input::{Action, Btn, RawEvent};
use std::sync::atomic::Ordering;

fn song(path: &std::path::Path) {
    // A second and a half of quiet WAV.
    song_of(path, 33_075);
}

fn song_of(path: &std::path::Path, frames: u32) {
    let rate = 22_050u32;
    let mut b = Vec::new();
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + frames * 2).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    for v in [
        16u32.to_le_bytes().to_vec(),
        1u16.to_le_bytes().to_vec(),
        1u16.to_le_bytes().to_vec(),
    ] {
        b.extend_from_slice(&v);
    }
    b.extend_from_slice(&rate.to_le_bytes());
    b.extend_from_slice(&(rate * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&(frames * 2).to_le_bytes());
    b.extend(std::iter::repeat_n(0u8, (frames * 2) as usize));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, b).unwrap();
}

/// The player says what's playing through one static for the whole process, so these
/// tests, each with a player of its own, take turns.
static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn until(s: &mut Session, what: &str, done: impl Fn(&Session) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !done(s) {
        assert!(Instant::now() < deadline, "{what} never happened");
        s.update(1.0 / 60.0);
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn shutting_the_lid_on_a_playing_song_only_turns_the_screen_off() {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let d = common::tmp_root_with_carts(&[]);
    song(&d.path().join("Music/01 Song.wav"));
    common::clocked(d.path());
    let mut s = Session::boot(d.path().to_path_buf());
    let (power, backlight) = common::panel(d.path(), Duration::from_secs(300));
    s.app_mut().set_power(power);
    s.feed([RawEvent::Down(Btn::A)], 16);
    s.feed([RawEvent::Up(Btn::A)], 32);
    until(&mut s, "seating", |s| {
        matches!(s.app().phase(), Phase::Playing { .. })
    });
    // A plays the first song.
    s.feed([RawEvent::Down(Btn::A)], 300);
    let root = d.path().to_path_buf();
    until(&mut s, "playing", |_| slot::music::playing(&root));
    s.feed([RawEvent::Up(Btn::A)], 400);
    let lit = backlight.load(Ordering::Relaxed);

    // While a song plays, Up and Down still reach the player (the More box needs them);
    // the volume is the handheld's own buttons.
    assert!(s.app().taken_buttons().is_empty());
    let before = s.app().volume();
    s.app_mut().apply(Action::GbaDown(Btn::Down));
    s.app_mut().apply(Action::GbaDown(Btn::Up));
    assert_eq!(
        s.app().volume(),
        before,
        "Up and Down leave the volume alone"
    );
    s.app_mut().apply(Action::VolumeDown);
    assert!(s.app().volume() < before, "the volume buttons turn it down");
    s.app_mut().apply(Action::VolumeUp);

    s.app_mut().apply(Action::LidClose);
    assert!(s.app().music_dark());
    assert!(
        matches!(s.app().phase(), Phase::Playing { .. }),
        "still playing"
    );
    s.update(1.0 / 60.0);
    assert!(
        s.app().lid_awake_at().is_some(),
        "the lid watcher is told the music plays on"
    );
    assert_eq!(backlight.load(Ordering::Relaxed), 0, "the screen is off");
    s.app_mut().apply(Action::LidOpen);
    assert!(!s.app().music_dark());
    assert_eq!(backlight.load(Ordering::Relaxed), lit, "and back on");
    s.update(1.0 / 60.0);
    assert!(
        s.app().lid_awake_at().is_none(),
        "with the lid open the watcher counts as ever"
    );

    s.app_mut().apply(Action::LidClose);
    assert!(s.app().music_dark());
    until(&mut s, "sleep once the music ends", |s| {
        matches!(s.app().phase(), Phase::Doze { .. })
    });
    assert!(!s.app().music_dark());
    s.update(1.0 / 60.0);
    assert!(
        s.app().lid_awake_at().is_none(),
        "once the music stops the watcher counts as ever"
    );
    s.app_mut().apply(Action::LidOpen);
    assert!(matches!(s.app().phase(), Phase::Playing { .. }));
}

#[test]
fn shutting_the_lid_with_no_song_playing_sleeps_as_ever() {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let d = common::tmp_root_with_carts(&[]);
    song(&d.path().join("Music/01 Song.wav"));
    common::clocked(d.path());
    let mut s = Session::boot(d.path().to_path_buf());
    s.feed([RawEvent::Down(Btn::A)], 16);
    s.feed([RawEvent::Up(Btn::A)], 32);
    until(&mut s, "seating", |s| {
        matches!(s.app().phase(), Phase::Playing { .. })
    });
    assert!(
        s.app().taken_buttons().is_empty(),
        "Up and Down are the player's to browse with"
    );
    s.app_mut().apply(Action::LidClose);
    assert!(matches!(s.app().phase(), Phase::Doze { .. }));
}

/// slotPlus 3.3: with the lid shut on a playing song, the shoulder buttons do Play-On's lid
/// jobs (by default L2 plays and pauses, and here R1 is the volume), not for a moment
/// after the lid shuts, and they don't reach the player as its own L and R.
#[test]
fn the_shoulder_buttons_do_their_lid_jobs_once_the_lid_has_been_shut_a_moment() {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let d = common::tmp_root_with_carts(&[]);
    // A minute of quiet, so it plays on past the moment the buttons wait.
    song_of(&d.path().join("Music/01 Song.wav"), 22_050 * 60);
    common::clocked(d.path());
    let mut s = Session::boot(d.path().to_path_buf());
    let (power, _backlight) = common::panel(d.path(), Duration::from_secs(300));
    s.app_mut().set_power(power);
    s.feed([RawEvent::Down(Btn::A)], 16);
    s.feed([RawEvent::Up(Btn::A)], 32);
    until(&mut s, "seating", |s| {
        matches!(s.app().phase(), Phase::Playing { .. })
    });
    s.feed([RawEvent::Down(Btn::A)], 300);
    let root = d.path().to_path_buf();
    until(&mut s, "playing", |_| slot::music::playing(&root));
    s.feed([RawEvent::Up(Btn::A)], 400);

    s.app_mut().apply(Action::LidClose);
    assert!(s.app().music_dark());
    assert!(!s.app().lid_keys_live(), "not straight after the lid shuts");
    s.feed([RawEvent::Down(Btn::L2)], 500);
    s.feed([RawEvent::Up(Btn::L2)], 520);
    for _ in 0..20 {
        s.update(1.0 / 60.0);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(slot::music::playing(&root), "a press in the first moment does nothing");

    until(&mut s, "the lid buttons", |s| s.app().lid_keys_live());
    s.feed([RawEvent::Down(Btn::L2)], 5_000);
    s.feed([RawEvent::Up(Btn::L2)], 5_020);
    until(&mut s, "L2 to pause the song", |_| {
        !slot::music::playing(&root)
    });
    // Paused from the lid, it stays awake for the press that plays it again.
    for _ in 0..30 {
        s.update(1.0 / 60.0);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(s.app().music_dark(), "a lid pause doesn't put it to sleep");
    s.feed([RawEvent::Down(Btn::L2)], 6_000);
    s.feed([RawEvent::Up(Btn::L2)], 6_020);
    until(&mut s, "L2 to play the song again", |_| {
        slot::music::playing(&root)
    });
    // Left paused, it sleeps in the end, as a shut lid does.
    s.feed([RawEvent::Down(Btn::L2)], 7_000);
    s.feed([RawEvent::Up(Btn::L2)], 7_020);
    until(&mut s, "L2 to pause it again", |_| {
        !slot::music::playing(&root)
    });
    s.update(1.0 / 60.0);
    s.update(11.0 * 60.0);
    until(&mut s, "sleep, ten minutes on", |s| !s.app().music_dark());
}

/// slotPlus 3.3: with the lid shut nobody can see that a song won't play, so Next goes on
/// past it to one that will, rather than stopping (and so sleeping).
#[test]
fn with_the_lid_shut_next_passes_over_a_song_that_wont_play() {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let d = common::tmp_root_with_carts(&[]);
    song_of(&d.path().join("Music/01 Song.wav"), 22_050 * 60);
    std::fs::write(d.path().join("Music/02 Broken Song.mp3"), b"not a song at all").unwrap();
    song_of(&d.path().join("Music/03 Song.wav"), 22_050 * 60);
    common::clocked(d.path());
    let mut s = Session::boot(d.path().to_path_buf());
    let (power, _backlight) = common::panel(d.path(), Duration::from_secs(300));
    s.app_mut().set_power(power);
    s.feed([RawEvent::Down(Btn::A)], 16);
    s.feed([RawEvent::Up(Btn::A)], 32);
    until(&mut s, "seating", |s| {
        matches!(s.app().phase(), Phase::Playing { .. })
    });
    s.feed([RawEvent::Down(Btn::A)], 300);
    let root = d.path().to_path_buf();
    until(&mut s, "playing", |_| slot::music::playing(&root));
    s.feed([RawEvent::Up(Btn::A)], 400);

    s.app_mut().apply(Action::LidClose);
    until(&mut s, "the lid buttons", |s| s.app().lid_keys_live());
    s.feed([RawEvent::Down(Btn::R1)], 5_000);
    s.feed([RawEvent::Up(Btn::R1)], 5_020);
    for _ in 0..30 {
        s.update(1.0 / 60.0);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(slot::music::playing(&root), "on to the third song");
    assert!(s.app().music_dark(), "still playing on with the lid shut");
}

/// slotPlus 3.3: with Accidental Hit Prevention on, a tap of a shoulder button with the lid
/// shut does nothing; held half a second, it does its job.
#[test]
fn with_hit_prevention_a_tap_does_nothing_and_a_hold_works() {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let d = common::tmp_root_with_carts(&[]);
    song_of(&d.path().join("Music/01 Song.wav"), 22_050 * 60);
    common::clocked(d.path());
    let mut s = Session::boot(d.path().to_path_buf());
    let (power, _backlight) = common::panel(d.path(), Duration::from_secs(300));
    s.app_mut().set_power(power);
    let mut t = 16;
    let mut tap = |s: &mut Session, b: Btn| {
        s.feed([RawEvent::Down(b)], t);
        for _ in 0..6 {
            s.update(1.0 / 60.0);
            std::thread::sleep(Duration::from_millis(5));
        }
        s.feed([RawEvent::Up(b)], t + 40);
        for _ in 0..6 {
            s.update(1.0 / 60.0);
            std::thread::sleep(Duration::from_millis(5));
        }
        t += 100;
    };
    tap(&mut s, Btn::A);
    until(&mut s, "seating", |s| {
        matches!(s.app().phase(), Phase::Playing { .. })
    });
    tap(&mut s, Btn::A);
    let root = d.path().to_path_buf();
    until(&mut s, "playing", |_| slot::music::playing(&root));
    // More (X), Up round to Lid Buttons, A, Up round to Hit Prevention, A, then X to close.
    for b in [Btn::X, Btn::Up, Btn::A, Btn::Up, Btn::A, Btn::X] {
        tap(&mut s, b);
    }
    until(&mut s, "hit prevention on", |_| {
        slot::music::lid_keys::hold()
    });

    s.app_mut().apply(Action::LidClose);
    until(&mut s, "the lid buttons", |s| s.app().lid_keys_live());
    let now = s.app().now() + 10_000;
    s.feed([RawEvent::Down(Btn::L2)], now);
    s.feed([RawEvent::Up(Btn::L2)], now + 100);
    for _ in 0..30 {
        s.update(1.0 / 60.0);
        s.feed([], now + 700);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(slot::music::playing(&root), "a tap does nothing");
    s.feed([RawEvent::Down(Btn::L2)], now + 1_000);
    s.feed([], now + 1_300);
    for _ in 0..10 {
        s.update(1.0 / 60.0);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(slot::music::playing(&root), "not yet, at 300 ms");
    s.feed([], now + 1_550);
    until(&mut s, "a held L2 to pause the song", |_| {
        !slot::music::playing(&root)
    });
    s.feed([RawEvent::Up(Btn::L2)], now + 1_600);
}
