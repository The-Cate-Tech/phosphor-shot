// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes the drawn face of the self-test, for the store pictures.
fn main() {
    phosphor_shot::selftest::drawn_face().unwrap().save(std::env::args().nth(1).unwrap()).unwrap();
}
