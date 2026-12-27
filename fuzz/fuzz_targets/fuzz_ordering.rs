/*
 * The MIT License (MIT)
 * Copyright (c) 2026 Joern Huxhorn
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
 * Copyright 2026 Joern Huxhorn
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
use rusty_ulid::Ulid;

fn check_order(a: [u8; 16], b: [u8; 16]) {
    let expected = a.cmp(&b);
    let left = Ulid::from_bytes(a);
    let right = Ulid::from_bytes(b);
    assert_eq!(left.cmp(&right), expected);
    assert_eq!(left.to_u128().cmp(&right.to_u128()), expected);
    assert_eq!(left.to_ascii().cmp(&right.to_ascii()), expected);
    assert_eq!(left.to_string().cmp(&right.to_string()), expected);
}

fuzz_target!(|data: ([u8; 16], [u8; 16], u8)| {
    let (a, mut b, prefix) = data;
    check_order(a, b);

    // Force comparison past a shared prefix, including identical ULIDs.
    let len = 1 + usize::from(prefix % 16);
    b[..len].copy_from_slice(&a[..len]);
    check_order(a, b);
});
