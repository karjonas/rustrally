# Contribution Guide

**Working on your first Pull Request?** You can learn how from this *free* series [How to Contribute to an Open Source Project on GitHub](https://egghead.io/series/how-to-contribute-to-an-open-source-project-on-github)

This guide outlines useful resources, tools and processes for contribution to
Rust Rally.

## Code

[DEVELOPMENT.md](DEVELOPMENT.md) explains where things are, what to keep in mind and how to check a change. Before a
pull request, run:

```
cargo fmt
cargo clippy --all-targets
cargo test
```

The original look and behaviour must always stay playable. Never add files of the original game, saved games or logs.

What you contribute is under the license of the project, the [GPL version 3](../LICENSE).
