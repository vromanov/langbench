//! The tests that one would usually write for a sort: the edge cases, and random lists against the library's sort.

use kernels::{Numbers, sort};

fn check(mut items: Vec<u32>) {
    let mut expected = items.clone();
    expected.sort();
    sort(&mut items);
    assert!(items == expected, "a list of {} items is not sorted", expected.len());
}

#[test]
fn short_lists() {
    check(vec![]);
    check(vec![7]);
    check(vec![1, 2]);
    check(vec![2, 1]);
    check(vec![3, 1, 2]);
}

#[test]
fn ordered_reversed_and_equal() {
    check((0..1000).collect());
    check((0..1000).rev().collect());
    check(vec![5; 1000]);
}

#[test]
fn smallest_and_largest_numbers() {
    check(vec![u32::MAX, 0, u32::MAX, 1, 0]);
}

#[test]
fn random_lists() {
    let mut numbers = Numbers::new();
    for _ in 0..200 {
        let length = numbers.next() % 1000;
        check((0..length).map(|_| (numbers.next() >> 32) as u32).collect());
    }
}

#[test]
fn random_lists_with_many_repeats() {
    let mut numbers = Numbers::new();
    for _ in 0..200 {
        let length = numbers.next() % 1000;
        check((0..length).map(|_| (numbers.next() % 10) as u32).collect());
    }
}
