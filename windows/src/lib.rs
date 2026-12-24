//! The part of the Rattle port's `windows` crate that this program uses, for Rust: the same names and behavior.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::ffi::{CString, c_void};

const WM_PAINT: u32 = 0x000f;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_DESTROY: u32 = 0x0002;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryA(name: *const i8) -> *mut c_void;
    fn GetProcAddress(library: *mut c_void, name: *const i8) -> *mut c_void;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn DefWindowProcW(window: usize, message: u32, wparam: usize, lparam: usize) -> isize;
    fn PostQuitMessage(status: i32);
}

#[derive(Clone, Copy)]
pub struct Library {
    handle: usize,
}

#[derive(Clone, Copy)]
pub struct Function {
    address: usize,
}

/// A message that Windows sent to a window: its handle, the message's number and its two arguments.
#[derive(Clone, Copy)]
pub struct Event {
    pub window: usize,
    pub message: u32,
    pub wparam: usize,
    pub lparam: usize,
}

/// `text` in UTF-16, and a zero after it.
pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

impl Library {
    pub fn load(name: &str) -> Option<Library> {
        let name = CString::new(name).ok()?;
        let handle = unsafe { LoadLibraryA(name.as_ptr().cast()) } as usize;
        (handle != 0).then_some(Library { handle })
    }

    pub fn function(&self, name: &str) -> Option<Function> {
        let name = CString::new(name).ok()?;
        let address = unsafe { GetProcAddress(self.handle as *mut c_void, name.as_ptr().cast()) } as usize;
        (address != 0).then_some(Function { address })
    }

    pub fn get(&self, name: &str) -> Function {
        self.function(name).unwrap_or_else(|| panic!("this Windows has no function {name}"))
    }
}

type Any = unsafe extern "system" fn(
    usize, usize, usize, usize, usize, usize, usize, usize,
    usize, usize, usize, usize, usize, usize, usize, usize,
) -> usize;

impl Function {
    /// Calls it with these arguments, at most 16.
    ///
    /// # Safety
    /// Windows may read or write anything that an argument points to.
    pub unsafe fn call(&self, arguments: &[usize]) -> usize {
        let mut v = [0; 16];
        v[..arguments.len()].copy_from_slice(arguments);
        unsafe {
            let function: Any = std::mem::transmute(self.address);
            function(
                v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7],
                v[8], v[9], v[10], v[11], v[12], v[13], v[14], v[15],
            )
        }
    }
}

thread_local! {
    /// Windows calls the procedure on the thread that reads the messages, so the queue is that thread's.
    static EVENTS: RefCell<VecDeque<Event>> = const { RefCell::new(VecDeque::new()) };
}

unsafe extern "system" fn procedure(window: usize, message: u32, wparam: usize, lparam: usize) -> isize {
    EVENTS.with_borrow_mut(|events| events.push_back(Event { window, message, wparam, lparam }));
    match message {
        WM_PAINT => 0,
        WM_ERASEBKGND => 1,
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            0
        }
        _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
}

/// A window procedure that queues each message for `next_event`.
pub fn window_procedure() -> usize {
    procedure as *const () as usize
}

/// The oldest message that the window procedure queued, if any.
pub fn next_event() -> Option<Event> {
    EVENTS.with_borrow_mut(VecDeque::pop_front)
}
