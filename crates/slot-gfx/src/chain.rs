//! Draws the game's picture through a RetroArch GLSL preset from the card.
//!
//! Every texture here has the picture's top row first, the game's, a pass's and a preset's own
//! alike, so any pass can read any of them with one set of coordinates.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use gl::types::{GLenum, GLint, GLuint};

use crate::gl::{es, uniform_location};
use crate::preset::{declared_parameters, Lut, Pass, Preset, Wrap};
use crate::surface::GfxError;

/// The frames before this one that shaders can ask for.
const HISTORY: usize = 7;

/// Corners as x, y, 0, 1: a pass's place, and its place in every texture.
const CORNERS: [f32; 16] = [
    0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 1.0, 1.0, 0.0, 1.0,
];

/// Those corners across the whole of what is drawn on, its first row the picture's top.
const PLACE: [f32; 16] = [
    2.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -1.0, -1.0, 0.0, 1.0,
];

const COPY: &str = r#"
#if defined(VERTEX)
attribute vec4 VertexCoord;
varying vec2 at;
uniform mat4 MVPMatrix;
uniform vec4 Part;
void main() {
    gl_Position = MVPMatrix * VertexCoord;
    at = Part.xy + VertexCoord.xy * Part.zw;
}
#else
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 at;
uniform sampler2D Texture;
void main() { gl_FragColor = vec4(texture2D(Texture, at).rgb, 1.0); }
#endif
"#;

/// The copy above in the desktop's own GLSL, for the host build.
const COPY_CORE: &str = r#"
#if defined(VERTEX)
in vec4 VertexCoord;
out vec2 at;
uniform mat4 MVPMatrix;
uniform vec4 Part;
void main() {
    gl_Position = MVPMatrix * VertexCoord;
    at = Part.xy + VertexCoord.xy * Part.zw;
}
#else
in vec2 at;
out vec4 colour;
uniform sampler2D Texture;
void main() { colour = vec4(texture(Texture, at).rgb, 1.0); }
#endif
"#;

/// Which picture a shader reads.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Reads {
    Input,
    Original,
    /// The original this many frames ago, from 1.
    Past(usize),
    /// What a pass drew this frame.
    Pass(usize),
    /// What the preset's feedback pass drew last frame.
    Feedback,
    Lut(usize),
}

/// A texture a program reads and where it wants its sizes.
struct Input {
    from: Reads,
    sampler: GLint,
    texture_size: GLint,
    input_size: GLint,
}

struct Program {
    id: GLuint,
    attributes: Vec<GLuint>,
    colour: Option<GLuint>,
    inputs: Vec<Input>,
    output_size: GLint,
    frame_count: GLint,
}

/// A texture that can be drawn on.
struct Target {
    tex: GLuint,
    fbo: GLuint,
    size: (u32, u32),
    srgb: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Reading {
    linear: bool,
    wrap: Wrap,
    mipmap: bool,
}

struct Step {
    pass: Pass,
    program: Program,
    target: Option<Target>,
    last: Option<Target>,
}

pub struct ShaderChain {
    steps: Vec<Step>,
    luts: Vec<(GLuint, (u32, u32))>,
    feedback: Option<usize>,
    copy: Program,
    u_part: GLint,
    /// The game's picture, newest first, as many as the shaders look back on.
    originals: Vec<Target>,
    keep: usize,
    corners: GLuint,
    vao: GLuint,
    frame: u32,
    /// What the last drawing was of, so an unchanged picture isn't drawn again.
    drawn: Option<((u32, u32), (u32, u32))>,
}

/// A picture file's size and RGBA pixels, for a preset's own textures.
pub type Decode<'a> = &'a dyn Fn(&Path) -> Option<(u32, u32, Vec<u8>)>;

/// Why a shader from the card can't be drawn.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ShaderError {
    /// A file it names isn't on the card.
    Missing(PathBuf),
    /// A file is something else, such as a web page saved by mistake.
    NotShader(String),
    /// The graphics driver won't have it.
    Refused(String),
}

