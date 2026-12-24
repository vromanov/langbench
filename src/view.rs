//! The window: nested rectangles, one for each folder and file, as large as what they hold.

use crate::scan::{Files, Scan};
use crate::tree::{FOLDER, Tree};
use layout::Rect;
use std::sync::Arc;
use windows::{Event, Function, Library, next_event, wide, window_procedure};

const WM_SIZE: u32 = 0x0005;
const WM_PAINT: u32 = 0x000f;
const WM_KEYDOWN: u32 = 0x0100;
const WM_TIMER: u32 = 0x0113;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_RBUTTONDOWN: u32 = 0x0204;
const KEY_BACK: usize = 0x08;
const KEY_ESCAPE: usize = 0x1b;

/// DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS, and DT_RIGHT or DT_CENTER.
const LEFT: usize = 0x8824;
const RIGHT: usize = 0x8826;
const CENTER: usize = 0x8825;

const BACKGROUND: u32 = 0x1e1a18;
const TEXT: u32 = 0xf0f0f0;
const DIM_TEXT: u32 = 0xa8a29c;
const HOVERED: u32 = 0xffffff;
/// COLORREFs, so blue comes first.
const COLOURS: [u32; 8] = [0x9c6a3c, 0x4f8a46, 0x3c6fb8, 0x8c4f86, 0x8a8437, 0x4850b0, 0x6e7d30, 0xa05a5a];

const DEEPEST: u32 = 3;
const HEADER: i32 = 52;
const LABEL: i32 = 20;

#[derive(Clone, Copy)]
struct Bounds {
    left: i32,
    top: i32,
    width: i32,
    height: i32,
}

/// A folder or a file on the screen. The smallest ones of a folder share one, which has no node.
#[derive(Clone, Copy)]
struct Tile {
    node: Option<u32>,
    /// The folder that holds it.
    inside: u32,
    /// How many items it stands for.
    items: u32,
    bounds: Bounds,
    colour: u32,
}

/// Windows' functions for a window, found once.
struct Screen {
    get_message: Function,
    translate_message: Function,
    dispatch_message: Function,
    begin_paint: Function,
    end_paint: Function,
    invalidate: Function,
    client_rect: Function,
    fill_rect: Function,
    draw_text: Function,
    set_timer: Function,
    kill_timer: Function,
    create_dc: Function,
    create_bitmap: Function,
    select: Function,
    delete_object: Function,
    delete_dc: Function,
    copy: Function,
    brush_colour: Function,
    text_colour: Function,
    back_mode: Function,
    brush: usize,
    font: usize,
    small_font: usize,
    window: usize,
    /// Dots per inch, where 96 is a plain screen.
    dpi: i32,
}

