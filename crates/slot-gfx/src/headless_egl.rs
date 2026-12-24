//! An OpenGL ES context with no window, for tests on Linux: Mesa's surfaceless platform, which
//! draws in software when there is no GPU. The context is ES, as on the handhelds.

use std::ffi::c_void;
use std::mem::ManuallyDrop;

use libloading::Library;

use crate::fbdev::{
    egl_context, egl_init, gl_proc, open_gles, Egl, Ptr, EGL_NONE, EGL_OPENGL_ES2_BIT,
    EGL_RENDERABLE_TYPE, EGL_SURFACE_TYPE,
};
use crate::surface::{GfxError, Surface, OUT_H, OUT_W};

const EGL_PBUFFER_BIT: i32 = 0x0001;

pub struct HeadlessSurface {
    /// Neither library is ever unloaded: a test may drop what it drew with after this, and
    /// Mesa's own threads are still running.
    egl: ManuallyDrop<Egl>,
    gles: ManuallyDrop<Library>,
    display: Ptr,
    context: Ptr,
}

impl HeadlessSurface {
    pub fn new() -> Result<Self, GfxError> {
        // Mesa reads this when the display is first asked for.
        std::env::set_var("EGL_PLATFORM", "surfaceless");
        let egl = Egl::load()?;
        let gles = open_gles()?;
        let attrs = [
            EGL_SURFACE_TYPE,
            EGL_PBUFFER_BIT,
            EGL_RENDERABLE_TYPE,
            EGL_OPENGL_ES2_BIT,
            EGL_NONE,
        ];
        let (display, context) = unsafe {
            let display = (egl.get_display)(std::ptr::null_mut());
            if display.is_null() {
                return Err(egl.fail("eglGetDisplay"));
            }
            egl_init(&egl, display)?;
            let (mut config, mut found): (Ptr, i32) = (std::ptr::null_mut(), 0);
            if (egl.choose_config)(display, attrs.as_ptr(), &mut config, 1, &mut found) == 0
                || found == 0
            {
                return Err(egl.fail("eglChooseConfig"));
            }
            (display, egl_context(&egl, display, config)?)
        };
        let mut surface = HeadlessSurface {
            egl: ManuallyDrop::new(egl),
            gles: ManuallyDrop::new(gles),
            display,
            context,
        };
        surface.make_current()?;
        Ok(surface)
    }
}

impl Surface for HeadlessSurface {
    fn make_current(&mut self) -> Result<(), GfxError> {
        let none = std::ptr::null_mut();
        match unsafe { (self.egl.make_current)(self.display, none, none, self.context) } {
            0 => Err(self.egl.fail("eglMakeCurrent")),
            _ => Ok(()),
        }
    }

    fn window_size(&self) -> (u32, u32) {
        (OUT_W, OUT_H)
    }

    fn swap(&mut self) -> Result<(), GfxError> {
        Ok(())
    }

    fn proc_address(&self, name: &str) -> *const c_void {
        gl_proc(&self.egl, &self.gles, name)
    }
}

impl Drop for HeadlessSurface {
    fn drop(&mut self) {
        let none = std::ptr::null_mut();
        // The display is shared by every surface in the process, so it stays open.
        unsafe { (self.egl.make_current)(self.display, none, none, none) };
    }
}
