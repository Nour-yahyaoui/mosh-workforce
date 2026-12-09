//! The text tools: statistics, case, slugs, Markdown, base64, URLs, diffing.
//!
//! One half of the catalogue; `tool_catalog` assembles both halves.

use crate::tools::Tool;

pub(crate) fn registry() -> Vec<Tool> {
    vec![
        Tool {
            id: "text_stats",
            name: "Text Stats",
            description: "Count characters, words, lines, sentences and estimated reading time of a text.",
            category: "Text",
            params: &[ToolParam {
                name: "text",
                kind: "string",
                required: true,
                description: "The text to analyse.",
            }],
            run: tool_text_stats,
        },
        Tool {
            id: "markdown_strip",
            name: "Markdown Strip",
            description: "Convert Markdown to plain text and extract its headings.",
            category: "Text",
            params: &[ToolParam {
                name: "markdown",
                kind: "string",
                required: true,
                description: "The Markdown source.",
            }],
            run: tool_markdown_strip,
        },
        Tool {
            id: "slugify",
            name: "Slugify",
            description: "Turn arbitrary text into a URL-safe slug.",
            category: "Text",
            params: &[
                ToolParam {
                    name: "text",
                    kind: "string",
                    required: true,
                    description: "The text to slugify.",
                },
                ToolParam {
                    name: "sep",
                    kind: "string",
                    required: false,
                    description: "Separator between words (default '-').",
                },
            ],
            run: tool_slugify,
        },
        Tool {
            id: "case_convert",
            name: "Case Convert",
            description: "Convert text to camelCase, snake_case, kebab-case, Title Case, UPPER or lower.",
            category: "Text",
            params: &[
                ToolParam {
                    name: "text",
                    kind: "string",
                    required: true,
                    description: "The text to convert.",
                },
                ToolParam {
                    name: "to",
                    kind: "string",
                    required: false,
                    description: "camel | snake | kebab | title | upper | lower (default camel).",
                },
            ],
            run: tool_case_convert,
        },
        Tool {
            id: "word_freq",
            name: "Word Frequency",
            description: "Rank the most frequent words in a text.",
            category: "Text",
            params: &[
                ToolParam {
                    name: "text",
                    kind: "string",
                    required: true,
                    description: "The text to analyse.",
                },
                ToolParam {
                    name: "top",
                    kind: "number",
                    required: false,
                    description: "How many words to return (default 10).",
                },
            ],
            run: tool_word_freq,
        },
        Tool {
            id: "text_diff",
            name: "Text Diff",
            description: "Compare two texts and report common, added and removed lines.",
            category: "Text",
            params: &[
                ToolParam {
                    name: "a",
                    kind: "string",
                    required: true,
                    description: "First text.",
                },
                ToolParam {
                    name: "b",
                    kind: "string",
                    required: true,
                    description: "Second text.",
                },
            ],
            run: tool_text_diff,
        },
        Tool {
            id: "count_occurrences",
            name: "Count Occurrences",
            description: "Count how many times a substring appears in a text.",
            category: "Text",
            params: &[
                ToolParam { name: "text", kind: "string", required: true, description: "The text to search." },
                ToolParam { name: "substring", kind: "string", required: true, description: "The substring to count." },
            ],
            run: tool_count_occurrences,
        },
        Tool {
            id: "reverse_text",
            name: "Reverse Text",
            description: "Reverse a string, character-safe (handles unicode).",
            category: "Text",
            params: &[ToolParam { name: "text", kind: "string", required: true, description: "The text to reverse." }],
            run: tool_reverse_text,
        },
        Tool {
            id: "sort_lines",
            name: "Sort Lines",
            description: "Sort the lines of a text ascending or descending.",
            category: "Text",
            params: &[
                ToolParam { name: "text", kind: "string", required: true, description: "The text (one line per row)." },
                ToolParam { name: "order", kind: "string", required: false, description: "asc | desc (default asc)." },
            ],
            run: tool_sort_lines,
        },
        Tool {
            id: "dedupe_lines",
            name: "Dedupe Lines",
            description: "Remove duplicate lines while preserving first-seen order.",
            category: "Text",
            params: &[ToolParam { name: "text", kind: "string", required: true, description: "The text (one line per row)." }],
            run: tool_dedupe_lines,
        },
        Tool {
            id: "extract_emails",
            name: "Extract Emails",
            description: "Extract email addresses from a text.",
            category: "Text",
            params: &[ToolParam { name: "text", kind: "string", required: true, description: "The text to scan." }],
            run: tool_extract_emails,
        },
        Tool {
            id: "head_tail",
            name: "Head / Tail",
            description: "Get the first and last N lines of a text.",
            category: "Text",
            params: &[
                ToolParam { name: "text", kind: "string", required: true, description: "The text." },
                ToolParam { name: "n", kind: "number", required: false, description: "Number of lines from each end (default 3)." },
            ],
            run: tool_head_tail,
        },
        Tool {
            id: "text_replace",
            name: "Text Replace",
            description: "Replace all occurrences of a substring in a text.",
            category: "Text",
            params: &[
                ToolParam { name: "text", kind: "string", required: true, description: "The text." },
                ToolParam { name: "find", kind: "string", required: true, description: "The substring to find." },
                ToolParam { name: "replace", kind: "string", required: true, description: "The replacement." },
            ],
            run: tool_text_replace,
        },
        Tool {
            id: "truncate_text",
            name: "Truncate Text",
            description: "Truncate a text to a maximum number of characters.",
            category: "Text",
            params: &[
                ToolParam { name: "text", kind: "string", required: true, description: "The text." },
                ToolParam { name: "max", kind: "number", required: false, description: "Max characters (default 100)." },
            ],
            run: tool_truncate_text,
        },
        Tool {
            id: "palindrome_check",
            name: "Palindrome Check",
            description: "Check whether a string is a palindrome (ignoring case/space).",
            category: "Text",
            params: &[ToolParam { name: "text", kind: "string", required: true, description: "The text to check." }],
            run: tool_palindrome_check,
        },
        Tool {
            id: "char_frequency",
            name: "Char Frequency",
            description: "Count the frequency of each character in a text.",
            category: "Text",
            params: &[ToolParam { name: "text", kind: "string", required: true, description: "The text to analyse." }],
            run: tool_char_frequency,
        },
    ]
}

    ]
}
