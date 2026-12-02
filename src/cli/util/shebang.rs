/// Whether file content starts with a shebang line.
///
/// `#!` followed by `[` opens a Rust inner attribute such as `#![no_std]`.
/// As in rustc, whitespace may separate the two. No interpreter path starts
/// with `[`, so this applies to files of any type.
pub fn starts_with_shebang(content: &[u8]) -> bool {
    content
        .strip_prefix(b"#!")
        .is_some_and(|rest| !rest.trim_ascii_start().starts_with(b"["))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpreter_lines_are_shebangs() {
        for content in [
            "#!/bin/sh\n",
            "#! /bin/sh\n",
            "#!/usr/bin/env rust-script\n#![allow(dead_code)]\n",
            "#!",
        ] {
            assert!(starts_with_shebang(content.as_bytes()), "{content:?}");
        }
    }

    #[test]
    fn rust_inner_attributes_are_not_shebangs() {
        for content in [
            "#![no_std]\n",
            "#![expect(\n    dead_code\n)]\n",
            "#! [no_std]\n",
            "#!\n[no_std]\n",
        ] {
            assert!(!starts_with_shebang(content.as_bytes()), "{content:?}");
        }
    }

    #[test]
    fn other_content_is_not_a_shebang() {
        for content in ["", "#", "# comment\n", "echo hello\n", "\n#!/bin/sh\n"] {
            assert!(!starts_with_shebang(content.as_bytes()), "{content:?}");
        }
    }
}
