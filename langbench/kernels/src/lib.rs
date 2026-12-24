//! The work that `langbench` times. Nothing here comes from a library but `Vec` and `Box`, so it compares languages.
//!
//! The file is Rust, Rattle's Rust dialect, and plain Rattle at once. For plain Rattle, the build takes the mark off
//! the lines that start with `//@rattle`. Plain Rattle checks no index and no overflow at run time.

const MIX: u64 = 0x9e37_79b9_7f4a_7c15;

/// Numbers that look random and are the same in each run.
//@rattle #[derive(Drop)]
pub struct Numbers {
    state: u64,
}

impl Numbers {
    pub fn new() -> Numbers {
        Numbers { state: 88172645463325252 }
    }

    pub fn next(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }
}

/// Integers and one long loop over memory.
pub fn hash(words: &[u64]) -> u64 {
    let mut hash: u64 = MIX;
    let mut i = 0;
    while i < words.len() {
        hash = (hash ^ words[i]).wrapping_mul(MIX).rotate_left(29);
        i += 1;
    }
    hash
}

/// Additions, multiplications and branches with no memory: the steps from each number down to 1.
pub fn collatz(limit: u64) -> u64 {
    let mut total: u64 = 0;
    let mut start: u64 = 1;
    while start < limit {
        let mut n = start;
        while n != 1 {
            n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
            total += 1;
        }
        start += 1;
    }
    total
}

/// Quicksort, with insertion sort for short ranges.
pub fn sort(items: &mut [u32]) {
    if items.len() > 1 {
        let last = items.len() - 1;
        sort_range(items, 0, last);
    }
}

fn swap(items: &mut [u32], i: usize, j: usize) {
    let kept = items[i];
    items[i] = items[j];
    items[j] = kept;
}

fn sort_range(items: &mut [u32], first: usize, last: usize) {
    let mut low = first;
    let mut high = last;
    while high - low > 16 {
        let middle = low + (high - low) / 2;
        if items[middle] < items[low] {
            swap(items, middle, low);
        }
        if items[high] < items[low] {
            swap(items, high, low);
        }
        if items[high] < items[middle] {
            swap(items, high, middle);
        }
        let pivot = items[middle];
        let mut i = low;
        let mut j = high;
        loop {
            while items[i] < pivot {
                i += 1;
            }
            while pivot < items[j] {
                j -= 1;
            }
            if i >= j {
                break;
            }
            swap(items, i, j);
            i += 1;
            j -= 1;
        }
        // The shorter side goes to a call, so the calls are never deep.
        if j - low < high - j {
            sort_range(items, low, j);
            low = j + 1;
        } else {
            sort_range(items, j + 1, high);
            high = j;
        }
    }
    let mut i = low + 1;
    while i <= high {
        let item = items[i];
        let mut j = i;
        while j > low && item < items[j - 1] {
            items[j] = items[j - 1];
            j -= 1;
        }
        items[j] = item;
        i += 1;
    }
}

/// A hash table with open addressing. Zero marks an empty slot, so no key is zero.
//@rattle #[derive(Drop)]
struct Table {
    keys: Vec<u64>,
    values: Vec<u64>,
    shift: u32,
}

impl Table {
    fn new(bits: u32) -> Table {
        let size = 1usize << bits;
        Table { keys: vec![0; size], values: vec![0; size], shift: 64 - bits }
    }

    /// Where `key` is, or the empty slot where it belongs.
    fn slot(&self, key: u64) -> usize {
        let mut slot = (key.wrapping_mul(MIX) >> self.shift) as usize;
        while self.keys[slot] != 0 && self.keys[slot] != key {
            slot += 1;
            if slot == self.keys.len() {
                slot = 0;
            }
        }
        slot
    }

    fn add(&mut self, key: u64, value: u64) {
        let slot = self.slot(key);
        self.keys[slot] = key;
        self.values[slot] = self.values[slot].wrapping_add(value);
    }

    fn get(&self, key: u64) -> u64 {
        self.values[self.slot(key)]
    }
}

/// Memory at random places: adds the keys to a table, then looks up each, and as many that aren't there.
pub fn table(keys: &[u64], bits: u32) -> u64 {
    let mut table = Table::new(bits);
    let mut i = 0;
    while i < keys.len() {
        table.add(keys[i] | 1, i as u64);
        i += 1;
    }
    let mut sum: u64 = 0;
    i = 0;
    while i < keys.len() {
        sum = sum.wrapping_add(table.get(keys[i] | 1)).wrapping_add(table.get((keys[i] | 1) ^ 2));
        i += 1;
    }
    sum
}

//@rattle #[derive(Drop)]
struct Node {
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

fn grow(depth: u32) -> Option<Box<Node>> {
    if depth == 0 {
        return None;
    }
    Some(Box::new(Node { left: grow(depth - 1), right: grow(depth - 1) }))
}

fn count(tree: &Option<Box<Node>>) -> u64 {
    match tree {
        Some(node) => count(&node.left) + count(&node.right) + 1,
        None => 0,
    }
}

/// Many small objects: builds a tree, counts its nodes and frees it, `rounds` times.
pub fn trees(depth: u32, rounds: u32) -> u64 {
    let mut total: u64 = 0;
    let mut round = 0;
    while round < rounds {
        let tree = grow(depth);
        total += count(&tree);
        round += 1;
    }
    total
}

/// Floating point: the product of two square matrices of whole numbers, which is exact.
pub fn multiply(a: &[f64], b: &[f64], size: usize) -> Vec<f64> {
    let mut out: Vec<f64> = vec![0.0; size * size];
    let mut i = 0;
    while i < size {
        let mut k = 0;
        while k < size {
            let factor = a[i * size + k];
            let row = &b[k * size..k * size + size];
            let to = &mut out[i * size..i * size + size];
            let mut j = 0;
            while j < size {
                to[j] += factor * row[j];
                j += 1;
            }
            k += 1;
        }
        i += 1;
    }
    out
}
