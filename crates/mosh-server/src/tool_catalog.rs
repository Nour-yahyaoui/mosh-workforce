//! The tool catalogue: every registered tool, assembled from its two halves.
//!
//! Data, not behaviour — each entry names a handler that lives in `tools` or one of the
//! check modules. Kept separate so the module that owns the API stays readable.

mod text_tools;

use crate::tools::Tool;

/// The central registry of Mosh tools.
pub(crate) fn registry() -> Vec<Tool> {
    let mut all = text_tools::registry();
    all.extend(rest());
    all
}

fn rest() -> Vec<Tool> {
    vec![
        Tool {
            id: "json_tool",
            name: "JSON Tool",
            description: "Parse, pretty-print, minify or query JSON by dot-path.",
            category: "Data",
            params: &[
                ToolParam {
                    name: "json",
                    kind: "string|object",
                    required: true,
                    description: "The JSON value (as a string or object).",
                },
                ToolParam {
                    name: "mode",
                    kind: "string",
                    required: false,
                    description: "pretty | minify | extract (default pretty).",
                },
                ToolParam {
                    name: "path",
                    kind: "string",
                    required: false,
                    description: "Dot-path to extract when mode is extract (e.g. user.name).",
                },
            ],
            run: tool_json_run,
        },
        Tool {
            id: "base64_codec",
            name: "Base64 Codec",
            description: "Encode or decode Base64 data.",
            category: "Encoding",
            params: &[
                ToolParam {
                    name: "data",
                    kind: "string",
                    required: true,
                    description: "The data to encode or decode.",
                },
                ToolParam {
                    name: "mode",
                    kind: "string",
                    required: false,
                    description: "encode | decode (default encode).",
                },
            ],
            run: tool_base64,
        },
        Tool {
            id: "url_codec",
            name: "URL Codec",
            description: "Percent-encode or decode URLs / URL components.",
            category: "Encoding",
            params: &[
                ToolParam {
                    name: "data",
                    kind: "string",
                    required: true,
                    description: "The URL or component to encode or decode.",
                },
                ToolParam {
                    name: "mode",
                    kind: "string",
                    required: false,
                    description: "encode | decode (default encode).",
                },
            ],
            run: tool_url,
        },
        Tool {
            id: "random_gen",
            name: "Random Gen",
            description: "Generate a UUID, random string, random number, or pick from a list.",
            category: "Generation",
            params: &[
                ToolParam {
                    name: "kind",
                    kind: "string",
                    required: true,
                    description: "uuid | string | number | choice.",
                },
                ToolParam {
                    name: "length",
                    kind: "number",
                    required: false,
                    description: "Length for string / range-max for number (default 16 / 100).",
                },
                ToolParam {
                    name: "choices",
                    kind: "array",
                    required: false,
                    description: "List of options when kind is choice.",
                },
            ],
            run: tool_random_gen,
        },
        Tool {
            id: "extract_urls",
            name: "Extract URLs",
            description: "Extract http(s) URLs from a text.",
            category: "Web",
            params: &[ToolParam { name: "text", kind: "string", required: true, description: "The text to scan." }],
            run: tool_extract_urls,
        },
        Tool {
            id: "number_format",
            name: "Number Format",
            description: "Format a number with fixed decimals and thousands separators.",
            category: "Data",
            params: &[
                ToolParam { name: "number", kind: "number", required: true, description: "The number to format." },
                ToolParam { name: "decimals", kind: "number", required: false, description: "Decimal places (default 2)." },
            ],
            run: tool_number_format,
        },
        Tool {
            id: "timestamp_now",
            name: "Timestamp Now",
            description: "Return the current unix timestamp and ISO 8601 (UTC) string.",
            category: "Time",
            params: &[],
            run: tool_timestamp_now,
        },
        Tool {
            id: "date_format",
            description: "Convert a unix timestamp (seconds) to an ISO 8601 (UTC) string.",
            name: "Date Format",
            category: "Time",
            params: &[ToolParam { name: "timestamp", kind: "number", required: true, description: "Unix timestamp in seconds." }],
            run: tool_date_format,
        },
        Tool {
            id: "hash_tool",
            name: "SHA-256 Hash",
            description: "Compute the SHA-256 hash of a string (hex output).",
            category: "Encoding",
            params: &[ToolParam { name: "data", kind: "string", required: true, description: "The data to hash." }],
            run: tool_hash,
        },
        Tool {
            id: "lorem_ipsum",
            name: "Lorem Ipsum",
            description: "Generate Lorem Ipsum placeholder text.",
            category: "Generation",
            params: &[
                ToolParam { name: "sentences", kind: "number", required: false, description: "Number of sentences (default 5)." },
            ],
            run: tool_lorem_ipsum,
        },
        Tool {
            id: "password_gen",
            name: "Password Gen",
            description: "Generate a random password of a given length.",
            category: "Generation",
            params: &[
                ToolParam { name: "length", kind: "number", required: false, description: "Password length (default 16)." },
            ],
            run: tool_password_gen,
        },
        Tool {
            id: "csv_parse",
            name: "CSV Parse",
            description: "Parse CSV text into a JSON array of row objects (uses the header row).",
            category: "Data",
            params: &[ToolParam { name: "csv", kind: "string", required: true, description: "The CSV text." }],
            run: tool_csv_parse,
        },
        Tool {
            id: "json_to_csv",
            name: "JSON to CSV",
            description: "Convert a JSON array of objects into CSV text.",
            category: "Data",
            params: &[ToolParam { name: "json", kind: "array", required: true, description: "The JSON array to convert." }],
            run: tool_json_to_csv,
        },
        Tool {
            id: "list_ops",
            name: "List Ops",
            description: "Sort, reverse or dedupe a JSON array of values.",
            category: "Data",
            params: &[
                ToolParam { name: "list", kind: "array", required: true, description: "The JSON array." },
                ToolParam { name: "op", kind: "string", required: true, description: "sort | reverse | dedupe." },
            ],
            run: tool_list_ops,
        },
    ]
}
