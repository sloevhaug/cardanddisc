use crate::surface::{GfxError, Surface, OUT_H, OUT_W};
use libloading::Library;
use std::ffi::{c_void, CString};

const LIBRARY: &str = "libEGL.so.1";

const EGL_SURFACE_TYPE: i32 = 0x3033;
const EGL_PBUFFER_BIT: i32 = 0x0001;
const EGL_RENDERABLE_TYPE: i32 = 0x3040;
const EGL_OPENGL_BIT: i32 = 0x0008;
const EGL_RED_SIZE: i32 = 0x3024;
const EGL_GREEN_SIZE: i32 = 0x3023;
const EGL_BLUE_SIZE: i32 = 0x3022;
const EGL_ALPHA_SIZE: i32 = 0x3021;
const EGL_NONE: i32 = 0x3038;
const EGL_OPENGL_API: u32 = 0x30A2;
const EGL_PLATFORM_SURFACELESS_MESA: u32 = 0x31DD;
const EGL_CONTEXT_MAJOR_VERSION: i32 = 0x3098;
const EGL_CONTEXT_MINOR_VERSION: i32 = 0x30FB;
const EGL_CONTEXT_OPENGL_PROFILE_MASK: i32 = 0x30FD;
const EGL_CONTEXT_OPENGL_CORE_PROFILE_BIT: i32 = 0x0001;

type Ptr = *mut c_void;

pub struct HeadlessSurface {
    lib: &'static Library,
    display: Ptr,
    context: Ptr,
}

fn sym<T: Copy>(lib: &Library, name: &str) -> Result<T, GfxError> {
    unsafe { lib.get::<T>(name.as_bytes()) }
        .map(|s| *s)
        .map_err(|e| GfxError::Context(format!("egl symbol {name}: {e}")))
}

fn fail(lib: &Library, what: &str) -> GfxError {
    let code = sym::<unsafe extern "C" fn() -> i32>(lib, "eglGetError")
        .map(|f| unsafe { f() })
        .unwrap_or(0);
    GfxError::Context(format!("{what}: egl error 0x{code:x}"))
}

impl HeadlessSurface {
    pub fn new() -> Result<Self, GfxError> {
        let lib = unsafe { Library::new(LIBRARY) }
            .map_err(|e| GfxError::Context(format!("{LIBRARY}: {e}")))?;
        let lib: &'static Library = Box::leak(Box::new(lib));
        let get_platform_display: unsafe extern "C" fn(u32, Ptr, *const i32) -> Ptr =
            sym(lib, "eglGetPlatformDisplay")?;
        let initialize: unsafe extern "C" fn(Ptr, *mut i32, *mut i32) -> u32 =
            sym(lib, "eglInitialize")?;
        let bind_api: unsafe extern "C" fn(u32) -> u32 = sym(lib, "eglBindAPI")?;
        let choose_config: unsafe extern "C" fn(Ptr, *const i32, *mut Ptr, i32, *mut i32) -> u32 =
            sym(lib, "eglChooseConfig")?;
        let create_context: unsafe extern "C" fn(Ptr, Ptr, Ptr, *const i32) -> Ptr =
            sym(lib, "eglCreateContext")?;
        let make_current: unsafe extern "C" fn(Ptr, Ptr, Ptr, Ptr) -> u32 =
            sym(lib, "eglMakeCurrent")?;
        let config_attrs = [
            EGL_SURFACE_TYPE,
            EGL_PBUFFER_BIT,
            EGL_RENDERABLE_TYPE,
            EGL_OPENGL_BIT,
            EGL_RED_SIZE,
            8,
            EGL_GREEN_SIZE,
            8,
            EGL_BLUE_SIZE,
            8,
            EGL_ALPHA_SIZE,
            8,
            EGL_NONE,
        ];
        let context_attrs = [
            EGL_CONTEXT_MAJOR_VERSION,
            3,
            EGL_CONTEXT_MINOR_VERSION,
            3,
            EGL_CONTEXT_OPENGL_PROFILE_MASK,
            EGL_CONTEXT_OPENGL_CORE_PROFILE_BIT,
            EGL_NONE,
        ];
        unsafe {
            let display = get_platform_display(
                EGL_PLATFORM_SURFACELESS_MESA,
                std::ptr::null_mut(),
                std::ptr::null(),
            );
            if display.is_null() {
                return Err(fail(lib, "eglGetPlatformDisplay"));
            }
            if initialize(display, std::ptr::null_mut(), std::ptr::null_mut()) == 0 {
                return Err(fail(lib, "eglInitialize"));
            }
            if bind_api(EGL_OPENGL_API) == 0 {
                return Err(fail(lib, "eglBindAPI"));
            }
            let mut config: Ptr = std::ptr::null_mut();
            let mut found = 0;
            if choose_config(display, config_attrs.as_ptr(), &mut config, 1, &mut found) == 0
                || found == 0
            {
                return Err(fail(lib, "eglChooseConfig"));
            }
            let context = create_context(
                display,
                config,
                std::ptr::null_mut(),
                context_attrs.as_ptr(),
            );
            if context.is_null() {
                return Err(fail(lib, "eglCreateContext"));
            }
            let none = std::ptr::null_mut();
            if make_current(display, none, none, context) == 0 {
                return Err(fail(lib, "eglMakeCurrent"));
            }
            Ok(HeadlessSurface {
                lib,
                display,
                context,
            })
        }
    }

    fn bind(&self, context: Ptr) -> u32 {
        let make_current: Result<unsafe extern "C" fn(Ptr, Ptr, Ptr, Ptr) -> u32, _> =
            sym(self.lib, "eglMakeCurrent");
        let none = std::ptr::null_mut();
        make_current.map_or(0, |f| unsafe { f(self.display, none, none, context) })
    }
}

impl Surface for HeadlessSurface {
    fn make_current(&mut self) -> Result<(), GfxError> {
        match self.bind(self.context) {
            0 => Err(fail(self.lib, "eglMakeCurrent")),
            _ => Ok(()),
        }
    }

    fn window_size(&self) -> (u32, u32) {
        (OUT_W, OUT_H)
    }

    fn swap(&mut self) -> Result<(), GfxError> {
        unsafe { gl::Flush() };
        Ok(())
    }

    fn proc_address(&self, name: &str) -> *const c_void {
        let Ok(c) = CString::new(name) else {
            return std::ptr::null();
        };
        match sym::<unsafe extern "C" fn(*const std::ffi::c_char) -> *const c_void>(
            self.lib,
            "eglGetProcAddress",
        ) {
            Ok(f) => unsafe { f(c.as_ptr()) },
            Err(_) => std::ptr::null(),
        }
    }
}

impl Drop for HeadlessSurface {
    fn drop(&mut self) {
        self.bind(std::ptr::null_mut());
        if let Ok(destroy) =
            sym::<unsafe extern "C" fn(Ptr, Ptr) -> u32>(self.lib, "eglDestroyContext")
        {
            unsafe { destroy(self.display, self.context) };
        }
    }
}
