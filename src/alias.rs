use crate::stage2;

/// The lookup key of an alias name: lowercased when every char is ASCII
/// alphanumeric, `_` or `-`; `None` when the name is empty or has another char.
pub fn key(name: &str) -> Option<String> {
    if name.is_empty()
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return None;
    }
    Some(name.to_ascii_lowercase())
}

/// The known name at distance exactly 1 from `key` (optimal string alignment
/// on lowercased chars); on several, the one with the smallest key.
pub fn suggestion<'a>(key: &str, names: &'a [String]) -> Option<&'a str> {
    let query: Vec<char> = key.chars().collect();
    let mut best: Option<(&'a str, String)> = None;
    for name in names {
        let lower = name.to_ascii_lowercase();
        let candidate: Vec<char> = lower.chars().collect();
        if stage2::optimal_string_alignment(&query, &candidate) != 1 {
            continue;
        }
        if best
            .as_ref()
            .is_none_or(|(_, best_lower)| lower < *best_lower)
        {
            best = Some((name.as_str(), lower));
        }
    }
    best.map(|(name, _)| name)
}

/// Pad every column but the last to its widest cell (in `char`s) plus a
/// three-space gap and return the aligned lines, last column unpadded.
pub fn align_columns(rows: &[[&str; 3]]) -> Vec<String> {
    let mut widths = [0usize; 2];
    for row in rows {
        for (col, width) in widths.iter_mut().enumerate() {
            *width = (*width).max(row[col].chars().count());
        }
    }
    rows.iter()
        .map(|row| {
            let mut line = String::new();
            for (cell, width) in row.iter().zip(widths.iter()) {
                line.push_str(cell);
                line.push_str(&" ".repeat(width - cell.chars().count() + 3));
            }
            line.push_str(row[2]);
            line
        })
        .collect()
}

/// The mark digit `1`-`9` that `name` denotes, if it is one.
pub fn mark_digit(name: &str) -> Option<u8> {
    let mut chars = name.chars();
    let digit = chars.next()?;
    if chars.next().is_some() || !matches!(digit, '1'..='9') {
        return None;
    }
    Some(digit as u8 - b'0')
}

/// The marks a `furet mark delete` spec covers: one digit or an ascending
/// range `a-b`, both ends `1`-`9`.
pub fn mark_range(spec: &str) -> Option<std::ops::RangeInclusive<u8>> {
    let (start, end) = match spec.split_once('-') {
        None => (spec, spec),
        Some(("", _)) | Some((_, "")) => return None,
        Some((start, end)) => (start, end),
    };
    let start = mark_digit(start)?;
    let end = mark_digit(end)?;
    (start <= end).then_some(start..=end)
}

/// One mark as cycling sees it: its digit, whether it points to the
/// current directory, and whether its directory still exists.
pub struct MarkSlot {
    pub digit: u8,
    pub here: bool,
    pub present: bool,
}

/// The mark `furet mark next` (`forward`) or `prev` lands on, plus the
/// missing marks skipped on the way, in visiting order.
pub fn cycle(slots: &[MarkSlot], forward: bool) -> (Option<u8>, Vec<u8>) {
    let mut sorted: Vec<&MarkSlot> = slots.iter().collect();
    sorted.sort_by_key(|slot| slot.digit);
    let current = sorted.iter().find(|slot| slot.here).map(|slot| slot.digit);
    let mut order: Vec<&MarkSlot> = Vec::new();
    match current {
        Some(c) if forward => {
            order.extend(sorted.iter().copied().filter(|slot| slot.digit > c));
            order.extend(sorted.iter().copied().filter(|slot| slot.digit < c));
        }
        Some(c) => {
            order.extend(sorted.iter().copied().filter(|slot| slot.digit < c).rev());
            order.extend(sorted.iter().copied().filter(|slot| slot.digit > c).rev());
        }
        None if forward => order.extend(sorted.iter().copied()),
        None => order.extend(sorted.iter().copied().rev()),
    }
    let mut skipped = Vec::new();
    for slot in order {
        if slot.here {
            continue;
        }
        if !slot.present {
            skipped.push(slot.digit);
            continue;
        }
        return (Some(slot.digit), skipped);
    }
    (None, skipped)
}

