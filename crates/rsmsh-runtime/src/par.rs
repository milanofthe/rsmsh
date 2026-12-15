//! Ordered batches of independent geometry operations. The cost of an item
//! depends on the geometry. Without a cost estimate we use the full share
//! lent by the caller. A call outside a pool runs on the calling thread.

use rspool::Work;

pub fn work() -> Work<'static> {
    Work::ns(f64::INFINITY)
}

pub fn count<R: Send>(n: usize, f: impl Fn(usize) -> R + Sync) -> Vec<R> {
    rspool::map(n, work(), f)
}

pub fn over<T: Sync, R: Send>(items: &[T], f: impl Fn(usize, &T) -> R + Sync) -> Vec<R> {
    count(items.len(), |i| f(i, &items[i]))
}

pub fn owned<T: Send, R: Send>(items: Vec<T>, f: impl Fn(T) -> R + Sync) -> Vec<R> {
    rspool::map_owned(items, work(), f)
}
