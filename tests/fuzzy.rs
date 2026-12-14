//! Fuzzy matcher tests (Task 3.6).

use vibi::fuzzy::score;

#[test]
fn fuzzy_prefers_boundaries() {
    let (boundary, idx_b) = score("fb", "foo_bar").expect("matches foo_bar");
    let (mid, _) = score("fb", "afooxbar").expect("matches afooxbar");
    assert!(
        boundary > mid,
        "word boundary score {boundary} should beat mid-word {mid}"
    );
    assert_eq!(idx_b, vec![0, 4]);

    let (slash, _) = score("ed", "src/editor/mod.rs").expect("matches path");
    let (plain, _) = score("ed", "src/abcdef/mod.rs").expect("matches plain");
    assert!(
        slash > plain,
        "after '/' ({slash}) beats mid-word ({plain})"
    );
}

#[test]
fn fuzzy_camel() {
    let (camel, idx) = score("cb", "camelCaseBuilder").expect("matches camelCase");
    let (flat, _) = score("cb", "xcamelybuild").expect("matches flat");
    assert!(camel > flat, "camelCase ({camel}) beats flat ({flat})");
    assert_eq!(idx, vec![0, 9]);
}

#[test]
fn fuzzy_multi_terms() {
    let (s, idx) = score("src mod", "src/editor/mod.rs").expect("both terms match");
    assert!(s > 0);
    assert!(idx.contains(&0) && idx.contains(&11));
    assert!(score("src missing", "src/editor/mod.rs").is_none());
}

#[test]
fn fuzzy_no_match() {
    assert!(score("xyz", "abcdef").is_none());
    assert!(score("ba", "ab").is_none());
}

#[test]
fn fuzzy_smartcase() {
    assert!(
        score("foo", "FooBar").is_some(),
        "lowercase is case-insensitive"
    );
    assert!(
        score("Foo", "FooBar").is_some(),
        "uppercase matches uppercase"
    );
    assert!(
        score("Foo", "foobar").is_none(),
        "uppercase is case-sensitive"
    );
}
