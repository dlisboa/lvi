//! Fuzzy subsequence matcher with fzf-v1-style boundary bonuses and smartcase.
//!
//! Space-separated terms must all match. A term with any uppercase char is
//! case-sensitive; an all-lowercase term is case-insensitive.

/// Score `candidate` against `pattern`. Return `(score, matched_char_indices)`,
/// or `None` if any space-separated term is not a subsequence of `candidate`.
pub fn score(pattern: &str, candidate: &str) -> Option<(i32, Vec<usize>)> {
    let terms: Vec<&str> = pattern.split_whitespace().collect();
    if terms.is_empty() {
        return Some((0, Vec::new()));
    }
    let mut total = 0i32;
    let mut all_indices = Vec::new();
    for term in terms {
        let (s, idx) = score_term(term, candidate)?;
        total += s;
        all_indices.extend(idx);
    }
    all_indices.sort_unstable();
    all_indices.dedup();
    Some((total, all_indices))
}

/// Score a single whitespace-free term against `candidate`.
fn score_term(term: &str, candidate: &str) -> Option<(i32, Vec<usize>)> {
    if term.is_ascii() && candidate.is_ascii() {
        return score_ascii(term.as_bytes(), candidate.as_bytes());
    }
    let case_sensitive = term.chars().any(char::is_uppercase);
    let pat: Vec<char> = term.chars().collect();
    let cand: Vec<char> = candidate.chars().collect();
    score_slice(&pat, &cand, case_sensitive)
}

/// Fast path for ASCII strings (nearly all file paths and symbol names).
fn score_ascii(pat: &[u8], cand: &[u8]) -> Option<(i32, Vec<usize>)> {
    let case_sensitive = pat.iter().any(u8::is_ascii_uppercase);
    let (first, last) = ascii_window(pat, cand, case_sensitive)?;
    let window = &cand[first..=last];
    let pat_chars: Vec<char> = pat.iter().map(|&b| char::from(b)).collect();
    let cand_chars: Vec<char> = window.iter().map(|&b| char::from(b)).collect();
    let (mut s, mut idx) = dp_score(&pat_chars, &cand_chars, case_sensitive, first, cand)?;
    for i in &mut idx {
        *i += first;
    }
    s -= i32::try_from(cand.len() / 8).unwrap_or(0);
    Some((s, idx))
}

/// Quick O(N) subsequence check for ASCII bytes; returns `(first_hit, last_hit)`.
fn ascii_window(pat: &[u8], cand: &[u8], case_sensitive: bool) -> Option<(usize, usize)> {
    let eq = |a: u8, b: u8| {
        if case_sensitive {
            a == b
        } else {
            a.eq_ignore_ascii_case(&b)
        }
    };
    let mut pi = 0;
    let mut first = 0;
    for (ci, &cb) in cand.iter().enumerate() {
        if eq(pat[pi], cb) {
            if pi == 0 {
                first = ci;
            }
            pi += 1;
            if pi == pat.len() {
                let mut rpi = pat.len();
                for (rci, &rcb) in cand.iter().enumerate().rev() {
                    if eq(pat[rpi - 1], rcb) {
                        rpi -= 1;
                        if rpi == 0 {
                            return Some((first, cand.len() - 1));
                        }
                    }
                    if rci == first {
                        break;
                    }
                }
                return Some((first, ci));
            }
        }
    }
    None
}

/// General Unicode path.
fn score_slice(pat: &[char], cand: &[char], case_sensitive: bool) -> Option<(i32, Vec<usize>)> {
    let mut pi = 0;
    let mut first = 0;
    for (ci, &c) in cand.iter().enumerate() {
        if char_eq(pat[pi], c, case_sensitive) {
            if pi == 0 {
                first = ci;
            }
            pi += 1;
            if pi == pat.len() {
                break;
            }
        }
    }
    if pi < pat.len() {
        return None;
    }
    let window = &cand[first..];
    let (mut s, mut idx) = dp_score_chars(pat, window, case_sensitive, first, cand)?;
    for i in &mut idx {
        *i += first;
    }
    s -= i32::try_from(cand.len() / 8).unwrap_or(0);
    Some((s, idx))
}

