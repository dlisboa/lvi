---
tags: af if ac ic aa ia a/ i/
---
# af, if, ac, ic, aa, ia: syntax objects

`af` `if`, `ac` `ic`, `aa` `ia`, `a/` `i/`

Text objects from the syntax tree, for Rust, Python, JavaScript,
TypeScript, Go and C:

- `af`: the function around the cursor; `if`: its body, without the
  braces (`dif` leaves `{}`).
- `ac`: the class, struct, enum, impl or trait; `ic`: its body.
- `ia`: the parameter or argument under the cursor; `aa`: with its comma,
  so `daa` on `b` in `f(a, b)` gives `f(a)`.
- `a/` `i/`: the comment.

In a file without a grammar they select nothing.

See also: |text-objects| |]f| |<A-o>|
