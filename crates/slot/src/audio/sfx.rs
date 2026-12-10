const INSERT: &[u8] = include_bytes!("../../assets/insert.pcm");
const EJECT: &[u8] = include_bytes!("../../assets/eject.pcm");
#[cfg(feature = "nds")]
const DS_INSERT: &[u8] = include_bytes!("../../assets/ds_insert.pcm");
#[cfg(feature = "nds")]
const DS_EJECT: &[u8] = include_bytes!("../../assets/ds_eject.pcm");
const PRINT_BUZZ: &[u8] = include_bytes!("../../../../assets/server/buzz.pcm");
const TEAR: &[u8] = include_bytes!("../../../../assets/server/tear.pcm");
/// slotPlus: shrink wrap ripping off a cart, 480 ms at 48 kHz (tools/sfx/wrap_tear.py).
const WRAP_TEAR: &[u8] = include_bytes!("../../assets/wrap_tear.pcm");
/// Original, softly enveloped two-note chime, 240 ms at 48 kHz.
const ACHIEVEMENT: &[u8] = include_bytes!("../../assets/achievement.pcm");
/// slotPlus 3.3: a chip soldered into its socket, a quick sizzle, 300 ms at 48 kHz
/// (tools/sfx/solder.py).
const SOLDER: &[u8] = include_bytes!("../../assets/solder.pcm");
const ASSET_HZ: f32 = 48_000.0;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Sfx {
    Insert,
    Eject,
    #[cfg(feature = "nds")]
    DsInsert,
    #[cfg(feature = "nds")]
    DsEject,
    PrintBuzz,
    Tear,
    WrapTear,
    Achievement,
    Solder,
}

impl Sfx {
    pub fn lead(self) -> f32 {
        match self {
            Sfx::Insert => 0.097,
            Sfx::Eject => 0.021,
            #[cfg(feature = "nds")]
            Sfx::DsInsert => 0.541,
            #[cfg(feature = "nds")]
            Sfx::DsEject => 0.011,
            Sfx::PrintBuzz | Sfx::Tear | Sfx::WrapTear => 0.0,
            Sfx::Achievement | Sfx::Solder => 0.0,
        }
    }

    fn pcm(self) -> &'static [u8] {
        match self {
            Sfx::Insert => INSERT,
            Sfx::Eject => EJECT,
            #[cfg(feature = "nds")]
            Sfx::DsInsert => DS_INSERT,
            #[cfg(feature = "nds")]
            Sfx::DsEject => DS_EJECT,
            Sfx::PrintBuzz => PRINT_BUZZ,
            Sfx::Tear => TEAR,
            Sfx::WrapTear => WRAP_TEAR,
            Sfx::Achievement => ACHIEVEMENT,
            Sfx::Solder => SOLDER,
        }
    }

    fn level(self) -> f32 {
        match self {
            Sfx::Insert | Sfx::Eject | Sfx::Achievement => 1.0,
            #[cfg(feature = "nds")]
            Sfx::DsInsert | Sfx::DsEject => 1.0,
            Sfx::PrintBuzz => 0.40,
            Sfx::Tear => 0.45,
            Sfx::WrapTear => 0.8,
            Sfx::Solder => 0.8,
        }
    }

    pub fn tail(self) -> f32 {
        self.pcm().len() as f32 / 2.0 / ASSET_HZ - self.lead()
    }

    pub fn render(self, sample_rate: u32) -> Vec<i16> {
        let pcm = self.pcm();
        let level = self.level();
        let mut out = Vec::with_capacity(pcm.len());
        for v in resampled(pcm, sample_rate) {
            let s = (v * level).clamp(-32768.0, 32767.0) as i16;
            out.push(s);
            out.push(s);
        }
        out
    }
}

fn resampled(pcm: &[u8], sample_rate: u32) -> Vec<f32> {
    let src: Vec<f32> = pcm
        .chunks_exact(2)
        .map(|b| i16::from_le_bytes([b[0], b[1]]) as f32)
        .collect();
    if sample_rate == ASSET_HZ as u32 || src.is_empty() {
        return src;
    }
    let ratio = sample_rate as f32 / ASSET_HZ;
    let n = (src.len() as f32 * ratio) as usize;
    (0..n)
        .map(|i| {
            let x = i as f32 / ratio;
            let a = x as usize;
            let f = x - a as f32;
            let b = (a + 1).min(src.len() - 1);
            src[a] * (1.0 - f) + src[b] * f
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// slotPlus 3.3: the solder sizzle is short, under the insert's loudness, and clean at
    /// both ends.
    #[test]
    fn the_solder_sizzle_is_short_and_fades_at_both_ends() {
        let samples = Sfx::Solder.render(48_000);
        let seconds = samples.len() as f32 / 96_000.0;
        assert!((0.29..0.31).contains(&seconds));
        let peak = samples.iter().map(|s| s.unsigned_abs()).max().unwrap();
        assert!((5_000..16_000).contains(&peak), "{peak}");
        assert!(samples[..8].iter().all(|s| s.unsigned_abs() < 200));
        assert!(samples[samples.len() - 8..]
            .iter()
            .all(|s| s.unsigned_abs() < 200));
    }

    #[test]
    fn achievement_chime_is_brief_quiet_and_fades_at_both_ends() {
        for rate in [32_768, 48_000] {
            let samples = Sfx::Achievement.render(rate);
            let seconds = samples.len() as f32 / (rate * 2) as f32;
            assert!((0.23..0.25).contains(&seconds));
            let peak = samples.iter().map(|s| s.unsigned_abs()).max().unwrap();
            assert!((1_000..5_000).contains(&peak));
            assert!(samples[..8].iter().all(|s| s.unsigned_abs() < 100));
            assert!(samples[samples.len() - 100..]
                .iter()
                .all(|s| s.unsigned_abs() < 100));
            let mut muted = samples;
            crate::audio::volume::apply(&mut muted, 0);
            assert!(muted.iter().all(|s| *s == 0));
        }
    }
}