impl ShaderError {
    /// A few words for the menu.
    pub fn short(&self) -> String {
        match self {
            ShaderError::Missing(path) => {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                format!("needs {name}")
            }
            ShaderError::NotShader(_) => "not a shader file".into(),
            ShaderError::Refused(_) => "can't run here".into(),
        }
    }
}

impl std::fmt::Display for ShaderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ShaderError::Missing(path) => write!(f, "{}: not on the card", path.display()),
            ShaderError::NotShader(why) | ShaderError::Refused(why) => f.write_str(why),
        }
    }
}

impl ShaderChain {
    pub fn load(path: &Path, decode: Decode) -> Result<ShaderChain, ShaderError> {
        let preset = Preset::read(path).map_err(ShaderError::NotShader)?;
        // Sources and pictures first: nothing is made until every file has been read.
        let sources = preset
            .passes
            .iter()
            .map(|p| source(&p.shader))
            .collect::<Result<Vec<_>, _>>()?;
        let pictures = preset
            .luts
            .iter()
            .map(|l| {
                decode(&l.path).ok_or_else(|| match l.path.is_file() {
                    true => ShaderError::NotShader(format!("{}: can't be read", l.path.display())),
                    false => ShaderError::Missing(l.path.clone()),
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let copy = Program::new(if es() { COPY } else { COPY_CORE }, &[], &preset)
            .map_err(|e| ShaderError::Refused(format!("the copy: {e}")))?;
        let mut chain = ShaderChain {
            u_part: uniform_location(copy.id, "Part"),
            copy,
            steps: Vec::new(),
            luts: Vec::new(),
            feedback: preset.feedback,
            originals: Vec::new(),
            keep: 1,
            corners: 0,
            vao: 0,
            frame: 0,
            drawn: None,
        };
        let mut parameters = BTreeMap::new();
        for source in &sources {
            parameters.extend(declared_parameters(source));
        }
        for (name, value) in parameters.iter_mut() {
            if let Some(set) = preset.parameters.get(name) {
                *value = *set;
            }
        }
        let parameters: Vec<(String, f32)> = parameters.into_iter().collect();
        for (i, (pass, source)) in preset.passes.iter().zip(&sources).enumerate() {
            let program = Program::for_pass(source, &parameters, &preset, i)
                .map_err(|e| ShaderError::Refused(format!("{}: {e}", pass.shader.display())))?;
            let back = program.inputs.iter().filter_map(|input| match input.from {
                Reads::Past(n) => Some(n + 1),
                _ => None,
            });
            chain.keep = back.fold(chain.keep, usize::max);
            chain.steps.push(Step {
                pass: pass.clone(),
                program,
                target: None,
                last: None,
            });
        }
        for (lut, (w, h, rgba)) in preset.luts.iter().zip(&pictures) {
            chain.luts.push((lut_texture(lut, *w, *h, rgba), (*w, *h)));
        }
        unsafe {
            if !es() {
                gl::GenVertexArrays(1, &mut chain.vao);
            }
            gl::GenBuffers(1, &mut chain.corners);
            gl::BindBuffer(gl::ARRAY_BUFFER, chain.corners);
            gl::BufferData(
                gl::ARRAY_BUFFER,
                std::mem::size_of_val(&CORNERS) as isize,
                CORNERS.as_ptr() as *const std::ffi::c_void,
                gl::STATIC_DRAW,
            );
            gl::BindBuffer(gl::ARRAY_BUFFER, 0);
        }
        Ok(chain)
    }

    /// The game drew a new frame.
    pub fn new_frame(&mut self) {
        self.drawn = None;
    }

    /// Draw `part` of the game's texture, `size` pixels of it, for a place on the screen of
    /// `viewport` pixels. The texture that comes back is that size or the last pass's own.
    pub fn draw(
        &mut self,
        game: GLuint,
        part: [f32; 4],
        size: (u32, u32),
        viewport: (u32, u32),
    ) -> Result<GLuint, GfxError> {
        let done = self.steps.last().and_then(|s| s.target.as_ref());
        if let (Some(done), true) = (done, self.drawn == Some((size, viewport))) {
            return Ok(done.tex);
        }
        let new_frame = self.drawn.is_none();
        let state = State::save();
        let result = self.draw_all(game, part, size, viewport, new_frame);
        state.restore();
        self.drawn = result.is_ok().then_some((size, viewport));
        result
    }

    fn draw_all(
        &mut self,
        game: GLuint,
        part: [f32; 4],
        size: (u32, u32),
        viewport: (u32, u32),
        new_frame: bool,
    ) -> Result<GLuint, GfxError> {
        unsafe {
            gl::Disable(gl::BLEND);
            if !es() {
                gl::BindVertexArray(self.vao);
            }
            gl::BindBuffer(gl::ARRAY_BUFFER, self.corners);
        }
        self.take_original(size, new_frame)?;
        unsafe {
            let to = &self.originals[0];
            to.begin();
            gl::UseProgram(self.copy.id);
            gl::Uniform4f(self.u_part, part[0], part[1], part[2], part[3]);
            bind(0, game);
            self.copy.run();
        }
        if new_frame {
            self.frame = self.frame.wrapping_add(1);
        }
        let mut given = size;
        for i in 0..self.steps.len() {
            let out = match self.steps[i].pass.scale {
                None => viewport,
                Some((x, y)) => (
                    x.size(given.0, viewport.0).min(4096),
                    y.size(given.1, viewport.1).min(4096),
                ),
            };
            self.make_room(i, out, new_frame)?;
            self.draw_pass(i, out);
            given = out;
        }
        let last = self.steps.last().and_then(|s| s.target.as_ref());
        last.map(|t| t.tex)
            .ok_or(GfxError::Shader("no passes".into()))
    }

    /// Room for this frame's picture, with the ones before it moved along.
    fn take_original(&mut self, size: (u32, u32), new_frame: bool) -> Result<(), GfxError> {
        let reading = self.steps[0].pass.reading();
        if self.originals.first().is_some_and(|t| t.size != size) {
            self.originals.clear();
        }
        while self.originals.len() < self.keep {
            let target = Target::new(size, reading, Kind::Plain)?;
            target.begin();
            unsafe {
                gl::ClearColor(0.0, 0.0, 0.0, 1.0);
                gl::Clear(gl::COLOR_BUFFER_BIT);
            }
            self.originals.push(target);
        }
        if new_frame {
            self.originals.rotate_right(1);
        }
        Ok(())
    }

    fn make_room(&mut self, i: usize, size: (u32, u32), new_frame: bool) -> Result<(), GfxError> {
        // How the next pass reads it. The screen reads the last one pixel for pixel, unless
        // the preset gave it a size of its own.
        let reading = self.steps.get(i + 1).map_or(
            Reading {
                linear: self.steps[i].pass.scale.is_some(),
                wrap: Wrap::Edge,
                mipmap: false,
            },
            |next| next.pass.reading(),
        );
        let last = i + 1 == self.steps.len();
        let step = &mut self.steps[i];
        // The last pass is what the screen shows, so it's never drawn any way but plainly.
        let kind = match (step.pass.float, step.pass.srgb) {
            _ if last => Kind::Plain,
            (true, _) => Kind::Float,
            (_, true) => Kind::Srgb,
            _ => Kind::Plain,
        };
        if self.feedback == Some(i) && new_frame {
            std::mem::swap(&mut step.target, &mut step.last);
        }
        if step.target.as_ref().is_none_or(|t| t.size != size) {
            step.target = None;
            step.target = Some(Target::new(size, reading, kind)?);
        }
        if self.feedback == Some(i) && step.last.as_ref().is_none_or(|t| t.size != size) {
            let last = Target::new(size, reading, kind)?;
            last.begin();
            unsafe {
                gl::ClearColor(0.0, 0.0, 0.0, 1.0);
                gl::Clear(gl::COLOR_BUFFER_BIT);
            }
            step.last = Some(last);
        }
        Ok(())
    }

    fn picture(&self, i: usize, from: Reads) -> Option<(GLuint, (u32, u32))> {
        let target = |t: &Target| (t.tex, t.size);
        match from {
            Reads::Original => self.originals.first().map(target),
            Reads::Past(n) => self.originals.get(n).map(target),
            Reads::Input if i == 0 => self.originals.first().map(target),
            Reads::Input => self.steps[i - 1].target.as_ref().map(target),
            Reads::Pass(n) => self.steps[n].target.as_ref().map(target),
            Reads::Feedback => self.steps[self.feedback?].last.as_ref().map(target),
            Reads::Lut(n) => self.luts.get(n).copied(),
        }
    }

    fn draw_pass(&self, i: usize, size: (u32, u32)) {
        let step = &self.steps[i];
        let Some(target) = &step.target else {
            return;
        };
        let program = &step.program;
        if step.pass.mipmap {
            if let Some((tex, _)) = self.picture(i, Reads::Input) {
                bind(0, tex);
                unsafe { gl::GenerateMipmap(gl::TEXTURE_2D) };
            }
        }
        target.begin();
        unsafe {
            let encodes = target.srgb && !es();
            if encodes {
                gl::Enable(gl::FRAMEBUFFER_SRGB);
            }
            gl::UseProgram(program.id);
            gl::Uniform2f(program.output_size, size.0 as f32, size.1 as f32);
            let frame = match step.pass.frame_mod {
                0 => self.frame,
                n => self.frame % n,
            };
            gl::Uniform1i(program.frame_count, (frame & 0x7fff_ffff) as GLint);
            for (unit, input) in program.inputs.iter().enumerate() {
                let Some((tex, (w, h))) = self.picture(i, input.from) else {
                    continue;
                };
                bind(unit as u32, tex);
                gl::Uniform1i(input.sampler, unit as GLint);
                gl::Uniform2f(input.texture_size, w as f32, h as f32);
                gl::Uniform2f(input.input_size, w as f32, h as f32);
            }
            program.run();
            if encodes {
                gl::Disable(gl::FRAMEBUFFER_SRGB);
            }
        }
    }
}

impl Drop for ShaderChain {
    fn drop(&mut self) {
        unsafe {
            for (tex, _) in &self.luts {
                gl::DeleteTextures(1, tex);
            }
            gl::DeleteBuffers(1, &self.corners);
            if !es() {
                gl::DeleteVertexArrays(1, &self.vao);
            }
        }
    }
}

impl Pass {
    fn reading(&self) -> Reading {
        Reading {
            linear: self.linear,
            wrap: self.wrap,
            mipmap: self.mipmap,
        }
    }
}

fn source(path: &Path) -> Result<String, ShaderError> {
    let bytes = std::fs::read(path).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => ShaderError::Missing(path.to_path_buf()),
        _ => ShaderError::NotShader(format!("{}: {e}", path.display())),
    })?;
    let text = String::from_utf8_lossy(&bytes);
    if text.trim_start().starts_with('<') || !text.contains("main") {
        let why = format!("{}: has no shader in it", path.display());
        return Err(ShaderError::NotShader(why));
    }
    Ok(text.trim_start_matches('\u{feff}').replace('\r', ""))
}

/// A shader's text for the driver, line for line. The version is slot's to say. RetroArch's
/// `#pragma parameter` lines have quotes, and Mali's compiler refuses a quote, or any letter GLSL
/// doesn't have, even where it means nothing.
fn body(source: &str) -> String {
    let mut out = String::with_capacity(source.len() + 1);
    for line in source.lines() {
        let word = |line: &str, word: &str| {
            let rest = line.trim_start().strip_prefix('#');
            rest.is_some_and(|r| r.trim_start().starts_with(word))
        };
        if !word(line, "version") && !word(line, "pragma parameter") {
            out.extend(line.chars().map(|c| if c.is_ascii() { c } else { ' ' }));
        }
        out.push('\n');
    }
    out
}

/// The GLSL versions to try a shader as, in turn.
fn versions(source: &str) -> Vec<&'static str> {
    if !es() {
        return vec!["#version 330 core\n"];
    }
    // Written for old GLSL only, it can't be built as new, and the other way round.
    let modern = source.contains("__VERSION__") || source.contains("#version 3");
    match (es_version() >= 3, modern) {
        (true, true) => vec!["#version 300 es\n", "#version 100\n"],
        (true, false) => vec!["#version 100\n", "#version 300 es\n"],
        (false, _) => vec!["#version 100\n"],
    }
}

fn es_version() -> GLint {
    static VERSION: std::sync::OnceLock<GLint> = std::sync::OnceLock::new();
    *VERSION.get_or_init(|| {
        let text = unsafe { gl::GetString(gl::VERSION) };
        if text.is_null() {
            return 2;
        }
        unsafe { std::ffi::CStr::from_ptr(text as *const std::ffi::c_char) }
            .to_string_lossy()
            .strip_prefix("OpenGL ES ")
            .and_then(|v| v.chars().next()?.to_digit(10))
            .map_or(2, |v| v as GLint)
    })
}

impl Program {
    fn build(source: &str) -> Result<GLuint, GfxError> {
        let body = body(source);
        // A shader written for desktops may not say how precise its numbers are, which ES asks.
        // It can't be said ahead of an extension.
        let precise = match es() && !body.contains("#extension") {
            true => "precision highp float;\nprecision highp int;\n",
            false => "",
        };
        let mut failed = None;
        for version in versions(source) {
            let part = |stage: &str| {
                format!("{version}#define {stage}\n#define PARAMETER_UNIFORM\n{precise}{body}")
            };
            match crate::gl::program(&part("VERTEX"), &part("FRAGMENT")) {
                Ok(id) => return Ok(id),
                Err(e) => failed = failed.or(Some(e)),
            }
        }
        Err(failed.unwrap_or(GfxError::Shader("no GLSL version to try".into())))
    }

