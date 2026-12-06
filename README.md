# memsafe

A tiny Rust CLI that scans a code base and prints a one-page report of how much of it is written in memory-safe vs memory-unsafe languages.

```
cargo run --release -- path/to/repo
```

It counts non-blank lines by file extension, skips hidden, vendored and build folders, and does not follow symlinks. It makes no network calls and reads nothing but source files.

Memory-unsafe here means C, C++, Objective-C, assembly and C/C++ headers. Everything else it knows (Rust, Go, Python, JavaScript, TypeScript, Java, Kotlin, C#, Swift, Ruby, PHP, Scala, Dart) counts as memory-safe. The line counts are rough: a header file can be C or C++, and Rust's `unsafe` blocks are reported separately as a note.

Why: CISA, the NSA and the FBI ask software makers to publish a plan for moving to memory-safe languages. This is the first number that plan needs.

License: MIT OR Apache-2.0.