impl Screen {
    fn open(title: &str) -> Screen {
        let user = Library::load("user32.dll").expect("user32.dll");
        let gdi = Library::load("gdi32.dll").expect("gdi32.dll");
        let kernel = Library::load("kernel32.dll").expect("kernel32.dll");
        let (class, title, face) = (wide("DiskMap"), wide(title), wide("Segoe UI"));
        unsafe {
            if let Some(aware) = user.function("SetProcessDpiAwarenessContext") {
                aware.call(&[-4isize as usize]);
            }
            let instance = kernel.get("GetModuleHandleW").call(&[0]);
            let cursor = user.get("LoadCursorW").call(&[0, 32512]);
            // WNDCLASSW: style, procedure, extra bytes, instance, icon, cursor, background, menu, class name.
            let class_data: [usize; 9] = [3, window_procedure(), 0, instance, 0, cursor, 0, 0, class.as_ptr() as usize];
            user.get("RegisterClassW").call(&[class_data.as_ptr() as usize]);
            let default = 0x80000000usize;
            let window = user.get("CreateWindowExW").call(&[
                0, class.as_ptr() as usize, title.as_ptr() as usize, 0x00cf0000,
                default, default, 1280, 800, 0, 0, instance, 0,
            ]);
            if window == 0 {
                panic!("Windows opened no window");
            }
            // A dark title bar. Older versions of Windows refuse this, and then it stays light.
            if let Some(dwm) = Library::load("dwmapi.dll") {
                let dark: [u32; 1] = [1];
                dwm.get("DwmSetWindowAttribute").call(&[window, 20, dark.as_ptr() as usize, 4]);
            }
            let dpi = match user.function("GetDpiForWindow") {
                Some(function) => function.call(&[window]) as u32 as i32,
                None => 96,
            };
            let create_font = gdi.get("CreateFontW");
            let font = |points: i32| {
                let height = -((points * dpi / 96) as isize);
                create_font.call(&[height as usize, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr() as usize])
            };
            user.get("ShowWindow").call(&[window, 5]);
            Screen {
                get_message: user.get("GetMessageW"),
                translate_message: user.get("TranslateMessage"),
                dispatch_message: user.get("DispatchMessageW"),
                begin_paint: user.get("BeginPaint"),
                end_paint: user.get("EndPaint"),
                invalidate: user.get("InvalidateRect"),
                client_rect: user.get("GetClientRect"),
                fill_rect: user.get("FillRect"),
                draw_text: user.get("DrawTextW"),
                set_timer: user.get("SetTimer"),
                kill_timer: user.get("KillTimer"),
                create_dc: gdi.get("CreateCompatibleDC"),
                create_bitmap: gdi.get("CreateCompatibleBitmap"),
                select: gdi.get("SelectObject"),
                delete_object: gdi.get("DeleteObject"),
                delete_dc: gdi.get("DeleteDC"),
                copy: gdi.get("BitBlt"),
                brush_colour: gdi.get("SetDCBrushColor"),
                text_colour: gdi.get("SetTextColor"),
                back_mode: gdi.get("SetBkMode"),
                // DC_BRUSH, whose colour is the drawing's.
                brush: gdi.get("GetStockObject").call(&[18]),
                font: font(15),
                small_font: font(12),
                window,
                dpi,
            }
        }
    }

    fn scaled(&self, pixels: i32) -> i32 {
        pixels * self.dpi / 96
    }

    fn size(&self) -> (i32, i32) {
        let mut rect: [i32; 4] = [0; 4];
        unsafe { self.client_rect.call(&[self.window, rect.as_mut_ptr() as usize]) };
        (rect[2], rect[3])
    }

    /// Waits for a message, and gives the events that it caused. `None` when the window is gone.
    fn wait(&self) -> Option<Vec<Event>> {
        let mut message: [usize; 6] = [0; 6];
        let at = message.as_mut_ptr() as usize;
        let got = unsafe { self.get_message.call(&[at, 0, 0, 0]) } as u32;
        if got == 0 || got == u32::MAX {
            return None;
        }
        unsafe {
            self.translate_message.call(&[at]);
            self.dispatch_message.call(&[at]);
        }
        let mut events = Vec::new();
        while let Some(event) = next_event() {
            events.push(event);
        }
        Some(events)
    }

    fn repaint(&self) {
        unsafe { self.invalidate.call(&[self.window, 0, 0]) };
    }

    fn fill(&self, dc: usize, bounds: Bounds, colour: u32) {
        let rect: [i32; 4] = [bounds.left, bounds.top, bounds.left + bounds.width, bounds.top + bounds.height];
        unsafe {
            self.brush_colour.call(&[dc, colour as usize]);
            self.fill_rect.call(&[dc, rect.as_ptr() as usize, self.brush]);
        }
    }

    fn write(&self, dc: usize, bounds: Bounds, text: &[u16], font: usize, colour: u32, place: usize) {
        let rect: [i32; 4] = [bounds.left, bounds.top, bounds.left + bounds.width, bounds.top + bounds.height];
        unsafe {
            self.select.call(&[dc, font]);
            self.text_colour.call(&[dc, colour as usize]);
            self.draw_text.call(&[dc, text.as_ptr() as usize, text.len(), rect.as_ptr() as usize, place]);
        }
    }
}