    fn new(source: &str, names: &[(Reads, String)], preset: &Preset) -> Result<Program, GfxError> {
        let id = Program::build(source)?;
        let mut inputs = Vec::new();
        let mut look = |from: Reads, sampler: &str, base: &str| {
            let input = Input {
                from,
                sampler: uniform_location(id, sampler),
                texture_size: uniform_location(id, &format!("{base}TextureSize")),
                input_size: uniform_location(id, &format!("{base}InputSize")),
            };
            if input.sampler >= 0 || input.texture_size >= 0 || input.input_size >= 0 {
                inputs.push(input);
            }
        };
        look(Reads::Input, "Texture", "");
        for (from, base) in names {
            look(*from, &format!("{base}Texture"), base);
        }
        for (i, lut) in preset.luts.iter().enumerate() {
            look(Reads::Lut(i), &lut.name, &lut.name);
        }
        let (mut attributes, mut colour) = (Vec::new(), None);
        unsafe {
            let mut count = 0;
            gl::GetProgramiv(id, gl::ACTIVE_ATTRIBUTES, &mut count);
            for i in 0..count.max(0) as GLuint {
                let mut name = [0u8; 128];
                let (mut len, mut n, mut kind) = (0, 0, 0);
                gl::GetActiveAttrib(
                    id,
                    i,
                    name.len() as i32,
                    &mut len,
                    &mut n,
                    &mut kind,
                    name.as_mut_ptr() as *mut std::ffi::c_char,
                );
                let at = gl::GetAttribLocation(id, name.as_ptr() as *const std::ffi::c_char);
                if at < 0 {
                    continue;
                }
                match &name[..len.max(0) as usize] {
                    b"COLOR" | b"Color" => colour = Some(at as GLuint),
                    _ => attributes.push(at as GLuint),
                }
            }
            gl::UseProgram(id);
            let place = uniform_location(id, "MVPMatrix");
            gl::UniformMatrix4fv(place, 1, gl::FALSE, PLACE.as_ptr());
            gl::Uniform1i(uniform_location(id, "Texture"), 0);
            gl::Uniform1i(uniform_location(id, "FrameDirection"), 1);
        }
        Ok(Program {
            id,
            attributes,
            colour,
            inputs,
            output_size: uniform_location(id, "OutputSize"),
            frame_count: uniform_location(id, "FrameCount"),
        })
    }

