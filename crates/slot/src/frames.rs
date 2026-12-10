use std::ops::Deref;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

pub struct Frames {
    inner: Mutex<Inner>,
    size: usize,
    dims: (u32, u32),
    shown: AtomicU64,
    /// slotPlus 3.3: the game's place in the shown picture, for a core that says (PokeDaisy):
    /// x, y, w, h as 16 bits each, 0 for none.
    game_rect: AtomicU64,
    taken: AtomicU64,
}

struct Inner {
    ready: Option<(Vec<u8>, u64)>,
    spare: Vec<Vec<u8>>,
    allocated: usize,
}

impl Frames {
    pub fn new(size: usize) -> Arc<Self> {
        Self::build(size, (240, 160))
    }

    /// Frames for a video buffer of `w` x `h` pixels.
    pub fn sized(w: u32, h: u32) -> Arc<Self> {
        Self::build((w * h * 4) as usize, (w, h))
    }

    fn build(size: usize, dims: (u32, u32)) -> Arc<Self> {
        Arc::new(Frames {
            inner: Mutex::new(Inner {
                ready: None,
                spare: Vec::new(),
                allocated: 0,
            }),
            size,
            dims,
            shown: AtomicU64::new(pack(dims)),
            game_rect: AtomicU64::new(0),
            taken: AtomicU64::new(0),
        })
    }

    pub fn dims(&self) -> (u32, u32) {
        self.dims
    }

    pub fn shown(&self) -> (u32, u32) {
        unpack(self.shown.load(Ordering::Relaxed))
    }

    pub fn set_shown(&self, shown: (u32, u32)) {
        self.shown.store(pack(shown), Ordering::Relaxed);
    }

    pub fn game_rect(&self) -> Option<[u32; 4]> {
        let v = self.game_rect.load(Ordering::Relaxed);
        let [x, y, w, h] = [48, 32, 16, 0].map(|at| (v >> at & 0xffff) as u32);
        (w > 0 && h > 0).then_some([x, y, w, h])
    }

    pub fn set_game_rect(&self, rect: Option<[u32; 4]>) {
        let v = rect.map_or(0, |r| {
            r.iter()
                .fold(0u64, |v, &n| v << 16 | u64::from(n.min(0xffff)))
        });
        self.game_rect.store(v, Ordering::Relaxed);
    }

    pub fn take_write(&self) -> Vec<u8> {
        let mut i = self.lock();
        match i.spare.pop() {
            Some(buf) => buf,
            None => {
                i.allocated += 1;
                Vec::with_capacity(self.size)
            }
        }
    }

    pub fn publish(&self, buf: Vec<u8>, cut: u64) {
        let mut i = self.lock();
        if let Some((dropped, _)) = i.ready.replace((buf, cut)) {
            i.spare.push(dropped);
        }
    }

    pub fn latest(self: &Arc<Self>) -> Option<FrameRef> {
        let (buf, cut) = self.lock().ready.take()?;
        self.taken.fetch_add(1, Ordering::Relaxed);
        Some(FrameRef {
            frames: self.clone(),
            buf,
            cut,
        })
    }

    pub fn is_ready(&self) -> bool {
        self.lock().ready.is_some()
    }

    pub fn taken(&self) -> u64 {
        self.taken.load(Ordering::Relaxed)
    }

    pub fn allocated(&self) -> usize {
        self.lock().allocated
    }

    fn recycle(&self, buf: Vec<u8>) {
        self.lock().spare.push(buf);
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }
}

fn pack((w, h): (u32, u32)) -> u64 {
    (w as u64) << 32 | h as u64
}

fn unpack(v: u64) -> (u32, u32) {
    ((v >> 32) as u32, v as u32)
}

pub struct FrameRef {
    frames: Arc<Frames>,
    buf: Vec<u8>,
    cut: u64,
}

impl FrameRef {
    pub fn cut(&self) -> u64 {
        self.cut
    }
}

impl FrameRef {
    /// Size of the buffer this frame is in.
    pub fn dims(&self) -> (u32, u32) {
        self.frames.dims()
    }

    /// Size of the picture the core drew inside the buffer.
    pub fn shown(&self) -> (u32, u32) {
        self.frames.shown()
    }

    pub fn game_rect(&self) -> Option<[u32; 4]> {
        self.frames.game_rect()
    }
}

impl Deref for FrameRef {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.buf
    }
}

impl Drop for FrameRef {
    fn drop(&mut self) {
        self.frames.recycle(std::mem::take(&mut self.buf));
    }
}

#[cfg(test)]
mod tests {
    use super::Frames;

    /// slotPlus 3.3: the game's place in PokeDaisy's frame crosses from the emulator's thread
    /// as it was said, and none stays none.
    #[test]
    fn a_game_rect_crosses_as_it_was_said() {
        let frames = Frames::sized(720, 480);
        assert_eq!(frames.game_rect(), None);
        frames.set_game_rect(Some([100, 48, 160, 144]));
        assert_eq!(frames.game_rect(), Some([100, 48, 160, 144]));
        frames.set_game_rect(None);
        assert_eq!(frames.game_rect(), None);
    }
}
