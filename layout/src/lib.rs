//! Cuts a window into one rectangle for each size. The Rattle twin of this file has the same bodies, and contracts.

#[derive(Clone, Copy)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// The part of `length` that `part` out of `part + rest` gets.
#[inline(always)] // It has two callers, and without this the layout is 7% slower.
fn share(length: u32, part: u128, rest: u128) -> u32 {
    let total = part + rest;
    if total == 0 {
        return length / 2;
    }
    if total < 1 << 96 {
        return (length as u128 * part / total) as u32;
    }
    // The product would not fit in 128 bits, and the lowest 32 bits of such a total change nothing that one can see.
    (length as u128 * (part >> 32) / (total >> 32)) as u32
}

/// Where a range is cut, and how many sums the search for it looked at.
#[derive(Clone, Copy)]
struct Cut {
    at: usize,
    #[allow(dead_code)] // Only the proof of the Rattle twin reads it.
    looks: usize,
}

/// Where to cut the items from `low` to `high`, so that both sides weigh about the same and neither is empty.
/// It looks at a sum about log2 of the number of items times.
#[inline(always)] // It has two callers, and without this the layout is 7% slower.
fn cut(sums: &[u128], low: usize, high: usize) -> Cut {
    let weight = sums[high] - sums[low];
    if weight == 0 {
        return Cut { at: low + (high - low) / 2, looks: 0 };
    }
    // Rounded up, so that sizes of 0 before a single 1 do not split off one at a time.
    let goal = sums[low] + (weight - weight / 2);
    let mut first = low + 1;
    let mut last = high - 1;
    let mut looks = 0;
    while first < last {
        let middle = first + (last - first) / 2;
        looks += 1;
        if sums[middle] < goal {
            first = middle + 1;
        } else {
            last = middle;
        }
    }
    Cut { at: first, looks }
}

/// The second half of a cut, which waits until the first one is done. It begins where that one ends.
#[derive(Clone, Copy)]
struct Waiting {
    high: usize,
    area: Rect,
}

/// So many halves wait at most, for up to 2^64 sizes of up to 2^64 - 1.
/// A list of so many takes 7,752 bytes of the stack, however deep the tree of cuts is.
const MOST_WAITING: usize = 323;

/// Writes the rectangles of the items from `start` to `end`, which cut `window` up, into the same places of `out`.
/// It goes into the first half of each cut, and the second one waits in `waiting`.
fn place_with(sums: &[u128], start: usize, end: usize, window: Rect, out: &mut [Rect], waiting: &mut [Waiting]) {
    let mut top = 0;
    let mut low = start;
    let mut high = end;
    let mut area = window;
    while high < end || high - low > 1 {
        if high - low > 1 {
            let middle = cut(sums, low, high).at;
            let part = sums[middle] - sums[low];
            let rest = sums[high] - sums[middle];
            if area.width >= area.height {
                let width = share(area.width, part, rest);
                let right = Rect { x: area.x + width, y: area.y, width: area.width - width, height: area.height };
                waiting[top] = Waiting { high, area: right };
                area = Rect { x: area.x, y: area.y, width, height: area.height };
            } else {
                let height = share(area.height, part, rest);
                let bottom = Rect { x: area.x, y: area.y + height, width: area.width, height: area.height - height };
                waiting[top] = Waiting { high, area: bottom };
                area = Rect { x: area.x, y: area.y, width: area.width, height };
            }
            top += 1;
            high = middle;
        } else {
            out[low] = area;
            low = high;
            top -= 1;
            high = waiting[top].high;
            area = waiting[top].area;
        }
    }
    out[low] = area;
}

/// Writes the rectangles of the items from `low` to `high`, which cut `area` up, into the same places of `out`.
fn place(sums: &[u128], low: usize, high: usize, area: Rect, out: &mut [Rect]) {
    // Most layouts are small, and clearing the longest list would take longer than such a layout.
    let none = Waiting { high: 0, area };
    if high - low <= 16 {
        place_with(sums, low, high, area, out, &mut [none; 16]);
    } else if high - low <= 64 {
        place_with(sums, low, high, area, out, &mut [none; 64]);
    } else {
        place_with(sums, low, high, area, out, &mut [none; MOST_WAITING]);
    }
}

/// Does what `tile_into` does, and promises more: how the window is cut, and that `sums` is ready for `find_down`.
pub fn tile_with_sums(sizes: &[u64], width: u32, height: u32, sums: &mut [u128], out: &mut [Rect]) {
    if sizes.len() == 0 {
        return;
    }
    let mut sum: u128 = 0;
    sums[0] = sum;
    let mut i = 0;
    while i < sizes.len() {
        sum += sizes[i] as u128;
        i += 1;
        sums[i] = sum;
    }
    place(&sums[..sizes.len() + 1], 0, sizes.len(), Rect { x: 0, y: 0, width, height }, out);
}