/// `text` in UTF-16, with no zero after it.
fn units(text: &str) -> Vec<u16> {
    let mut units = wide(text);
    units.pop();
    units
}

fn size_text(bytes: u64) -> String {
    let names = ["B", "KB", "MB", "GB", "TB"];
    let mut unit = 0;
    let mut tenths = bytes as u128 * 10;
    while tenths >= 10240 && unit < 4 {
        tenths /= 1024;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{}.{} {}", tenths / 10, tenths % 10, names[unit])
    }
}

/// A path as people write it, without the mark for long ones.
fn shown(path: &[u16]) -> &[u16] {
    if path.len() > 4 { &path[4..] } else { path }
}

/// Between a colour and the background: 0 is the background, and 100 the colour.
fn mixed(colour: u32, percent: u32) -> u32 {
    let mut out = 0;
    for shift in [0, 8, 16] {
        let (a, b) = (colour >> shift & 255, BACKGROUND >> shift & 255);
        out |= (a * percent + b * (100 - percent)) / 100 << shift;
    }
    out
}

struct Map {
    tree: Tree,
    folder: u32,
    /// A tile stands after the one that it is inside.
    tiles: Vec<Tile>,
    /// The same tiles from the last to the first, so the first that has a point is the innermost.
    targets: Vec<Rect>,
    hovered: Option<usize>,
}

impl Map {
    fn new(tree: Tree) -> Map {
        Map { tree, folder: 0, tiles: Vec::new(), targets: Vec::new(), hovered: None }
    }

    fn arrange(&mut self, screen: &Screen) {
        let (width, height) = screen.size();
        let top = screen.scaled(HEADER);
        self.tiles.clear();
        self.hovered = None;
        self.add_tiles(self.folder, Bounds { left: 0, top, width, height: height - top }, 0, 0, screen);
        self.targets.clear();
        for tile in self.tiles.iter().rev() {
            let b = tile.bounds;
            self.targets.push(Rect { x: b.left as u32, y: b.top as u32, width: b.width as u32, height: b.height as u32 });
        }
    }

    fn add_tiles(&mut self, folder: u32, area: Bounds, depth: u32, colour: u32, screen: &Screen) {
        if area.width < 4 || area.height < 4 {
            return;
        }
        let total = self.tree.nodes[folder as usize].size;
        let children = self.tree.largest_first(folder);
        // An item that would get less than 12 pixels goes into the last tile, with all smaller ones.
        let pixels = area.width as u128 * area.height as u128;
        let mut sizes = Vec::new();
        let mut kept = 0;
        let mut left = total;
        while kept < children.len() {
            let size = self.tree.nodes[children[kept] as usize].size;
            if size == 0 || (size as u128 * pixels) < 12 * total as u128 {
                break;
            }
            sizes.push(size);
            left -= size;
            kept += 1;
        }
        if left > 0 {
            sizes.push(left);
        }
        let rects = layout::tile(&sizes, area.width as u32, area.height as u32);
        for (i, rect) in rects.iter().enumerate() {
            let bounds = Bounds {
                left: area.left + rect.x as i32,
                top: area.top + rect.y as i32,
                width: rect.width as i32,
                height: rect.height as i32,
            };
            let base = if depth == 0 { COLOURS[i % COLOURS.len()] } else { colour };
            if i == kept {
                let items = (children.len() - kept) as u32;
                self.tiles.push(Tile { node: None, inside: folder, items, bounds, colour: mixed(base, 25) });
                continue;
            }
            let node = children[i];
            let is_folder = self.tree.nodes[node as usize].kind == FOLDER;
            let strength = if is_folder { 45 + depth * 12 } else { 85 };
            self.tiles.push(Tile { node: Some(node), inside: folder, items: 1, bounds, colour: mixed(base, strength) });
            let label = screen.scaled(LABEL);
            if is_folder && depth + 1 < DEEPEST && bounds.width > label * 3 && bounds.height > label * 2 {
                let inner = Bounds {
                    left: bounds.left + 3,
                    top: bounds.top + label,
                    width: bounds.width - 6,
                    height: bounds.height - label - 3,
                };
                self.add_tiles(node, inner, depth + 1, base, screen);
            }
        }
    }