    fn for_pass(
        source: &str,
        parameters: &[(String, f32)],
        preset: &Preset,
        at: usize,
    ) -> Result<Program, GfxError> {
        let mut names = vec![
            (Reads::Original, "Orig".to_string()),
            (Reads::Feedback, "Feedback".to_string()),
            (Reads::Past(1), "Prev".to_string()),
        ];
        names.extend((1..HISTORY).map(|n| (Reads::Past(n + 1), format!("Prev{n}"))));
        // 1 is the pass before this one, and the one before the first pass is the game.
        names.extend((1..=at + 1).map(|n| {
            let from = match at.checked_sub(n) {
                Some(pass) => Reads::Pass(pass),
                None => Reads::Original,
            };
            (from, format!("PassPrev{n}"))
        }));
        for (i, pass) in preset.passes.iter().enumerate().take(at) {
            names.push((Reads::Pass(i), format!("Pass{i}")));
            if let Some(alias) = &pass.alias {
                names.push((Reads::Pass(i), alias.clone()));
            }
        }
        let program = Program::new(source, &names, preset)?;
        for (name, value) in parameters {
            unsafe { gl::Uniform1f(uniform_location(program.id, name), *value) };
        }
        Ok(program)
    }

    fn run(&self) {
        unsafe {
            for at in &self.attributes {
                gl::EnableVertexAttribArray(*at);
                gl::VertexAttribPointer(*at, 4, gl::FLOAT, gl::FALSE, 0, std::ptr::null());
            }
            if let Some(at) = self.colour {
                gl::DisableVertexAttribArray(at);
                gl::VertexAttrib4f(at, 1.0, 1.0, 1.0, 1.0);
            }
            gl::DrawArrays(gl::TRIANGLE_STRIP, 0, 4);
            for at in &self.attributes {
                gl::DisableVertexAttribArray(*at);
            }
        }
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        unsafe { gl::DeleteProgram(self.id) };
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Plain,
    Float,
    Srgb,
}

impl Kind {
    fn format(self) -> (GLint, GLenum) {
        match self {
            // Unsized on ES 2, which has no other names for it.
            Kind::Plain if es() => (gl::RGBA as GLint, gl::UNSIGNED_BYTE),
            Kind::Plain => (gl::RGBA8 as GLint, gl::UNSIGNED_BYTE),
            Kind::Float => (gl::RGBA16F as GLint, gl::HALF_FLOAT),
            Kind::Srgb => (gl::SRGB8_ALPHA8 as GLint, gl::UNSIGNED_BYTE),
        }
    }
}

impl Target {
    fn new(size: (u32, u32), reading: Reading, kind: Kind) -> Result<Target, GfxError> {
        let kind = match es() && es_version() < 3 {
            true => Kind::Plain,
            false => kind,
        };
        match Target::of(size, reading, kind) {
            // A GPU that can't draw on the format the preset asked for gets the plain one.
            Err(_) if kind != Kind::Plain => Target::of(size, reading, Kind::Plain),
            made => made,
        }
    }

