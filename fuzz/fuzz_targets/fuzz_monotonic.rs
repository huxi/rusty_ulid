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
use rand::{RngExt, SeedableRng, rngs::SmallRng};
use rusty_ulid::Ulid;
use std::cell::Cell;

const MAX_TIMESTAMP: u64 = (1 << 48) - 1;
const RANDOM_MASK: u128 = (1 << 80) - 1;

fn check(previous: Option<Ulid>, timestamp: u64, rng: &SmallRng, processed: Ulid) {
    let same_time = previous.filter(|id| id.timestamp() == timestamp);
    let mut expected_rng = rng.clone();
    let (expected, unprocessed) = if let Some(id) = same_time {
        let next = id.wrapping_increment();
        (next, next)
    } else {
        let high = expected_rng.random::<u16>();
        let low = expected_rng.random::<u64>();
        let value = (u128::from(timestamp) << 80) | (u128::from(high) << 64) | u128::from(low);
        (Ulid::from_u128(value & !(1 << 79)), Ulid::from_u128(value))
    };

    // Each variant starts from the same state. Even a discarded RNG draw
    // on the increment path must be observable.
    if let Some(id) = previous {
        let mut actual_rng = rng.clone();
        assert_eq!(
            Ulid::increment_or_generate_from_timestamp_with_rng(id, timestamp, &mut actual_rng),
            expected
        );
        assert_eq!(actual_rng, expected_rng);
        let mut actual_rng = rng.clone();
        assert_eq!(
            Ulid::next_strictly_monotonic_from_timestamp_with_rng(id, timestamp, &mut actual_rng),
            (expected > id).then_some(expected)
        );
        assert_eq!(actual_rng, expected_rng);
    }

    // None preserves all 80 random bits. A callback may change even the
    // timestamp, so the strict comparison must use its result.
    let calls = Cell::new(0);
    let process = |candidate| {
        assert_eq!(candidate, unprocessed);
        calls.set(calls.get() + 1);
        processed
    };
    for callback in [None, Some(&process as &dyn Fn(Ulid) -> Ulid)] {
        let run_callback = same_time.is_none() && callback.is_some();
        let candidate = if run_callback { processed } else { unprocessed };
        let mut actual_rng = rng.clone();
        assert_eq!(
            Ulid::increment_or_generate_from_timestamp_with_rng_and_postprocessor(
                previous,
                timestamp,
                &mut actual_rng,
                callback,
            ),
            candidate
        );
        assert_eq!(actual_rng, expected_rng);
        assert_eq!(calls.replace(0), u8::from(run_callback));

        let mut actual_rng = rng.clone();
        assert_eq!(
            Ulid::next_strictly_monotonic_from_timestamp_with_rng_and_postprocessor(
                previous,
                timestamp,
                &mut actual_rng,
                callback,
            ),
            previous
                .is_none_or(|id| candidate > id)
                .then_some(candidate)
        );
        assert_eq!(actual_rng, expected_rng);
        assert_eq!(calls.replace(0), u8::from(run_callback));
    }
}

fuzz_target!(|data: (u128, u64, u128)| {
    let (value, seed, output) = data;
    let previous = Ulid::from_u128(value);
    let timestamp = previous.timestamp();
    let rng = SmallRng::seed_from_u64(seed);
    let processed = Ulid::from_u128(output);

    let last = Ulid::from_u128(value | RANDOM_MASK);
    check(None, timestamp, &rng, processed);
    check(Some(previous), timestamp, &rng, processed);
    check(Some(last), timestamp, &rng, processed);
    if timestamp > 0 {
        check(Some(previous), timestamp - 1, &rng, processed);
    }
    if timestamp < MAX_TIMESTAMP {
        check(Some(previous), timestamp + 1, &rng, processed);
    }
});
