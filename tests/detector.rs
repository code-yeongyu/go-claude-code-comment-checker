use comment_checker::detector::CommentDetector;
use comment_checker::models::CommentType;

#[test]
fn detect_given_python_line_comment_returns_comment_info() {
    // given
    let detector = CommentDetector::new();
    let code = "# This is a comment\nprint('hello')";

    // when
    let comments = detector.detect(code, "test.py", false);

    // then
    assert_eq!(comments.len(), 1);
    assert_eq!(comments[0].text, "# This is a comment");
    assert_eq!(comments[0].line_number, 1);
    assert_eq!(comments[0].file_path, "test.py");
    assert_eq!(comments[0].comment_type, CommentType::Line);
    assert!(!comments[0].is_docstring);
}

#[test]
fn detect_given_typescript_block_comment_returns_block_comment() {
    // given
    let detector = CommentDetector::new();
    let code = "/* This is a block comment */\nconst x = 1;";

    // when
    let comments = detector.detect(code, "test.ts", false);

    // then
    assert_eq!(comments.len(), 1);
    assert_eq!(comments[0].text, "/* This is a block comment */");
    assert_eq!(comments[0].comment_type, CommentType::Block);
}

#[test]
fn detect_given_python_docstring_with_docstrings_returns_docstring() {
    // given
    let detector = CommentDetector::new();
    let code = "\"\"\"This is a module docstring.\"\"\"\ndef hello():\n    pass";

    // when
    let comments = detector.detect(code, "module.py", true);

    // then
    assert!(comments.iter().any(|comment| {
        comment.is_docstring
            && comment.comment_type == CommentType::Docstring
            && comment.text.contains("module docstring")
    }));
}

#[test]
fn detect_given_unsupported_extension_returns_empty_list() {
    // given
    let detector = CommentDetector::new();
    let code = "# This is a comment\n// and another\nprint('hello')";

    // when
    let supported = detector.detect(code, "test.py", false);
    let comments = detector.detect(code, "test.xyz", false);

    // then: the same comment-bearing bytes yield comments for a supported extension, none for an unsupported one
    assert!(!supported.is_empty());
    assert!(comments.is_empty());
}

#[test]
fn detect_given_go_comment_returns_comment_info() {
    // given
    let detector = CommentDetector::new();
    let code = "// This is a Go comment\npackage main\n\nfunc main() {}";

    // when
    let comments = detector.detect(code, "main.go", false);

    // then
    assert_eq!(comments.len(), 1);
    assert_eq!(comments[0].text, "// This is a Go comment");
    assert_eq!(comments[0].line_number, 1);
    assert_eq!(comments[0].file_path, "main.go");
    assert_eq!(comments[0].comment_type, CommentType::Line);
    assert!(!comments[0].is_docstring);
}

#[test]
fn detect_given_multilanguage_smoke_cases_returns_comment() {
    // given
    let detector = CommentDetector::new();
    let cases = [
        (
            "main.go",
            "// Go comment\npackage main",
            "Go comment",
            CommentType::Line,
        ),
        (
            "test.ts",
            "// TypeScript comment\nconst x: number = 1;",
            "TypeScript comment",
            CommentType::Line,
        ),
        (
            "index.mts",
            "// TypeScript ESM comment\nexport const x: number = 1;",
            "TypeScript ESM comment",
            CommentType::Line,
        ),
        (
            "index.cts",
            "// TypeScript CommonJS comment\nexport const x: number = 1;",
            "TypeScript CommonJS comment",
            CommentType::Line,
        ),
        (
            "test.js",
            "// JavaScript comment\nconst x = 1;",
            "JavaScript comment",
            CommentType::Line,
        ),
        (
            "index.mjs",
            "// ESM comment\nexport const x = 1;",
            "ESM comment",
            CommentType::Line,
        ),
        (
            "index.cjs",
            "// CommonJS comment\nmodule.exports = 1;",
            "CommonJS comment",
            CommentType::Line,
        ),
        (
            "Test.java",
            "// Java comment\npublic class Test {}",
            "Java comment",
            CommentType::Line,
        ),
        (
            "main.c",
            "// C comment\nint main() { return 0; }",
            "C comment",
            CommentType::Line,
        ),
        (
            "main.cpp",
            "// C++ comment\nint main() { return 0; }",
            "C++ comment",
            CommentType::Line,
        ),
        (
            "main.rs",
            "// Rust comment\nfn main() {}",
            "Rust comment",
            CommentType::Line,
        ),
        (
            "test.rb",
            "# Ruby comment\nputs \"hello\"",
            "Ruby comment",
            CommentType::Line,
        ),
        (
            "script.sh",
            "# Bash comment\necho \"hello\"",
            "Bash comment",
            CommentType::Line,
        ),
        (
            "Main.kt",
            "// Kotlin comment\nfun main() {}",
            "Kotlin comment",
            CommentType::Line,
        ),
        (
            "build.gradle.kts",
            "// Gradle Kotlin DSL comment\nplugins { kotlin(\"jvm\") }",
            "Gradle Kotlin DSL comment",
            CommentType::Line,
        ),
        (
            "build.gradle",
            "// Gradle Groovy DSL comment\ndependencies { implementation(\"g:a:1\") }",
            "Gradle Groovy DSL comment",
            CommentType::Line,
        ),
        (
            "build.gradle",
            "/* Gradle Groovy DSL block comment */\ndependencies { implementation(\"g:a:1\") }",
            "Gradle Groovy DSL block comment",
            CommentType::Block,
        ),
        (
            "main.swift",
            "// Swift comment\nprint(\"hello\")",
            "Swift comment",
            CommentType::Line,
        ),
    ];

    // when
    let results: Vec<_> = cases
        .iter()
        .map(|(path, source, expected, expected_type)| {
            let comments = detector.detect(source, path, false);
            (comments, expected, *expected_type)
        })
        .collect();

    // then
    for (comments, expected, expected_type) in results {
        assert_eq!(comments.len(), 1, "expected one comment for {expected}");
        assert!(comments[0].text.contains(expected));
        assert_eq!(comments[0].comment_type, expected_type);
    }
}

#[test]
fn detect_given_javascript_block_comment_returns_block_comment() {
    // given
    let detector = CommentDetector::new();
    let code = "/* block comment */\nconst x = 1;";

    // when
    let comments = detector.detect(code, "test.js", false);

    // then
    assert_eq!(comments.len(), 1);
    assert!(comments[0].text.contains("block comment"));
    assert_eq!(comments[0].comment_type, CommentType::Block);
}

#[test]
fn detect_given_c_block_comment_returns_block_comment() {
    // given
    let detector = CommentDetector::new();
    let code = "/* C block comment */\nint main() { return 0; }";

    // when
    let comments = detector.detect(code, "main.c", false);

    // then
    assert_eq!(comments.len(), 1);
    assert!(comments[0].text.contains("C block comment"));
    assert_eq!(comments[0].comment_type, CommentType::Block);
}
