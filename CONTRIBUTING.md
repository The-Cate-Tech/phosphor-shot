# Contributing

Ideas and bug reports are welcome as [issues](https://github.com/The-Cate-Tech/phosphor-shot/issues). Never attach a real screenshot with private things in it; make one up.

For code:

1. Read [DECISIONS.md](DECISIONS.md). A change that goes against one needs a new numbered decision with its reason.
2. `cargo fmt`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`. A new rule for private text needs a line in both tests in `src/find.rs`: one it finds, and one it leaves alone.
3. Correct every document the change makes untrue, in the same commit. TESTING.md says what was tried, and what wasn't.
4. Say when an AI tool wrote a significant part: `Assisted-by: NAME (COMPANY)` in the commit. You're the author and answer for it.
5. Sign off your commits (`git commit -s`).
6. A new crate: run `bash build-aux/gen-third-party.sh`.

AI-assisted work is welcome when it says so: see [AI-POLICY.md](AI-POLICY.md).
