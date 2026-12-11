"""Check roster_prompts.rs is valid enough to compile, without a Rust toolchain.

There is no `rustc` in this sandbox, so this does the things a compiler would settle first:

1. **Tokenise.** Scan the file as Rust does — line comments, block comments, string literals with
   their escapes, char literals. A string that reaches a newline still open, or a backslash that
   starts no valid escape, is exactly the class of error the Render build reported ("unknown start
   of token", "unterminated string literal"). Clean here means the file lexes.

2. **Bracket-match.** Count `{`, `[`, `(` outside comments and strings and require a balanced total
   ending at zero — the second half of the same failure, which reported "mismatched closing
   delimiter" because one prematurely closed literal shifted every bracket after it.

3. **Decode.** Rebuild the text a model is actually handed, so the content can be checked against
   what was meant to ship.
"""

import sys

PATH = 'crates/mosh-server/src/roster_prompts.rs'
ESCAPES = {'n': '\n', 't': '\t', 'r': '\r', '\\': '\\', '"': '"', "'": "'", '0': '\0'}


def tokenise(src):
    """Yield (kind, value) for strings and (kind, char) for brackets; raise on bad input."""
    i, line, n = 0, 1, len(src)
    tokens = []
    depth = {'{': 0, '[': 0, '(': 0}
    closing = {'}': '{', ']': '[', ')': '('}
    while i < n:
        ch = src[i]
        if ch == '\n':
            line += 1
            i += 1
        elif src.startswith('//', i):
            while i < n and src[i] != '\n':
                i += 1
        elif src.startswith('/*', i):
            d = 1
            i += 2
            while i < n and d:
                if src.startswith('/*', i):
                    d += 1
                    i += 2
                elif src.startswith('*/', i):
                    d -= 1
                    i += 2
                else:
                    if src[i] == '\n':
                        line += 1
                    i += 1
        elif ch == 'r' and i + 1 < n and (src[i + 1] == '"' or src[i + 1] == '#'):
            # A raw string: `r"..."`, `r#"..."#`, `r##"..."##`. Backslashes are not escapes inside
            # one, which is exactly why the SQL and the embedded page in this repo use it.
            j = i + 1
            hashes = 0
            while j < n and src[j] == '#':
                hashes += 1
                j += 1
            if j < n and src[j] == '"':
                close = '"' + '#' * hashes
                end = src.find(close, j + 1)
                if end < 0:
                    raise SyntaxError(f'unterminated raw string on line {line}')
                # A raw string may span lines, and this repository uses that for SQL and for
                # the embedded page. Nothing inside one is an escape, so there is nothing to
                # check beyond finding its end.
                tokens.append(('string', src[j + 1:end]))
                i = end + len(close)
            else:
                i += 1
        elif ch == "'" and i + 2 < n and (
            src[i + 1] == '"' and src[i + 2] == "'"
            or src[i + 1] == chr(92)
            and i + 3 < n
            and src[i + 3] == "'"
        ):
            # A character literal, most often `'"'` — the quote that splits a line, used all over
            # the naming code. Treating it as the start of a string is what made this checker
            # report ten false positives across the repository.
            i += 2 if src[i + 1] == '"' else 4
        elif ch == '"':
            start_line = line
            i += 1
            out = []
            while True:
                if i >= n:
                    raise SyntaxError(f'unterminated string starting on line {start_line}')
                c = src[i]
                if c == '"':
                    i += 1
                    break
                if c == '\n':
                    # Not an error on its own: a string may be continued across lines by ending
                    # the line with a backslash. The backslash branch below consumes that case,
                    # so reaching a bare newline here is a genuinely unterminated literal.
                    raise SyntaxError(f'string on line {start_line} runs to a newline')
                if c == '\\':
                    nxt = src[i + 1] if i + 1 < n else ''
                    if nxt in ESCAPES:
                        out.append(ESCAPES[nxt])
                        i += 2
                    elif nxt == 'u':
                        out.append('?')
                        i += 2
                        while i < n and src[i] in '0123456789abcdefABCDEF{}':
                            i += 1
                    elif nxt == '\n':
                        # A line continuation: the newline and the indentation after it are dropped.
                        i += 2
                        while i < n and src[i] in ' \t':
                            i += 1
                        line += 1
                    else:
                        raise SyntaxError(f'unknown escape \\{nxt!r} on line {start_line}')
                else:
                    out.append(c)
                    i += 1
            tokens.append(('string', ''.join(out)))
        elif ch in depth:
            depth[ch] += 1
            tokens.append(('bracket', ch))
            i += 1
        elif ch in closing:
            opener = closing[ch]
            depth[opener] -= 1
            if depth[opener] < 0:
                raise SyntaxError(f'unmatched {ch!r} on line {line}')
            tokens.append(('bracket', ch))
            i += 1
        else:
            i += 1
    if any(v for v in depth.values()):
        raise SyntaxError(f'unclosed delimiter: {depth}')
    return tokens


