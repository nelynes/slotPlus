use crate::ghost::{FrameBlend, Ghost, Lcd};
use crate::lcd3x::ScreenEffect;
use crate::power::{screen_brightness, screen_rect_above};
use crate::quad::Quad;
use crate::shaders::{GAME_FRAG, RECT_VERT};
use crate::surface::{GfxError, OUT_H, OUT_W};

pub const SCALE: u32 = 3;
pub const SRC_W: u32 = OUT_W / SCALE;
pub const SRC_H: u32 = OUT_H / SCALE;

pub const WHOLE_TEXTURE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

const FULL: [f32; 4] = [0.0, 0.0, OUT_W as f32, OUT_H as f32];

pub struct GamePass {
    prog: gl::types::GLuint,
    size: (u32, u32),
    u_src: gl::types::GLint,
    game: [gl::types::GLuint; 2],
    at: usize,
    held: usize,
    blend: FrameBlend,
    lcd: Lcd,
    ghost: Ghost,
    u_rect: gl::types::GLint,
    u_bright: gl::types::GLint,
    u_uv: gl::types::GLint,
    u_mode: gl::types::GLint,
    u_paper_size: gl::types::GLint,
    u_fbo: gl::types::GLint,
    fbo_scale: [f32; 2],
    u_pic: gl::types::GLint,
    pic: [f32; 4],
    paper: gl::types::GLuint,
    paper_size: f32,
    effect: ScreenEffect,
    power: f32,
    /// Pixels kept for the carousel footer. The picture scales in the space above them.
    bottom: f32,
    src: [f32; 4],
    layout: [f32; 4],
}

impl GamePass {
    pub fn new() -> Result<Self, GfxError> {
        let prog = crate::shaders::program(RECT_VERT, GAME_FRAG)?;
        let size = (SRC_W, SRC_H);
        let game = game_textures(size);
        let paper = crate::gl::texture(
            1,
            1,
            gl::NEAREST,
            gl::REPEAT,
            crate::gl::gray_format(),
            Some(&[255]),
        );
        let (u_rect, u_bright, u_uv, u_mode, u_paper_size, u_pic, u_fbo, u_src);
        unsafe {
            gl::UseProgram(prog);
            gl::Uniform1i(crate::gl::uniform_location(prog, "u_game"), 0);
            u_src = crate::gl::uniform_location(prog, "u_src");
            gl::Uniform2f(
                crate::gl::uniform_location(prog, "u_target"),
                OUT_W as f32,
                OUT_H as f32,
            );
            u_rect = crate::gl::uniform_location(prog, "u_rect");
            u_bright = crate::gl::uniform_location(prog, "u_bright");
            u_uv = crate::gl::uniform_location(prog, "u_uv");
            gl::Uniform1i(crate::gl::uniform_location(prog, "u_paper"), 1);
            u_mode = crate::gl::uniform_location(prog, "u_mode");
            u_paper_size = crate::gl::uniform_location(prog, "u_paper_size");
            u_fbo = crate::gl::uniform_location(prog, "u_fbo");
            u_pic = crate::gl::uniform_location(prog, "u_pic");
        }
        Ok(GamePass {
            prog,
            size,
            u_src,
            game,
            at: 0,
            held: 0,
            blend: FrameBlend::Off,
            lcd: Lcd::Gba,
            ghost: Ghost::new(size)?,
            u_rect,
            u_bright,
            u_uv,
            u_mode,
            u_paper_size,
            u_fbo,
            fbo_scale: [1.0, 1.0],
            u_pic,
            pic: WHOLE_TEXTURE,
            paper,
            paper_size: 1.0,
            effect: ScreenEffect::Lcd3x,
            power: 1.0,
            bottom: 0.0,
            src: WHOLE_TEXTURE,
            layout: FULL,
        })
    }

    pub fn set_power(&mut self, t: f32) {
        self.power = t.clamp(0.0, 1.0);
    }

    pub fn set_bottom(&mut self, px: f32) {
        self.bottom = px.max(0.0);
    }

    pub fn frame(&self) -> (f32, f32, f32, f32) {
        screen_rect_above(crate::Canvas::FRAMED, self.power, self.bottom)
    }

    pub fn set_layout(&mut self, rect: [f32; 4]) {
        self.layout = rect;
    }

    pub fn set_picture(&mut self, rect: [f32; 4]) {
        self.pic = rect;
    }

    pub fn fbo_scale(&self) -> [f32; 2] {
        self.fbo_scale
    }

    pub fn picture_out(&self) -> [f32; 4] {
        self.picture_within(self.frame())
    }

    /// Where the picture is with the screen fully on and no footer.
    pub fn picture_rect(&self) -> [f32; 4] {
        self.picture_within((0.0, 0.0, OUT_W as f32, OUT_H as f32))
    }

