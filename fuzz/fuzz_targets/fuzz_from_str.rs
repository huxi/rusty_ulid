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
use rusty_ulid::{DecodingError, Ulid, crockford};

// Keep the oracle independent of the byte table and the two-word parser.
fn reference_parse(input: &str) -> Result<u128, DecodingError> {
    if input.len() != 26 {
        return Err(DecodingError::InvalidLength);
    }

    let mut value = 0_u128;
    for (i, ch) in input.chars().enumerate() {
        let digit = match ch.to_ascii_uppercase() {
            'O' => 0,
            'I' | 'L' => 1,
            c @ '0'..='9' => c as u8 - b'0',
            c @ 'A'..='H' => c as u8 - b'A' + 10,
            c @ 'J'..='K' => c as u8 - b'J' + 18,
            c @ 'M'..='N' => c as u8 - b'M' + 20,
            c @ 'P'..='T' => c as u8 - b'P' + 22,
            c @ 'V'..='Z' => c as u8 - b'V' + 27,
            _ => return Err(DecodingError::InvalidChar(ch)),
        };
        if i == 0 && digit > 7 {
            return Err(DecodingError::DataTypeOverflow);
        }
        value = value * 32 + u128::from(digit);
    }
    Ok(value)
}

fuzz_target!(|data: &[u8]| {
    let Ok(input) = std::str::from_utf8(data) else {
        return;
    };
    let expected = reference_parse(input);
    let parsed = Ulid::parse(input);
    assert_eq!(parsed.map(Ulid::to_u128), expected);
    assert_eq!(input.parse::<Ulid>(), parsed);
    assert_eq!(crockford::parse_crockford_u128(input), expected);
    assert_eq!(
        crockford::parse_crockford_u64_tuple(input),
        expected.map(|value| ((value >> 64) as u64, value as u64))
    );

    if let Ok(ulid) = parsed {
        let ascii = ulid.to_ascii();
        assert!(matches!(ascii[0], b'0'..=b'7'));
        assert!(
            ascii
                .iter()
                .all(|c| b"0123456789ABCDEFGHJKMNPQRSTVWXYZ".contains(c))
        );
        let text = std::str::from_utf8(&ascii).unwrap();
        assert_eq!(ulid.to_string(), text);
        assert_eq!(format!("{ulid}"), text);
        assert_eq!(reference_parse(text), expected);
        assert_eq!(Ulid::parse(text), parsed);
    }
});
