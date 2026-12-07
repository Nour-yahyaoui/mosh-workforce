# Embedded Markdown parser

- Package: `markdown-it` **15.0.3**, MIT; see `markdown-it.LICENSE`.
- Upstream: https://github.com/markdown-it/markdown-it
- npm artifact: `markdown-it@15.0.3`, `dist/browser/markdown-it.umd.min.js`.
- Local copy: `markdown-it-15.0.3.min.js` (unmodified upstream browser bundle).

Rust embeds this browser bundle with `include_str!`. No Node, CDN, network fetch,
or frontend build step is required to run mosh-desk. Its bytes participate in the
embedded UI fingerprint in `build.rs`.

To update, install an explicitly pinned, audited version in the ignored
`.cache/ui-tests` directory, copy the browser bundle and license, update the
include/fixture/fingerprint paths, and run both browser suites. Do not hand-edit
the minified file. At introduction, `npm audit --omit=dev` reported no known
vulnerabilities for the test dependency tree including this version.

The workspace disables raw HTML, automatic linkification, and typographic
rewrites. The parser's unsafe-URL checks remain enabled. Custom code renderers
escape all model-provided content and language labels. Images render as alt text
rather than making implicit external network requests. Links open with
`noopener noreferrer`. See the shared conversation regressions for raw HTML,
unsafe links, streaming fences, nested lists, tables, and exact clipboard copies.