    fn tile_at(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 {
            return None;
        }
        match layout::find(&self.targets, x as u32, y as u32) {
            Some(index) => Some(self.tiles.len() - 1 - index),
            None => None,
        }
    }

    /// The folder to open for a click on a tile: itself, or the one that has the file.
    fn folder_of(&self, tile: Tile) -> u32 {
        match tile.node {
            Some(node) if self.tree.nodes[node as usize].kind == FOLDER => node,
            _ => tile.inside,
        }
    }

    fn draw(&self, screen: &Screen, dc: usize, width: i32) {
        for (i, tile) in self.tiles.iter().enumerate() {
            let b = tile.bounds;
            if b.width < 1 || b.height < 1 {
                continue;
            }
            screen.fill(dc, b, if self.hovered == Some(i) { HOVERED } else { BACKGROUND });
            if b.width > 2 && b.height > 2 {
                let inner = Bounds { left: b.left + 1, top: b.top + 1, width: b.width - 2, height: b.height - 2 };
                screen.fill(dc, inner, tile.colour);
            }
            let label = screen.scaled(LABEL);
            if b.width > label * 2 && b.height >= label {
                let line = Bounds { left: b.left + 5, top: b.top, width: b.width - 8, height: label };
                screen.write(dc, line, &self.caption(tile, b.width > label * 7), screen.small_font, TEXT, LEFT);
            }
        }
        let margin = screen.scaled(10);
        let line = screen.scaled(HEADER) / 2;
        let whole = self.tree.nodes[self.folder as usize];
        let first = Bounds { left: margin, top: 0, width: width - 2 * margin, height: line };
        let second = Bounds { left: margin, top: line - screen.scaled(3), width: width - 2 * margin, height: line };
        let left = Bounds { left: margin, top: 0, width: width * 7 / 10, height: line };
        screen.write(dc, left, shown(&self.tree.path(self.folder)), screen.font, TEXT, LEFT);
        let total = units(&format!("{} in {} files", size_text(whole.size), whole.files));
        screen.write(dc, first, &total, screen.font, TEXT, RIGHT);
        match self.hovered {
            Some(index) => {
                let tile = self.tiles[index];
                let mut text = match tile.node {
                    Some(node) => {
                        let mut text = units(&format!("{}   ", size_text(self.tree.nodes[node as usize].size)));
                        text.extend_from_slice(shown(&self.tree.path(node)));
                        text
                    }
                    None => units(&format!("{} small items in ", tile.items)),
                };
                if tile.node.is_none() {
                    text.extend_from_slice(shown(&self.tree.path(tile.inside)));
                }
                screen.write(dc, second, &text, screen.small_font, DIM_TEXT, LEFT);
            }
            None => {
                let mut hint = String::from("Left click opens a folder, right click goes back");
                if self.tree.unreadable > 0 {
                    hint.push_str(&format!(".   {} folders could not be read", self.tree.unreadable));
                }
                screen.write(dc, second, &units(&hint), screen.small_font, DIM_TEXT, LEFT);
            }
        }
    }

    fn caption(&self, tile: &Tile, has_room: bool) -> Vec<u16> {
        let Some(node) = tile.node else { return units(&format!("+{}", tile.items)) };
        let mut text = Vec::new();
        text.extend_from_slice(self.tree.name(node));
        if has_room {
            text.extend_from_slice(&units(&format!("   {}", size_text(self.tree.nodes[node as usize].size))));
        }
        text
    }
}

