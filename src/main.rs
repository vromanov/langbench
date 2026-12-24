//! Shows what fills a disk.
//!
//! diskmap [FOLDER]                    opens the map, of C:\ by default
//! diskmap --scan FOLDER [THREADS]     prints totals and times
//! diskmap --layout COUNT ROUNDS       cuts a window into COUNT rectangles, ROUNDS times
//! diskmap --layout COUNT ROUNDS zeros the same for sizes of 0 before a single 1, which once overflowed the stack
//!
//! Rust and Rattle compile this same file. Only the crates `layout` and `windows` are written twice.

mod scan;
mod tree;
mod view;

use scan::{Files, Scan};
use std::sync::Arc;
use std::time::Instant;
use windows::wide;

const THREADS: usize = 8;

fn scan_folder(folder: &str, threads: usize) {
    let files = Files::new();
    let start = Instant::now();
    let scan = Arc::new(Scan::new(&files.long_path(&wide(folder))));
    let mut workers = Vec::new();
    for _ in 0..threads {
        let scan = scan.clone();
        workers.push(std::thread::spawn(move || scan.work(files)));
    }
    for worker in workers {
        worker.join().unwrap();
    }
    let read = start.elapsed().as_micros();
    let start = Instant::now();
    let tree = scan.finish();
    let summed = start.elapsed().as_micros();
    println!("folders {}", tree.folders);
    println!("files {}", tree.files);
    println!("bytes {}", tree.nodes[0].size);
    println!("unreadable {}", tree.unreadable);
    println!("scan_us {read}");
    println!("sum_us {summed}");
}

/// Numbers that look random and are the same in each run.
struct Numbers {
    state: u64,
}

impl Numbers {
    fn next(&mut self) -> u64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        self.state
    }
}

fn cut_windows(count: usize, rounds: usize, zeros: bool) {
    let mut numbers = Numbers { state: 88172645463325252 };
    let mut sizes = Vec::new();
    for i in 0..count {
        let bits = numbers.next() % 40;
        let size = numbers.next() >> (24 + bits);
        sizes.push(if zeros { (i + 1 == count) as u64 } else { size });
    }
    let start = Instant::now();
    let mut check: u64 = 0;
    for round in 0..rounds {
        let rects = layout::tile(&sizes, 1920 + (round % 7) as u32, 1080);
        for rect in &rects {
            let mixed = rect.x as u64 ^ (rect.y as u64) << 16 ^ (rect.width as u64) << 32 ^ (rect.height as u64) << 48;
            check = (check ^ mixed).wrapping_mul(1099511628211);
        }
    }
    let cut = start.elapsed().as_micros();
    let mut sums = vec![0u128; count + 1];
    let mut rects = layout::tile(&sizes, 1920, 1080);
    layout::tile_with_sums(&sizes, 1920, 1080, &mut sums, &mut rects);
    let mut points = Vec::new();
    for _ in 0..rounds {
        points.push(((numbers.next() % 1920) as u32, (numbers.next() % 1080) as u32));
    }
    let start = Instant::now();
    let mut found: usize = 0;
    for &(x, y) in &points {
        if let Some(index) = layout::find(&rects, x, y) {
            found += index;
        }
    }
    let searched = start.elapsed().as_micros();
    let start = Instant::now();
    let mut found_down: usize = 0;
    for &(x, y) in &points {
        if let Some(index) = layout::find_down(&sums, count, 1920, 1080, x, y) {
            found_down += index;
        }
    }
    let went_down = start.elapsed().as_micros();
    println!("check {check}");
    println!("found {found}");
    println!("cut_us {cut}");
    println!("find_us {searched}");
    println!("found_down {found_down}");
    println!("find_down_us {went_down}");
}

fn number(word: Option<&String>, default: usize) -> usize {
    match word {
        Some(word) => word.parse::<usize>().unwrap_or(default),
        None => default,
    }
}

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let folder = match words.get(1) {
        Some(folder) => folder.as_str(),
        None => ".",
    };
    match words.first() {
        Some(word) if word == "--scan" => scan_folder(folder, number(words.get(2), THREADS).max(1)),
        Some(word) if word == "--layout" => {
            let zeros = match words.get(3) {
                Some(word) => word == "zeros",
                None => false,
            };
            cut_windows(number(words.get(1), 1000), number(words.get(2), 1000), zeros)
        }
        Some(word) => view::show(word, THREADS),
        None => view::show("C:\\", THREADS),
    }
}
