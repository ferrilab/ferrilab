//! Supported macro storage keeps its original mutation capabilities.

#![forbid(unsafe_code)]

use core::cell::Cell;

use bitvec::{
	bits,
	order::Lsb0,
};

#[test]
fn immutable_static_storage() {
	let repeated = bits![static u8, Lsb0; 1; 8];
	assert_eq!(repeated.len(), 8);
	assert!(repeated.all());
	let sequence = bits![static u8, Lsb0; 0, 1];
	assert!(!sequence[0]);
	assert!(sequence[1]);
}

#[test]
fn local_cell_storage() {
	let repeated = bits![Cell<u8>, Lsb0; 0; 8];
	repeated.set_aliased(0, true);
	assert!(repeated[0]);
	let sequence = bits![Cell<u8>, Lsb0; 0, 1];
	sequence.set_aliased(0, true);
	assert!(sequence[0]);
	assert!(sequence[1]);
}

#[cfg(target_has_atomic = "8")]
#[test]
fn mutable_atomic_static_storage() {
	use core::sync::atomic::AtomicU8;
	let repeated = bits![static AtomicU8, Lsb0; 0; 8];
	repeated.set_aliased(0, true);
	assert!(repeated[0]);
	let sequence = bits![static AtomicU8, Lsb0; 0, 1];
	sequence.set_aliased(0, true);
	assert!(sequence[0]);
	assert!(sequence[1]);
}