    fn of(size: (u32, u32), reading: Reading, kind: Kind) -> Result<Target, GfxError> {
        let (inside, of) = kind.format();
        unsafe {
            let (mut tex, mut fbo) = (0, 0);
            gl::GenTextures(1, &mut tex);
            bind(0, tex);
            gl::TexImage2D(
                gl::TEXTURE_2D,
                0,
                inside,
                size.0 as i32,
                size.1 as i32,
                0,
                gl::RGBA,
                of,
                std::ptr::null(),
            );
            reading.apply();
            gl::GenFramebuffers(1, &mut fbo);
            let target = Target {
                tex,
                fbo,
                size,
                srgb: kind == Kind::Srgb,
            };
            gl::BindFramebuffer(gl::FRAMEBUFFER, fbo);
            gl::FramebufferTexture2D(
                gl::FRAMEBUFFER,
                gl::COLOR_ATTACHMENT0,
                gl::TEXTURE_2D,
                tex,
                0,
            );
            match gl::CheckFramebufferStatus(gl::FRAMEBUFFER) {
                gl::FRAMEBUFFER_COMPLETE => Ok(target),
                status => Err(GfxError::Framebuffer(status)),
            }
        }
    }

    fn begin(&self) {
        unsafe {
            gl::BindFramebuffer(gl::FRAMEBUFFER, self.fbo);
            gl::Viewport(0, 0, self.size.0 as i32, self.size.1 as i32);
        }
    }
}

impl Drop for Target {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteFramebuffers(1, &self.fbo);
            gl::DeleteTextures(1, &self.tex);
        }
    }
}