    fn picture_within(&self, frame: (f32, f32, f32, f32)) -> [f32; 4] {
        let (rx, ry, rw, rh) = placed_in(frame, self.layout);
        let [sx, sy, sw, sh] = self.src;
        let [p0, q0, p1, q1] = self.pic;
        let (u0, v0) = (p0.max(sx), q0.max(sy));
        let (u1, v1) = (p1.min(sx + sw), q1.min(sy + sh));
        let x = rx + (u0 - sx) / sw * rw;
        let y = ry + (v0 - sy) / sh * rh;
        [x, y, (u1 - u0) / sw * rw, (v1 - v0) / sh * rh]
    }

    pub fn set_fbo_scale(&mut self, x: f32, y: f32) {
        self.fbo_scale = [x, y];
    }

    pub fn set_effect(&mut self, effect: ScreenEffect) {
        self.effect = effect;
    }

    pub fn set_blend(&mut self, blend: FrameBlend, quad: &Quad) {
        if blend != self.blend {
            self.blend = blend;
            self.reblend(quad);
        }
    }

    pub fn set_lcd(&mut self, lcd: Lcd, quad: &Quad) {
        if lcd != self.lcd {
            self.lcd = lcd;
            self.reblend(quad);
        }
    }

    pub fn cut(&mut self) {
        self.held = 0;
        self.ghost.reset();
    }

    fn reblend(&mut self, quad: &Quad) {
        self.ghost.reset();
        let (game, last) = (self.game[self.at], self.game[1 - self.at]);
        match (self.blend, self.held) {
            (_, 0) | (FrameBlend::Off, _) => {}
            (_, 1) => self.ghost.respond(game, [0.0; 2], quad),
            (FrameBlend::Mix, _) => {
                self.ghost.respond(last, [0.0; 2], quad);
                self.ghost.mix(game, last, quad);
            }
            (FrameBlend::Ghosting, _) => {
                self.ghost.respond(last, [0.0; 2], quad);
                self.ghost.respond(game, self.lcd.response(), quad);
            }
        }
    }

    pub fn set_paper(&mut self, size: u32, gray: &[u8]) {
        let tex = crate::gl::texture(
            size,
            size,
            gl::NEAREST,
            gl::REPEAT,
            crate::gl::gray_format(),
            Some(gray),
        );
        unsafe { gl::DeleteTextures(1, &self.paper) };
        self.paper = tex;
        self.paper_size = size as f32;
    }

    pub fn set_source_rect(&mut self, rect: [f32; 4]) {
        self.src = rect;
    }

    pub fn source_size(&self) -> (u32, u32) {
        self.size
    }

    /// Size the textures the core's frames go into.
    pub fn set_source_size(&mut self, size: (u32, u32)) -> Result<(), GfxError> {
        if size == self.size {
            return Ok(());
        }
        let ghost = Ghost::new(size)?;
        unsafe { gl::DeleteTextures(2, self.game.as_ptr()) };
        self.game = game_textures(size);
        self.ghost = ghost;
        self.size = size;
        self.held = 0;
        Ok(())
    }

    pub fn upload(&mut self, xrgb8888: &[u8], quad: &Quad) {
        let (w, h) = self.size;
        if xrgb8888.len() < (w * h * 4) as usize {
            return;
        }
        let last = self.game[self.at];
        self.at = 1 - self.at;
        let game = self.game[self.at];
        self.held = (self.held + 1).min(2);
        unsafe {
            gl::BindTexture(gl::TEXTURE_2D, game);
            gl::PixelStorei(gl::UNPACK_ALIGNMENT, 1);
            gl::TexSubImage2D(
                gl::TEXTURE_2D,
                0,
                0,
                0,
                w as i32,
                h as i32,
                gl::BGRA,
                gl::UNSIGNED_BYTE,
                xrgb8888.as_ptr() as *const std::ffi::c_void,
            );
        }
        match self.blend {
            FrameBlend::Off => {}
            FrameBlend::Mix => self.ghost.mix(game, last, quad),
            FrameBlend::Ghosting => self.ghost.respond(game, self.lcd.response(), quad),
        }
    }

    pub fn draw(&self, quad: &Quad) {
        let src = match self.effect {
            ScreenEffect::Grid if self.layout == FULL => {
                whole_scale_source(self.src, self.size, self.fbo_scale)
            }
            _ => self.src,
        };
        self.draw_source(self.shown(), quad, src, self.size, self.pic, self.layout);
    }

    /// The game's texture as it is shown, blended frames and all, and the part of it that is
    /// the picture, both as fractions and in pixels.
    pub fn picture(&self) -> (gl::types::GLuint, [f32; 4], (u32, u32)) {
        let [sx, sy, sw, sh] = self.src;
        let [p0, q0, p1, q1] = self.pic;
        let (u0, v0) = (p0.max(sx), q0.max(sy));
        let (u1, v1) = (p1.min(sx + sw), q1.min(sy + sh));
        let part = [u0, v0, u1 - u0, v1 - v0];
        let px = |of: f32, size: u32| ((of * size as f32).round() as u32).max(1);
        let size = (px(part[2], self.size.0), px(part[3], self.size.1));
        (self.shown(), part, size)
    }