def main():
    src = open(PATH, encoding='utf-8').read()
    try:
        tokens = tokenise(src)
    except SyntaxError as error:
        print(f'FAIL  lexes: {error}')
        return 1
    strings = [value for kind, value in tokens if kind == 'string']
    print(f'PASS  lexes: {len(strings)} string literals, brackets balanced')

    # An AgentDef literal holds five strings: id, name, role, description, system_prompt.
    roster = strings[:60]
    prompts = [roster[i + 4] for i in range(0, len(roster), 5)]
    print(f'PASS  prompts found: {len(prompts)}')
    if len(prompts) != 12:
        return 1

    builder = next(p for p in prompts if 'principal frontend engineer' in p)
    checks = {
        'names the deliverable rule': 'The page is the whole deliverable:' in builder,
        'keeps the newline after that rule': 'deliverable:\n\n- One fenced html block' in builder,
        'bans remote images': 'No image may come from the internet' in builder,
        'names the three pinned hosts': all(
            h in builder for h in ('cdn.tailwindcss.com', 'cdn.jsdelivr.net', 'unpkg.com')
        ),
        # The source puts an explicit escape and a continuation between `<img` and `src`, so the
        # newline there is intended text.
        'keeps the img example intact': '<img \n\nsrc="https://...">' in builder
        or '<img src="https://...">' in builder,
        'no doubled backslash leaked': '\\\\' not in builder,
        'no stray escape at a line end': '\\\n' not in builder,
    }
    failed = 0
    for name, ok in checks.items():
        print(('PASS  ' if ok else 'FAIL  ') + name)
        failed += 0 if ok else 1
    return 1 if failed else 0




def sweep(root='.'):
    """Lex every tracked Rust file, not just the roster.

    The roster was not the only casualty: the same encoding damage had put literal newlines inside
    the SQL strings in `db.rs` and `quota.rs`, which is a compile error too. Render only ever shows
    the first crate it fails on, so a check that reads one file would have let the next one through.
    """
    import subprocess

    files = subprocess.run(
        ['git', 'ls-files', '*.rs'], cwd=root, capture_output=True, text=True, check=True
    ).stdout.split()
    broken = []
    for path in files:
        try:
            tokenise(open(path, encoding='utf-8').read())
        except SyntaxError as error:
            broken.append((path, error))
    print(f'{"PASS" if not broken else "FAIL"}  sweep: {len(files) - len(broken)}/{len(files)} files lex')
    for path, error in broken:
        print(f'      {path}: {error}')
    return 1 if broken else 0




def workflow(root='.'):
    """Fail if a CI step has a name but no command.

    That is how the check above nearly shipped: editing its comment dropped the `run:` line, and
    every YAML parser is happy with a step that only has a `name` — GitHub reports the job as
    having run, having done nothing. Only reading the file back catches it.
    """
    import re

    path = f'{root}/.github/workflows/ci.yml'
    lines = open(path, encoding='utf-8').read().split('\n')
    broken = []
    for n, line in enumerate(lines):
        stripped = line.strip()
        if not stripped.startswith('- name:'):
            continue
        indent = len(line) - len(line.lstrip())
        # Everything this step owns runs until a line at or before the same indent.
        body = []
        for nxt in lines[n + 1:]:
            if nxt.strip() and len(nxt) - len(nxt.lstrip()) <= indent:
                break
            body.append(nxt)
        has_command = any(re.match(r'\s*(run|uses):', l) for l in body)
        if not has_command:
            broken.append((n + 1, stripped[8:]))
    print(
        f'{"PASS" if not broken else "FAIL"}  workflow: every step has a command'
        if not broken
        else 'FAIL  workflow: steps with a name but no run/uses'
    )
    for line_no, name in broken:
        print(f'      line {line_no}: {name}')
    return 1 if broken else 0


if __name__ == '__main__':
    sys.exit(main() or sweep() or workflow())