impl Reading {
    /// Set how the texture bound now is read.
    unsafe fn apply(self) {
        // ES 2 has neither for a texture whose sides aren't powers of two.
        let old = es() && es_version() < 3;
        let near = if self.linear { gl::LINEAR } else { gl::NEAREST };
        let far = match (self.mipmap && !old, self.linear) {
            (true, true) => gl::LINEAR_MIPMAP_LINEAR,
            (true, false) => gl::NEAREST_MIPMAP_NEAREST,
            (false, _) => near,
        };
        let wrap = match self.wrap {
            Wrap::Repeat if !old => gl::REPEAT,
            Wrap::Mirror if !old => gl::MIRRORED_REPEAT,
            _ => gl::CLAMP_TO_EDGE,
        };
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, near as i32);
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, far as i32);
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, wrap as i32);
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, wrap as i32);
    }
}

fn lut_texture(lut: &Lut, w: u32, h: u32, rgba: &[u8]) -> GLuint {
    let tex = crate::gl::texture(w, h, gl::NEAREST, gl::CLAMP_TO_EDGE, gl::RGBA, Some(rgba));
    unsafe {
        let reading = Reading {
            linear: lut.linear,
            wrap: lut.wrap,
            mipmap: lut.mipmap,
        };
        reading.apply();
        if lut.mipmap {
            gl::GenerateMipmap(gl::TEXTURE_2D);
        }
    }
    tex
}

