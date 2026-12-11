//! Case changes for `gu`, `gU`, `g~` and visual `u`, `U`, `~`.

/// Change the case of `s`: to lower case, to upper case, or (with both
/// flags false) swap the case of each char. A char whose case change has
/// more than one char (for example `ß` to `SS`) stays the same, so the
/// length in chars does not change.
pub fn change_case(s: &str, lower: bool, upper: bool) -> String {
    s.chars()
        .map(|c| {
            let to_upper = upper || (!lower && c.is_lowercase());
            let mut changed = if to_upper {
                c.to_uppercase().collect::<Vec<_>>()
            } else {
                c.to_lowercase().collect()
            };
            if changed.len() == 1 {
                changed.pop().unwrap_or(c)
            } else {
                c
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lower_upper_toggle() {
        assert_eq!(change_case("aBc É", true, false), "abc é");
        assert_eq!(change_case("aBc é", false, true), "ABC É");
        assert_eq!(change_case("aBc", false, false), "AbC");
        assert_eq!(change_case("ß", false, true), "ß");
    }
}