/// DP matcher over an ASCII byte slice window.
fn dp_score(
    pat: &[char],
    window: &[char],
    case_sensitive: bool,
    offset: usize,
    full_bytes: &[u8],
) -> Option<(i32, Vec<usize>)> {
    let bonuses: Vec<i32> = (0..window.len())
        .map(|i| {
            let abs = offset + i;
            let prev = abs.checked_sub(1).map(|p| char::from(full_bytes[p]));
            position_bonus(prev, window[i])
        })
        .collect();
    run_dp(pat, window, case_sensitive, &bonuses)
}

/// DP matcher over a char slice window.
fn dp_score_chars(
    pat: &[char],
    window: &[char],
    case_sensitive: bool,
    offset: usize,
    full: &[char],
) -> Option<(i32, Vec<usize>)> {
    let bonuses: Vec<i32> = (0..window.len())
        .map(|i| {
            let abs = offset + i;
            let prev = abs.checked_sub(1).map(|p| full[p]);
            position_bonus(prev, window[i])
        })
        .collect();
    run_dp(pat, window, case_sensitive, &bonuses)
}

const NEG_INF: i32 = i32::MIN / 4;

/// Optimal subsequence alignment using boundary and consecutive bonuses.
fn run_dp(
    pat: &[char],
    window: &[char],
    case_sensitive: bool,
    bonuses: &[i32],
) -> Option<(i32, Vec<usize>)> {
    let (m, n) = (pat.len(), window.len());
    let mut score_row = vec![NEG_INF; n];
    let mut prev_pos = vec![vec![0usize; n]; m];
    for j in 0..n {
        if char_eq(pat[0], window[j], case_sensitive) {
            let exact = i32::from(pat[0] == window[j]);
            score_row[j] = 16 + bonuses[j] + exact - i32::try_from(j).unwrap_or(0);
        }
    }
    for i in 1..m {
        score_row = dp_step(
            pat[i],
            window,
            case_sensitive,
            bonuses,
            &score_row,
            &mut prev_pos[i],
        );
    }
    let (best_end, &best_score) = score_row.iter().enumerate().max_by_key(|&(_, s)| s)?;
    if best_score <= NEG_INF / 2 {
        return None;
    }
    Some((best_score, backtrack(&prev_pos, best_end)))
}

fn dp_step(
    target: char,
    window: &[char],
    case_sensitive: bool,
    bonuses: &[i32],
    prev_row: &[i32],
    prev_pos: &mut [usize],
) -> Vec<i32> {
    let mut next = vec![NEG_INF; window.len()];
    let mut best_prev = NEG_INF;
    let mut best_j = 0usize;
    for j in 0..window.len() {
        if j > 0 && prev_row[j - 1] > NEG_INF {
            let gap = prev_row[j - 1] - 3;
            if gap > best_prev {
                best_prev = gap;
                best_j = j - 1;
            }
        }
        if best_prev > NEG_INF {
            best_prev -= 1;
        }
        if !char_eq(target, window[j], case_sensitive) {
            continue;
        }
        let bonus = 16 + bonuses[j] + i32::from(target == window[j]);
        let consec = if j > 0 && prev_row[j - 1] > NEG_INF {
            prev_row[j - 1] + bonus
        } else {
            NEG_INF
        };
        let gapped = if best_prev > NEG_INF {
            best_prev + bonus
        } else {
            NEG_INF
        };
        if consec >= gapped && consec > NEG_INF {
            next[j] = consec;
            prev_pos[j] = j - 1;
        } else if gapped > NEG_INF {
            next[j] = gapped;
            prev_pos[j] = best_j;
        }
    }
    next
}

fn backtrack(prev_pos: &[Vec<usize>], best_end: usize) -> Vec<usize> {
    let m = prev_pos.len();
    let mut indices = vec![0usize; m];
    let mut cur = best_end;
    for i in (0..m).rev() {
        indices[i] = cur;
        if i > 0 {
            cur = prev_pos[i][cur];
        }
    }
    indices
}

/// Boundary bonus for `cur` preceded by `prev`.
fn position_bonus(prev: Option<char>, cur: char) -> i32 {
    match prev {
        None => 16,
        Some('/' | '\\') => 14,
        Some('_' | '-' | '.' | ' ' | ':') => 12,
        Some(p) if p.is_lowercase() && cur.is_uppercase() => 10,
        _ => 0,
    }
}

fn char_eq(a: char, b: char, case_sensitive: bool) -> bool {
    if case_sensitive {
        a == b
    } else {
        a.to_lowercase().eq(b.to_lowercase())
    }
}
