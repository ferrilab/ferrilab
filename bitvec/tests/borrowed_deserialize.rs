//! Borrowed bit-slices must fit the data supplied by the deserializer.

#![cfg(feature = "serde")]
#![forbid(unsafe_code)]

use bitvec::{
	order::Lsb0,
	slice::BitSlice,
};

fn wire(head: u8, bits: u64, data: &[u8]) -> Vec<u8> {
	// Produce the wire fields directly so malformed inputs do not require an
	// invalid BitSlice to be constructed by the test.
	bincode::serialize(&(
		core::any::type_name::<Lsb0>(),
		(8u8, head),
		bits,
		data,
	))
	.unwrap()
}

#[test]
fn borrowed_length_cannot_exceed_backing_data() {
	for (head, bits, data) in [
		(0, 1024, &[0u8][..]),
		(0, 9, &[0u8][..]),
		(7, 2, &[0u8][..]),
		(1, 0, &[][..]),
		(0, 1, &[][..]),
		(7, u64::MAX, &[0u8][..]),
	] {
		let input = wire(head, bits, data);
		assert!(bincode::deserialize::<&BitSlice<u8, Lsb0>>(&input).is_err());
	}
}

#[test]
fn borrowed_valid_empty_and_partial_regions() {
	for (head, bits, data) in [
		(0, 0, &[][..]),
		(0, 0, &[0xA5u8][..]),
		(0, 8, &[0xA5u8][..]),
		(3, 5, &[0xA5u8][..]),
		(7, 1, &[0xA5u8][..]),
		(7, 9, &[0xA5u8, 0x5A][..]),
	] {
		let input = wire(head, bits, data);
		let output: &BitSlice<u8, Lsb0> = bincode::deserialize(&input).unwrap();
		assert_eq!(output.len(), bits as usize);
	}
}

#[test]
fn borrowed_small_regions_match_the_backing_length() {
	for len in 0 ..= 3 {
		let data = [0xA5u8; 3];
		for head in 0 .. 8 {
			for bits in 0 ..= 32 {
				let input = wire(head, bits, &data[.. len]);
				let output = bincode::deserialize::<&BitSlice<u8, Lsb0>>(&input);
				assert_eq!(
					output.is_ok(),
					head as usize + bits as usize <= len * 8
				);
			}
		}
	}
}
