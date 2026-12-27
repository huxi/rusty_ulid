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

const RANDOM_MASK: u128 = (1 << 80) - 1;

fuzz_target!(|value: u128| {
    // Also force a carry into the high word and a full 80-bit overflow.
    for input in [value, value | u128::from(u64::MAX), value | RANDOM_MASK] {
        let random = input & RANDOM_MASK;
        let timestamp = input & !RANDOM_MASK;
        let next = timestamp | ((random + 1) & RANDOM_MASK);
        let ulid = Ulid::from_u128(input);
        let wrapped = ulid.wrapping_increment();
        assert_eq!(wrapped.to_u128(), next);
        assert_eq!(wrapped.timestamp(), ulid.timestamp());
        assert_eq!(
            ulid.checked_increment().map(Ulid::to_u128),
            (random != RANDOM_MASK).then_some(next)
        );
    }
});