#[cfg(test)]
mod tests {
    use super::{MarkSlot, align_columns, cycle, key, mark_digit, mark_range, suggestion};

    fn slot(digit: u8, here: bool, present: bool) -> MarkSlot {
        MarkSlot {
            digit,
            here,
            present,
        }
    }

    #[test]
    fn key_lowercases_valid_names_ignoring_case() {
        assert_eq!(key("ombi").as_deref(), Some("ombi"));
        assert_eq!(key("Ombi").as_deref(), Some("ombi"));
        assert_eq!(key("1").as_deref(), Some("1"));
        assert_eq!(key("a_b-C9").as_deref(), Some("a_b-c9"));
    }

    #[test]
    fn key_rejects_empty_names_and_any_other_character() {
        for name in ["", "!ombi", "=ombi", "om bi", "a/b", "a\\b", "a.b", "é"] {
            assert_eq!(key(name), None, "name '{name}' must be invalid");
        }
    }

    #[test]
    fn align_columns_returns_nothing_on_an_empty_table() {
        assert!(align_columns(&[]).is_empty());
    }

    #[test]
    fn align_columns_pads_a_single_row_with_three_space_gaps() {
        assert_eq!(align_columns(&[["a", "b", "c"]]), ["a   b   c"]);
    }

    #[test]
    fn align_columns_pads_to_the_widest_cell_of_each_column() {
        let rows = [
            ["ombi", r"C:\apps\ombi", "2026-10-02T09:14:31"],
            ["outils", r"C:\apps\ombi\outils", "2026-10-02T09:15:02"],
        ];
        assert_eq!(
            align_columns(&rows),
            [
                "ombi     C:\\apps\\ombi          2026-10-02T09:14:31",
                "outils   C:\\apps\\ombi\\outils   2026-10-02T09:15:02",
            ]
        );
    }

    #[test]
    fn align_columns_counts_widths_in_chars_not_bytes() {
        let rows = [["é", "x", "y"], ["ab", "x", "y"]];
        assert_eq!(align_columns(&rows), ["é    x   y", "ab   x   y"]);
    }

    #[test]
    fn align_columns_never_ends_a_line_with_whitespace() {
        let rows = [
            ["a", "short", "2026-10-02T09:14:31"],
            ["b", "a-much-longer-path", "2026-10-02T09:15:02"],
        ];
        for line in align_columns(&rows) {
            assert_eq!(line, line.trim_end(), "line '{line}' must not be padded");
        }
    }

    #[test]
    fn suggestion_hints_at_one_edit_names_ignoring_case() {
        let ombi = ["Ombi".to_owned()];
        assert_eq!(suggestion("mbi", &ombi), Some("Ombi"));
        assert_eq!(suggestion("obmi", &["ombi".to_owned()]), Some("ombi"));
    }

    #[test]
    fn suggestion_stays_silent_at_distance_two_or_beyond_an_empty_pool() {
        assert_eq!(suggestion("zzzz", &["ombi".to_owned()]), None);
        assert_eq!(suggestion("ab", &[]), None);
    }

    #[test]
    fn suggestion_breaks_a_tie_on_the_smallest_lowercase_name() {
        let names = ["xb".to_owned(), "ac".to_owned()];
        assert_eq!(suggestion("ab", &names), Some("ac"));
    }

    #[test]
    fn suggestion_breaks_an_exact_key_tie_on_the_first_name() {
        let names = ["Ombi".to_owned(), "ombi".to_owned()];
        assert_eq!(suggestion("mbi", &names), Some("Ombi"));
    }

    #[test]
    fn mark_digit_accepts_only_one_char_from_one_to_nine() {
        assert_eq!(mark_digit("1"), Some(1));
        assert_eq!(mark_digit("9"), Some(9));
        for name in ["0", "10", "a", ""] {
            assert_eq!(mark_digit(name), None, "name '{name}' is not a mark");
        }
    }

