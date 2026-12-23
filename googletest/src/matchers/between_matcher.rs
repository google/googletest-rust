// Copyright 2026 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use super::{
    ge_matcher::{ge, GeMatcher},
    le_matcher::{le, LeMatcher},
    ConjunctionMatcher,
};
use crate::matcher::MatcherBase;

/// Matches a value that is greater than or equal to `lower` and less than or
/// equal to `upper`.
///
/// The actual value must be comparable to each bound via [`PartialOrd`].
///
/// ```
/// use googletest::prelude::*;
/// use std::time::Duration;
///
/// let elapsed = Duration::from_millis(105);
/// assert_that!(
///     elapsed,
///     between(Duration::from_millis(90), Duration::from_millis(110))
/// );
/// ```
pub fn between<LowerT, UpperT>(
    lower: LowerT,
    upper: UpperT,
) -> ConjunctionMatcher<GeMatcher<LowerT>, LeMatcher<UpperT>> {
    ge(lower).and(le(upper))
}

#[cfg(test)]
mod tests {
    use crate::prelude::*;

    #[test]
    fn between_matches_interior_and_endpoints() -> Result<()> {
        verify_that!(10, between(10, 20))?;
        verify_that!(15, between(10, 20))?;
        verify_that!(20, between(10, 20))
    }

    #[test]
    fn between_rejects_values_outside_the_bounds() -> Result<()> {
        verify_that!(9, not(between(10, 20)))?;
        verify_that!(21, not(between(10, 20)))
    }

    #[test]
    fn between_accepts_references_and_equal_bounds() -> Result<()> {
        let value = 10;
        verify_that!(&value, between(10, 10))
    }
}
