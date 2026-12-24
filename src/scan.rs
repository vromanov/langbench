//! Reads folders on several threads. Each takes a folder from a queue, lists it, and adds what it found.

use crate::tree::{Entry, FILE, FOLDER, LINK, Tree};
use std::sync::{Condvar, Mutex};
use windows::{Function, Library};

const DIRECTORY: u32 = 0x10;
const REPARSE_POINT: u32 = 0x400;
const INVALID_HANDLE: usize = usize::MAX;
const BACKSLASH: u16 = 92;
const STAR: u16 = 42;
const DOT: u16 = 46;

/// WIN32_FIND_DATAW.
#[repr(C)]
struct FindData {
    attributes: u32,
    times: [u32; 6],
    size_high: u32,
    size_low: u32,
    reserved: [u32; 2],
    name: [u16; 260],
    short_name: [u16; 14],
}

/// Windows' functions for listing a folder.
#[derive(Clone, Copy)]
pub struct Files {
    find_first: Function,
    find_next: Function,
    find_close: Function,
    full_path: Function,
}

impl Files {
    pub fn new() -> Files {
        let kernel = Library::load("kernel32.dll").expect("kernel32.dll");
        Files {
            find_first: kernel.get("FindFirstFileExW"),
            find_next: kernel.get("FindNextFileW"),
            find_close: kernel.get("FindClose"),
            full_path: kernel.get("GetFullPathNameW"),
        }
    }

    /// The whole path, in the form that has no limit of 260 characters. `path` ends with a zero.
    pub fn long_path(&self, path: &[u16]) -> Vec<u16> {
        let mut buffer = [0u16; 1024];
        let length = unsafe {
            self.full_path.call(&[path.as_ptr() as usize, buffer.len(), buffer.as_mut_ptr() as usize, 0])
        } as u32 as usize;
        let mut long = Vec::new();
        long.extend_from_slice(&[BACKSLASH, BACKSLASH, 63, BACKSLASH]);
        if length < buffer.len() {
            long.extend_from_slice(&buffer[..length]);
        }
        long
    }

    /// Lists a folder, or gives `false` if Windows doesn't let us.
    fn list(&self, path: &[u16], entries: &mut Vec<Entry>, names: &mut Vec<u16>) -> bool {
        let mut pattern = Vec::new();
        pattern.extend_from_slice(path);
        if path[path.len() - 1] != BACKSLASH {
            pattern.push(BACKSLASH);
        }
        pattern.push(STAR);
        pattern.push(0);
        let mut data = FindData {
            attributes: 0,
            times: [0; 6],
            size_high: 0,
            size_low: 0,
            reserved: [0; 2],
            name: [0; 260],
            short_name: [0; 14],
        };
        let data_at = &raw mut data as usize;
        // Without short names, and with a large buffer.
        let handle = unsafe { self.find_first.call(&[pattern.as_ptr() as usize, 1, data_at, 0, 0, 2]) };
        if handle == INVALID_HANDLE {
            return false;
        }
        loop {
            let length = name_length(&data.name);
            let is_dots = data.name[0] == DOT && (length == 1 || length == 2 && data.name[1] == DOT);
            if !is_dots {
                let kind = if data.attributes & REPARSE_POINT != 0 && data.attributes & DIRECTORY != 0 {
                    LINK
                } else if data.attributes & DIRECTORY != 0 {
                    FOLDER
                } else {
                    FILE
                };
                let size = if kind == FILE { (data.size_high as u64) << 32 | data.size_low as u64 } else { 0 };
                entries.push(Entry { name_at: names.len() as u32, name_length: length as u16, kind, size });
                names.extend_from_slice(&data.name[..length]);
            }
            if unsafe { self.find_next.call(&[handle, data_at]) } as u32 == 0 {
                break;
            }
        }
        unsafe { self.find_close.call(&[handle]) };
        true
    }
}

fn name_length(name: &[u16; 260]) -> usize {
    let mut length = 0;
    while length < name.len() && name[length] != 0 {
        length += 1;
    }
    length
}

struct State {
    tree: Tree,
    queue: Vec<u32>,
    busy: usize,
}

pub struct Scan {
    state: Mutex<State>,
    changed: Condvar,
}

/// How far a scan is.
#[derive(Clone, Copy)]
pub struct Progress {
    pub files: u64,
    pub folders: u64,
    pub bytes: u64,
    pub is_done: bool,
}

impl Scan {
    pub fn new(root: &[u16]) -> Scan {
        let mut queue = Vec::new();
        queue.push(0);
        Scan { state: Mutex::new(State { tree: Tree::new(root), queue, busy: 0 }), changed: Condvar::new() }
    }

    /// Reads folders until none is left. Each thread of the scan runs this.
    pub fn work(&self, files: Files) {
        let mut entries = Vec::new();
        let mut names = Vec::new();
        while let Some((folder, path)) = self.next() {
            entries.clear();
            names.clear();
            let is_readable = files.list(&path, &mut entries, &mut names);
            let mut guard = self.state.lock().unwrap();
            let state = &mut *guard;
            if !is_readable {
                state.tree.unreadable += 1;
            }
            state.tree.add_children(folder, &entries, &names, &mut state.queue);
            state.busy -= 1;
            let wakes = state.queue.len() > 0 || state.busy == 0;
            drop(guard);
            if wakes {
                self.changed.notify_all();
            }
        }
    }

    /// Waits for a folder to read. `None` when there will be no more.
    fn next(&self) -> Option<(u32, Vec<u16>)> {
        let mut guard = self.state.lock().unwrap();
        loop {
            if let Some(folder) = guard.queue.pop() {
                guard.busy += 1;
                let path = guard.tree.path(folder);
                return Some((folder, path));
            }
            if guard.busy == 0 {
                return None;
            }
            guard = self.changed.wait(guard).unwrap();
        }
    }

    pub fn progress(&self) -> Progress {
        let state = self.state.lock().unwrap();
        Progress {
            files: state.tree.files,
            folders: state.tree.folders,
            bytes: state.tree.bytes,
            is_done: state.queue.len() == 0 && state.busy == 0,
        }
    }

    /// Takes the finished tree out, with each folder's size.
    pub fn finish(&self) -> Tree {
        let mut state = self.state.lock().unwrap();
        let mut tree = std::mem::replace(&mut state.tree, Tree::new(&[BACKSLASH]));
        drop(state);
        tree.roll_up();
        tree
    }
}