fn paint(screen: &Screen, scan: &Scan, map: Option<&Map>) {
    let mut data: [usize; 9] = [0; 9];
    let (width, height) = screen.size();
    let whole = Bounds { left: 0, top: 0, width, height };
    unsafe {
        let window_dc = screen.begin_paint.call(&[screen.window, data.as_mut_ptr() as usize]);
        // Everything is drawn beside the screen first, so nothing flickers.
        let dc = screen.create_dc.call(&[window_dc]);
        let bitmap = screen.create_bitmap.call(&[window_dc, width as usize, height as usize]);
        let old = screen.select.call(&[dc, bitmap]);
        let old_font = screen.select.call(&[dc, screen.font]);
        screen.back_mode.call(&[dc, 1]);
        screen.fill(dc, whole, BACKGROUND);
        match map {
            Some(map) => map.draw(screen, dc, width),
            None => {
                let progress = scan.progress();
                let text = format!("Reading: {} files in {} folders, {}", progress.files, progress.folders, size_text(progress.bytes));
                screen.write(dc, whole, &units(&text), screen.font, TEXT, CENTER);
            }
        }
        screen.copy.call(&[window_dc, 0, 0, width as usize, height as usize, dc, 0, 0, 0x00cc0020]);
        screen.select.call(&[dc, old_font]);
        screen.select.call(&[dc, old]);
        screen.delete_object.call(&[bitmap]);
        screen.delete_dc.call(&[dc]);
        screen.end_paint.call(&[screen.window, data.as_ptr() as usize]);
    }
}

fn position(event: &Event) -> (i32, i32) {
    ((event.lparam & 0xffff) as u16 as i16 as i32, (event.lparam >> 16 & 0xffff) as u16 as i16 as i32)
}

/// Opens the window, reads the folder in the background, and returns when the window is closed.
pub fn show(folder: &str, threads: usize) {
    let files = Files::new();
    let scan = Arc::new(Scan::new(&files.long_path(&wide(folder))));
    for _ in 0..threads {
        let scan = scan.clone();
        std::thread::spawn(move || scan.work(files));
    }
    let screen = Screen::open("Disk map");
    unsafe { screen.set_timer.call(&[screen.window, 1, 100, 0]) };
    let mut map: Option<Map> = None;
    while let Some(events) = screen.wait() {
        for event in &events {
            if event.message == WM_PAINT {
                paint(&screen, &scan, map.as_ref());
            } else if event.message == WM_TIMER && map.is_none() {
                if scan.progress().is_done {
                    unsafe { screen.kill_timer.call(&[screen.window, 1]) };
                    let mut ready = Map::new(scan.finish());
                    ready.arrange(&screen);
                    map = Some(ready);
                }
                screen.repaint();
            } else if let Some(map) = &mut map {
                react(map, &screen, event);
            }
        }
    }
}

fn react(map: &mut Map, screen: &Screen, event: &Event) {
    let (x, y) = position(event);
    let is_back_key = event.message == WM_KEYDOWN && (event.wparam == KEY_BACK || event.wparam == KEY_ESCAPE);
    if event.message == WM_SIZE {
        map.arrange(screen);
        screen.repaint();
    } else if event.message == WM_MOUSEMOVE {
        let hovered = map.tile_at(x, y);
        if hovered != map.hovered {
            map.hovered = hovered;
            screen.repaint();
        }
    } else if event.message == WM_LBUTTONDOWN {
        if let Some(index) = map.tile_at(x, y) {
            map.folder = map.folder_of(map.tiles[index]);
            map.arrange(screen);
            screen.repaint();
        }
    } else if (event.message == WM_RBUTTONDOWN || is_back_key) && map.folder != 0 {
        map.folder = map.tree.nodes[map.folder as usize].parent;
        map.arrange(screen);
        screen.repaint();
    }
}
