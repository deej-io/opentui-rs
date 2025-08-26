use std::ptr::null_mut;

use opentui_sys::{CliRenderer, clearTerminal, createRenderer, destroyRenderer};

// TODO: use recommended error crate for libraries...
type Error = Box<dyn std::error::Error>;

pub struct Renderer {
    inner: *mut CliRenderer,
}

impl Renderer {
    pub fn new(width: u32, height: u32) -> Result<Renderer, Error> {
        let inner = unsafe { createRenderer(width, height) };
        if inner.is_null() {
            return Err("Failed to create renderer".into());
        }
        Ok(Renderer { inner })
    }

    // TODO: This mut techincally isn't needed because the inner ptr is a *mut.
    // This is strictly more correct as it is mutating internal state.
    pub fn clear(&mut self) {
        unsafe { clearTerminal(self.inner) };
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe { destroyRenderer(self.inner, false, 0) };
        self.inner = null_mut();
    }
}