fn bind(unit: u32, tex: GLuint) {
    unsafe {
        gl::ActiveTexture(gl::TEXTURE0 + unit);
        gl::BindTexture(gl::TEXTURE_2D, tex);
    }
}

/// What the rest of slot's drawing expects to find as it left it.
struct State {
    fbo: GLint,
    viewport: [GLint; 4],
    blend: bool,
}

impl State {
    fn save() -> State {
        let mut state = State {
            fbo: 0,
            viewport: [0; 4],
            blend: false,
        };
        unsafe {
            gl::GetIntegerv(gl::FRAMEBUFFER_BINDING, &mut state.fbo);
            gl::GetIntegerv(gl::VIEWPORT, state.viewport.as_mut_ptr());
            state.blend = gl::IsEnabled(gl::BLEND) == gl::TRUE;
        }
        state
    }

    fn restore(self) {
        unsafe {
            gl::BindFramebuffer(gl::FRAMEBUFFER, self.fbo as GLuint);
            let [x, y, w, h] = self.viewport;
            gl::Viewport(x, y, w, h);
            if self.blend {
                gl::Enable(gl::BLEND);
            }
            if !es() {
                gl::BindVertexArray(0);
            }
            gl::BindBuffer(gl::ARRAY_BUFFER, 0);
            gl::ActiveTexture(gl::TEXTURE0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shader_goes_to_the_driver_without_what_mali_refuses() {
        let source = "#version 110\n// I\u{f1}igo\n#pragma parameter A \"Gain\" 1.0 0.0 2.0 0.1\n\
            \u{20}#pragma parameter B \"Dark\" 1.0 0.0 2.0 0.1\n#pragma optimize(on)\nvoid main() {}\n";
        let text = body(source);
        assert_eq!(
            text,
            "\n// I igo\n\n\n#pragma optimize(on)\nvoid main() {}\n"
        );
    }
}