    #[test]
    fn mark_range_accepts_a_digit_and_an_ascending_range() {
        assert_eq!(mark_range("3"), Some(3..=3));
        assert_eq!(mark_range("2-4"), Some(2..=4));
        assert_eq!(mark_range("5-5"), Some(5..=5));
    }

    #[test]
    fn mark_range_rejects_every_invalid_spec() {
        for spec in ["0", "10", "4-2", "2-", "-2", "2-10", "a", "", "2 - 4"] {
            assert_eq!(mark_range(spec), None, "spec '{spec}' is not a mark range");
        }
    }

    #[test]
    fn cycle_moves_up_and_down_through_the_digits_skipping_holes() {
        let slots = [
            slot(1, false, true),
            slot(3, true, true),
            slot(7, false, true),
        ];
        assert_eq!(cycle(&slots, true), (Some(7), vec![]));
        assert_eq!(cycle(&slots, false), (Some(1), vec![]));
    }

    #[test]
    fn cycle_wraps_from_nine_to_one_and_back() {
        let top = [
            slot(1, false, true),
            slot(3, false, true),
            slot(7, true, true),
        ];
        assert_eq!(cycle(&top, true), (Some(1), vec![]));
        let bottom = [
            slot(1, true, true),
            slot(3, false, true),
            slot(7, false, true),
        ];
        assert_eq!(cycle(&bottom, false), (Some(7), vec![]));
    }

    #[test]
    fn cycle_from_an_unmarked_pool_starts_at_an_end() {
        let slots = [
            slot(1, false, true),
            slot(3, false, true),
            slot(7, false, true),
        ];
        assert_eq!(cycle(&slots, true), (Some(1), vec![]));
        assert_eq!(cycle(&slots, false), (Some(7), vec![]));
    }

    #[test]
    fn cycle_counts_several_here_marks_as_the_lowest_and_skips_them() {
        let slots = [
            slot(1, false, true),
            slot(2, true, true),
            slot(3, true, true),
            slot(5, false, true),
        ];
        assert_eq!(cycle(&slots, true), (Some(5), vec![]));
        assert_eq!(cycle(&slots, false), (Some(1), vec![]));
    }

    #[test]
    fn cycle_collects_the_missing_marks_skipped_on_the_way() {
        let slots = [
            slot(1, true, true),
            slot(3, false, false),
            slot(7, false, true),
        ];
        assert_eq!(cycle(&slots, true), (Some(7), vec![3]));
    }

    #[test]
    fn cycle_on_a_single_here_mark_finds_nothing() {
        let slots = [slot(4, true, true)];
        assert_eq!(cycle(&slots, true), (None, vec![]));
        assert_eq!(cycle(&slots, false), (None, vec![]));
    }

    #[test]
    fn cycle_reports_every_missing_mark_when_nothing_is_eligible() {
        let slots = [slot(1, true, true), slot(4, false, false)];
        assert_eq!(cycle(&slots, true), (None, vec![4]));
    }

    #[test]
    fn cycle_on_an_empty_pool_finds_nothing() {
        assert_eq!(cycle(&[], true), (None, vec![]));
        assert_eq!(cycle(&[], false), (None, vec![]));
    }

    #[test]
    fn cycle_ignores_the_input_order() {
        let ordered = [
            slot(1, true, true),
            slot(3, false, false),
            slot(7, false, true),
        ];
        let shuffled = [
            slot(7, false, true),
            slot(1, true, true),
            slot(3, false, false),
        ];
        assert_eq!(cycle(&ordered, true), cycle(&shuffled, true));
        assert_eq!(cycle(&ordered, false), cycle(&shuffled, false));
    }

    #[test]
    fn cycle_skips_a_duplicate_of_the_current_digit() {
        let slots = [
            slot(3, true, true),
            slot(3, false, true),
            slot(5, false, false),
        ];
        assert_eq!(cycle(&slots, true), (None, vec![5]));
        assert_eq!(cycle(&slots, false), (None, vec![5]));
    }
}
