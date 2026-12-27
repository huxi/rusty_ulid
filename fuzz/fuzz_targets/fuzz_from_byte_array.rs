/*
 * The MIT License (MIT)
 * Copyright (c) 2019-2026 Joern Huxhorn
 *
 * Permission is hereby granted, free of charge, to any person obtaining a copy
 * of this software and associated documentation files (the “Software”), to deal
 * in the Software without restriction, including without limitation the rights
 * to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 * copies of the Software, and to permit persons to whom the Software is
 * furnished to do so, subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included in
 * all copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
 * OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
 * THE SOFTWARE.
 */

/*
 * Copyright 2019-2026 Joern Huxhorn
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     https://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

#![no_main]
use libfuzzer_sys::fuzz_target;
use rusty_ulid::{Ulid, crockford};

// Read five bits at a time from the least significant end, independently
// of the production encoder's split into two u64 halves.
fn reference_encode(mut value: u128) -> [u8; 26] {
    let mut digits = [0; 26];
    for digit in digits.iter_mut().rev() {
        *digit = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ"[(value & 31) as usize];
        value >>= 5;
    }
    digits
}

fuzz_target!(|data: [u8; 16]| {
    let value = u128::from_be_bytes(data);
    let halves = ((value >> 64) as u64, value as u64);
    let ulid = Ulid::from_bytes(data);
    assert_eq!(ulid.to_bytes(), data);
    assert_eq!(ulid.to_u128(), value);
    assert_eq!(ulid.timestamp(), (value >> 80) as u64);
    assert_eq!(Ulid::from_u128(value), ulid);
    assert_eq!(Ulid::from(data), ulid);
    assert_eq!(Ulid::from(halves), ulid);
    assert_eq!(<(u64, u64)>::from(ulid), halves);

    let ascii = reference_encode(value);
    let text = std::str::from_utf8(&ascii).unwrap();
    assert_eq!(ulid.to_ascii(), ascii);
    assert_eq!(crockford::encode_crockford_u128(value), ascii);
    assert_eq!(crockford::encode_crockford_u64_tuple(halves), ascii);
    assert_eq!(ulid.to_string(), text);
    assert_eq!(format!("{ulid}"), text);
    assert_eq!(Ulid::parse(text), Ok(ulid));
});