/// Cuts a window of `width` by `height` into one rectangle for each size, in the same order, and takes no memory.
/// `sums` has room for one more item than `sizes`, and `out` for as many as `sizes`.
/// The rectangles are the first items of `out`. Whatever comes after the needed room of a buffer stays as it was.
pub fn tile_into(sizes: &[u64], width: u32, height: u32, sums: &mut [u128], out: &mut [Rect]) {
    tile_with_sums(sizes, width, height, sums, out);
}

/// Cuts a window of `width` by `height` into one rectangle for each size, in the same order.
pub fn tile(sizes: &[u64], width: u32, height: u32) -> Vec<Rect> {
    let mut sums = vec![0u128; sizes.len() + 1];
    let mut out = vec![Rect { x: 0, y: 0, width: 0, height: 0 }; sizes.len()];
    tile_into(sizes, width, height, &mut sums, &mut out);
    out
}

/// The first rectangle that has the point (x, y).
pub fn find(rects: &[Rect], x: u32, y: u32) -> Option<usize> {
    let mut i = 0;
    while i < rects.len() {
        let rect = rects[i];
        if rect.x <= x && x - rect.x < rect.width && rect.y <= y && y - rect.y < rect.height {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// The item that a search went down to, and how many cuts it passed.
#[derive(Clone, Copy)]
struct Found {
    item: usize,
    #[allow(dead_code)] // Only the proof of the Rattle twin reads it.
    cuts: usize,
}

/// Goes down to the item whose part of `window` has the point (x, y), by the cuts that `place` makes.
fn descend(sums: &[u128], window: Rect, x: u32, y: u32) -> Found {
    let mut low = 0;
    let mut high = sums.len() - 1;
    let mut area = window;
    let mut cuts = 0;
    while high - low > 1 {
        let middle = cut(sums, low, high).at;
        let part = sums[middle] - sums[low];
        let rest = sums[high] - sums[middle];
        cuts += 1;
        if area.width >= area.height {
            let width = share(area.width, part, rest);
            if x - area.x < width {
                high = middle;
                area = Rect { x: area.x, y: area.y, width, height: area.height };
            } else {
                low = middle;
                area = Rect { x: area.x + width, y: area.y, width: area.width - width, height: area.height };
            }
        } else {
            let height = share(area.height, part, rest);
            if y - area.y < height {
                high = middle;
                area = Rect { x: area.x, y: area.y, width: area.width, height };
            } else {
                low = middle;
                area = Rect { x: area.x, y: area.y + height, width: area.width, height: area.height - height };
            }
        }
    }
    Found { item: low, cuts }
}

/// The item under the point (x, y) of a window that `tile_with_sums` cut up for `count` sizes, which left these `sums`.
/// It is the item that `find` gives, and it needs no rectangles.
/// Its steps: the number of cuts above the item, which is under `count`, and at most `1 + log2 count + 2 * log2 (2 * sum + 1)`.
pub fn find_down(sums: &[u128], count: usize, width: u32, height: u32, x: u32, y: u32) -> Option<usize> {
    if count == 0 || x >= width || y >= height {
        return None;
    }
    Some(descend(&sums[..count + 1], Rect { x: 0, y: 0, width, height }, x, y).item)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn depth(sums: &[u128], low: usize, high: usize) -> u32 {
        if high - low == 1 {
            return 0;
        }
        let middle = cut(sums, low, high).at;
        1 + depth(sums, low, middle).max(depth(sums, middle, high))
    }

    /// The sharper bound that the proof of the Rattle twin goes through. The one that it promises allows depth 7 here.
    fn measure(weight: u128, front: u128, gaps: u128) -> u128 {
        match (weight, front) {
            (0, _) => gaps,
            (_, 0) => 2 * gaps,
            _ => 4 * gaps * weight * front,
        }
    }

    #[test]
    fn no_short_list_is_cut_deeply() {
        for count in 1..=8 {
            for code in 0..4usize.pow(count as u32) {
                let mut sums = vec![0u128];
                for i in 0..count {
                    sums.push(sums[i] + (code >> (2 * i) & 3) as u128);
                }
                let (weight, items) = (sums[count], count as u128);
                let deep = 1u128 << depth(&sums, 0, count);
                assert!(deep <= 2 * measure(weight, sums[count - 1], items - 1) + 1, "depth of {sums:?}");
                assert!(deep <= 2 * items * (2 * weight + 1).pow(2), "promised depth of {sums:?}");
            }
        }
    }
}