    fn shown(&self) -> gl::types::GLuint {
        let game = self.game[self.at];
        match self.blend {
            FrameBlend::Off => game,
            FrameBlend::Mix | FrameBlend::Ghosting => self.ghost.texture().unwrap_or(game),
        }
    }

    /// Draws the picture as a shader from the card made it, where the plain one would be.
    pub fn draw_made(&self, tex: gl::types::GLuint, quad: &Quad) {
        let rect = self.picture_rect();
        let (size, mode) = ((1, 1), ScreenEffect::None.mode());
        self.draw_mode(tex, quad, WHOLE_TEXTURE, size, WHOLE_TEXTURE, rect, mode);
    }

    /// Draws a saved still, which is always `SRC_W` by `SRC_H`. One that isn't the size of the
    /// game's own frames is shown whole: its picture may be standing up while the game's lies
    /// level, or the other way round, and its own margins are already where they belong.
    pub fn draw_still(&self, tex: gl::types::GLuint, quad: &Quad) {
        let size = (SRC_W, SRC_H);
        if self.size == size {
            self.draw_source(tex, quad, self.src, size, self.pic, self.layout);
        } else {
            let (src, pic) = ([0.0, 0.0, 1.0, 1.0], [0.0, 0.0, 1.0, 1.0]);
            self.draw_source(tex, quad, src, size, pic, FULL);
        }
    }

    fn draw_source(
        &self,
        tex: gl::types::GLuint,
        quad: &Quad,
        src: [f32; 4],
        size: (u32, u32),
        pic: [f32; 4],
        layout: [f32; 4],
    ) {
        self.draw_mode(tex, quad, src, size, pic, layout, self.effect.mode());
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_mode(
        &self,
        tex: gl::types::GLuint,
        quad: &Quad,
        src: [f32; 4],
        size: (u32, u32),
        pic: [f32; 4],
        layout: [f32; 4],
        mode: f32,
    ) {
        let (x, y, w, h) = placed_in(self.frame(), layout);
        let bright = screen_brightness(self.power);
        // The footer covers the bottom of a full-frame picture. Keep the part that sat above
        // it, so opening the scale does not squash the picture into the shorter rect.
        let mut src = src;
        if self.bottom > 0.0 {
            src[3] *= (OUT_H as f32 - self.bottom) / OUT_H as f32;
        }
        unsafe {
            gl::UseProgram(self.prog);
            gl::Uniform2f(self.u_src, size.0 as f32, size.1 as f32);
            gl::Uniform4f(self.u_rect, x, y, w, h);
            gl::Uniform4f(self.u_uv, src[0], src[1], src[2], src[3]);
            gl::Uniform1f(self.u_bright, bright);
            gl::Uniform1f(self.u_mode, mode);
            gl::Uniform1f(self.u_paper_size, self.paper_size);
            gl::Uniform2f(self.u_fbo, self.fbo_scale[0], self.fbo_scale[1]);
            gl::Uniform4f(self.u_pic, pic[0], pic[1], pic[2], pic[3]);
            gl::ActiveTexture(gl::TEXTURE1);
            gl::BindTexture(gl::TEXTURE_2D, self.paper);
            gl::ActiveTexture(gl::TEXTURE0);
            gl::BindTexture(gl::TEXTURE_2D, tex);
        }
        quad.draw();
    }
}

fn game_textures((w, h): (u32, u32)) -> [gl::types::GLuint; 2] {
    [0, 1].map(|_| crate::gl::texture(w, h, gl::NEAREST, gl::CLAMP_TO_EDGE, gl::BGRA, None))
}

fn placed_in(frame: (f32, f32, f32, f32), layout: [f32; 4]) -> (f32, f32, f32, f32) {
    let (x, y, w, h) = frame;
    let [lx, ly, lw, lh] = layout;
    let (sx, sy) = (lw / OUT_W as f32, lh / OUT_H as f32);
    (lx + x * sx, ly + y * sy, w * sx, h * sy)
}

fn whole_scale_source(src: [f32; 4], size: (u32, u32), fbo: [f32; 2]) -> [f32; 4] {
    let (x, w) = whole_scale(src[0], src[2], size.0 as f32, OUT_W as f32 * fbo[0]);
    let (y, h) = whole_scale(src[1], src[3], size.1 as f32, OUT_H as f32 * fbo[1]);
    [x, y, w, h]
}

fn whole_scale(at: f32, len: f32, texels: f32, out: f32) -> (f32, f32) {
    let shown = len * texels;
    let scale = (out / shown).ceil();
    let trim = scale * shown - out;
    if trim >= 0.1 * shown {
        return (at, len);
    }
    let top = (trim / 2.0).floor();
    (at + top / scale / texels, out / scale / texels)
}

impl Drop for GamePass {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteTextures(2, self.game.as_ptr());
            gl::DeleteTextures(1, &self.paper);
            gl::DeleteProgram(self.prog);
        }
    }
}
