//! slotPlus 3.4: Book-On's playback speed, with the voice's pitch kept.
//!
//! WSOLA (waveform-similarity overlap-add): the sound is cut into overlapping windows taken
//! `speed` times as far apart as they're laid down, and each window is nudged, within a few
//! milliseconds, to where it best continues the one before, so speech stays smooth rather
//! than warbling. Speed 1 passes the sound straight through.

use super::decode::{Song, OUT_RATE};

/// A window: about 23 ms at the cart's rate. Laid down half a window apart.
const N: usize = 1024;
const HOP: usize = N / 2;
/// How far a window may be nudged to fit: about 6 ms either way.
const SEEK: usize = 256;
/// How much of the song is read at a time.
const PULL: usize = 2048;

pub struct Stretch {
    /// Song frames read but not yet passed, as mono-summed and stereo.
    inp: Vec<[f32; 2]>,
    /// The song frame `inp[0]` is.
    base: u64,
    /// Where the next window is meant to come from, in `inp`.
    at: f64,
    /// Where the last window came from, so the next can continue it.
    last: Option<usize>,
    /// The second half of the last window, to add to the next one's first.
    tail: Vec<[f32; 2]>,
    /// Laid down, not yet given out.
    out: Vec<[f32; 2]>,
    ended: bool,
    window: Vec<f32>,
    /// The speed it last laid sound down at.
    speed: f32,
}

impl Default for Stretch {
    fn default() -> Self {
        Stretch::new()
    }
}

