//! Raw pointer ranges may describe addresses from unrelated allocations.

#![forbid(unsafe_code)]

use bitvec::{
	mem,
	order::Lsb0,
	ptr::{
		BitPtr,
		BitPtrRange,
		Const,
	},
	store::BitStore,
};

fn check_slice<T: BitStore>(data: &[T]) {
	let base = BitPtr::<Const, T, Lsb0>::from_slice(data);
	let width = mem::bits_of::<T::Mem>();
	for (start, end) in [
		(0, 0),
		(0, width),
		(3, width + 2),
		(width - 1, width + 1),
		(width + 1, 2 * width + 3),
	] {
		let range = BitPtrRange::from_range(
			base.wrapping_add(start) .. base.wrapping_add(end),
		);
		assert_eq!(range.len(), end - start);
		assert_eq!(range.size_hint(), (end - start, Some(end - start)));
		assert_eq!(range.clone().count(), end - start);
		for (offset, ptr) in range.clone().enumerate() {
			assert_eq!(ptr, base.wrapping_add(start + offset));
		}
		for (offset, ptr) in range.clone().rev().enumerate() {
			assert_eq!(ptr, base.wrapping_add(end - 1 - offset));
		}
		for skip in [0, 1, end - start, usize::MAX] {
			let expected =
				(skip < end - start).then(|| base.wrapping_add(start + skip));
			assert_eq!(range.clone().nth(skip), expected);
			let expected =
				(skip < end - start).then(|| base.wrapping_add(end - 1 - skip));
			assert_eq!(range.clone().nth_back(skip), expected);
		}
	}
}

#[test]
fn same_allocation_ranges() {
	check_slice(&[0u8; 3]);
	check_slice(&[0u16; 3]);
	check_slice(&[0u32; 3]);
	check_slice(&[0usize; 3]);
}

#[test]
fn separate_allocations() {
	let one = Box::new(0u8);
	let two = Box::new(0u8);
	let a = BitPtr::<Const, u8, Lsb0>::from_ref(&*one);
	let b = BitPtr::<Const, u8, Lsb0>::from_ref(&*two);
	let (start, end) = if a < b { (a, b) } else { (b, a) };
	let range = BitPtrRange::from_range(start .. end);
	let bits = ((end.pointer() as usize) - (start.pointer() as usize)) * 8;
	assert_eq!(range.len(), bits);
	assert_eq!(range.size_hint(), (bits, Some(bits)));
	assert_eq!(range.clone().count(), bits);
	assert_eq!(range.clone().next(), Some(start));
	assert_eq!(range.clone().next_back(), Some(end.wrapping_sub(1)));
	assert_eq!(range.clone().nth(8), Some(start.wrapping_add(8)));
	assert_eq!(range.clone().nth_back(8), Some(end.wrapping_sub(9)));
	// Returned pointers can lie outside either allocation. Do not dereference.
	assert_eq!(*one, 0);
	assert_eq!(*two, 0);
}

#[test]
fn equal_and_descending_ranges_are_empty() {
	let data = [0u8; 2];
	let base = BitPtr::<Const, u8, Lsb0>::from_slice(&data);
	for (start, end) in [(0, 0), (7, 2), (10, 3)] {
		let mut range = BitPtrRange::EMPTY;
		// Public fields can change the endpoints after construction.
		range.start = base.wrapping_add(start);
		range.end = base.wrapping_add(end);
		assert!(range.is_empty());
		assert_eq!(range.len(), 0);
		assert_eq!(range.size_hint(), (0, Some(0)));
		assert_eq!(range.clone().count(), 0);
		assert_eq!(range.clone().last(), None);
		assert_eq!(range.clone().next(), None);
		assert_eq!(range.clone().next_back(), None);
		assert_eq!(range.clone().nth(0), None);
		assert_eq!(range.clone().nth_back(0), None);
	}
}

fn wide_range(head: usize) -> BitPtrRange<Const, u8, Lsb0> {
	let start = BitPtr::<Const, u8, Lsb0>::DANGLING.wrapping_add(head);
	let end = BitPtr::try_from((1 + (1usize << (usize::BITS - 3))) as *const u8)
		.unwrap();
	// These are only numerical pointer values. Never dereference them.
	BitPtrRange::from_range(start .. end)
}

#[test]
fn representable_distance_borrows_before_multiplying() {
	let range = wide_range(1);
	assert_eq!(range.len(), usize::MAX);
	assert_eq!(range.clone().count(), usize::MAX);
	let mut forward = range.clone();
	assert_eq!(forward.nth(usize::MAX - 1), Some(range.end.wrapping_sub(1)),);
	assert!(forward.is_empty());
	let mut backward = range.clone();
	assert_eq!(backward.nth_back(usize::MAX - 1), Some(range.start));
	assert!(backward.is_empty());
	assert_eq!(wide_range(7).len(), usize::MAX - 6);
}

#[test]
fn unrepresentable_distance_panics_before_iteration() {
	use std::panic::catch_unwind;

	let range = wide_range(0);
	assert!(catch_unwind(|| range.len()).is_err());
	assert!(catch_unwind(|| range.size_hint()).is_err());
	assert!(catch_unwind(|| range.clone().count()).is_err());
	assert!(catch_unwind(|| range.clone().next()).is_err());
	assert!(catch_unwind(|| range.clone().next_back()).is_err());
	assert!(catch_unwind(|| range.clone().nth(0)).is_err());
	assert!(catch_unwind(|| range.clone().nth_back(0)).is_err());
}