impl Stretch {
    pub fn new() -> Stretch {
        let window = (0..N)
            .map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / N as f32).cos())
            .collect();
        Stretch {
            inp: Vec::new(),
            base: 0,
            at: 0.0,
            last: None,
            tail: vec![[0.0; 2]; HOP],
            out: Vec::new(),
            ended: false,
            window,
            speed: 1.0,
        }
    }

    /// Start over from where the song is now (after it was opened or sought).
    pub fn restart(&mut self, song: &Song) {
        let w = std::mem::take(&mut self.window);
        *self = Stretch::new();
        self.window = w;
        self.base = song.position_ms() * OUT_RATE as u64 / 1000;
    }

    /// Where in the song the sound being given out came from, in milliseconds.
    pub fn position_ms(&self) -> u64 {
        // What's laid down but not yet given out (and the half-window still to come of the
        // last) came from just before where the next window is meant to.
        let behind = (self.out.len() + HOP) as f64 * self.speed as f64;
        let frames = self.base as f64 + self.at - behind;
        (frames.max(0.0) as u64) * 1000 / OUT_RATE as u64
    }

    /// Whether the song has run out and everything from it has been given out.
    pub fn ended(&self) -> bool {
        self.ended && self.out.is_empty() && self.at as usize + N > self.inp.len()
    }

    fn pull(&mut self, song: &mut Song, need: usize) {
        let mut buf = vec![0i16; PULL * 2];
        while self.inp.len() < need && !self.ended {
            let made = song.fill(&mut buf);
            for f in buf[..made * 2].chunks_exact(2) {
                self.inp
                    .push([f[0] as f32 / 32768.0, f[1] as f32 / 32768.0]);
            }
            if made < PULL || song.ended() {
                self.ended = true;
            }
        }
    }

    /// Lay down one more half-window of sound. False when there's nothing left to.
    fn grow(&mut self, song: &mut Song, speed: f32) -> bool {
        let target = self.at.round() as usize;
        self.pull(song, target + SEEK + N + HOP);
        if target + N > self.inp.len() {
            return false;
        }
        let best = match self.last {
            None => target,
            Some(last) => self.fit(last + HOP, target),
        };
        for i in 0..HOP {
            let (w0, w1) = (self.window[i], self.window[i + HOP]);
            let a = self.inp[best + i];
            let b = self.inp[best + HOP + i];
            let t = self.tail[i];
            self.out.push([t[0] + a[0] * w0, t[1] + a[1] * w0]);
            self.tail[i] = [b[0] * w1, b[1] * w1];
        }
        self.last = Some(best);
        self.at += HOP as f64 * speed as f64;
        // Drop what no window will reach again.
        let keep_from = best.min(self.at as usize).saturating_sub(SEEK);
        if keep_from > PULL {
            self.inp.drain(..keep_from);
            self.base += keep_from as u64;
            self.at -= keep_from as f64;
            self.last = Some(best - keep_from);
        }
        true
    }

    /// Where near `target` a window best continues the sound from `natural` on.
    fn fit(&self, natural: usize, target: usize) -> usize {
        let lo = target.saturating_sub(SEEK);
        let hi = (target + SEEK).min(self.inp.len().saturating_sub(N));
        if natural + HOP > self.inp.len() || lo >= hi {
            return target.min(hi);
        }
        let score = |k: usize| -> f32 {
            let mut s = 0.0;
            let mut i = 0;
            while i < HOP {
                let a = self.inp[natural + i];
                let b = self.inp[k + i];
                s += (a[0] + a[1]) * (b[0] + b[1]);
                i += 4;
            }
            s
        };
        // A coarse look, then a fine one around the best.
        let mut best = (lo, f32::MIN);
        let mut k = lo;
        while k <= hi {
            let s = score(k);
            if s > best.1 {
                best = (k, s);
            }
            k += 4;
        }
        for k in best.0.saturating_sub(3).max(lo)..=(best.0 + 3).min(hi) {
            let s = score(k);
            if s > best.1 {
                best = (k, s);
            }
        }
        best.0
    }

    /// Fill `out` with interleaved stereo at `speed`; returns how many frames came from the
    /// song (the rest is silence, once it has run out).
    pub fn fill(&mut self, song: &mut Song, out: &mut [i16], speed: f32) -> usize {
        let want = out.len() / 2;
        self.speed = speed;
        while self.out.len() < want {
            if !self.grow(song, speed) {
                break;
            }
        }
        let made = self.out.len().min(want);
        for (i, f) in self.out.drain(..made).enumerate() {
            out[i * 2] = (f[0].clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
            out[i * 2 + 1] = (f[1].clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        }
        out[made * 2..].fill(0);
        if made < want {
            self.ended = true;
        }
        made
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::decode::tests::wav;

    #[test]
    fn faster_takes_less_time_and_keeps_the_pitch() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("tone.wav");
        wav(&path, 44_100, 2, 4.0);
        for speed in [1.5f32, 0.8, 2.0] {
            let mut song = Song::open(&path).unwrap();
            let mut s = Stretch::new();
            s.restart(&song);
            let mut all = Vec::new();
            let mut buf = vec![0i16; 1470];
            loop {
                let made = s.fill(&mut song, &mut buf, speed);
                all.extend_from_slice(&buf[..made * 2]);
                if made < buf.len() / 2 {
                    break;
                }
            }
            let secs = all.len() as f32 / 2.0 / OUT_RATE as f32;
            let want = 4.0 / speed;
            assert!((secs - want).abs() < 0.15, "{speed}x: {secs} s, not {want}");
            // The tone's pitch: 440 Hz is 880 crossings of zero a second, at any speed.
            let left: Vec<i16> = all.iter().step_by(2).copied().collect();
            let mid = &left[left.len() / 4..left.len() * 3 / 4];
            let crossings = mid.windows(2).filter(|w| (w[0] < 0) != (w[1] < 0)).count() as f32;
            let hz = crossings / 2.0 / (mid.len() as f32 / OUT_RATE as f32);
            assert!((hz - 440.0).abs() < 15.0, "{speed}x plays at {hz} Hz");
            assert!(mid.iter().any(|v| v.abs() > 8_000), "and loud");
        }
    }

    #[test]
    fn where_it_is_follows_the_song_not_the_clock() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("tone.wav");
        wav(&path, 44_100, 2, 6.0);
        let mut song = Song::open(&path).unwrap();
        let mut s = Stretch::new();
        s.restart(&song);
        let mut buf = vec![0i16; 2 * 44_100];
        s.fill(&mut song, &mut buf, 2.0);
        let at = s.position_ms();
        assert!(
            (1_900..=2_100).contains(&at),
            "a second at 2x is two of the song: {at}"
        );
    }
}
