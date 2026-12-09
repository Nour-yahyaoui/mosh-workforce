#!/bin/sh
# Fail fast on layout drift: every embedded asset must exist and every test
# harness must resolve the repository root, not a sibling directory.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"
status=0

# 1. include_str!/include_bytes! targets, resolved the way rustc resolves them.
python3 - <<'PY' || status=1
import re, sys
from pathlib import Path
bad = 0
for f in sorted(list(Path('crates').rglob('*.rs')) + list(Path('apps').rglob('*.rs'))):
    for m in re.finditer(r'include_(?:str|bytes)!\("([^"]+)"\)', f.read_text()):
        if not (f.parent / m.group(1)).resolve().is_file():
            print(f'unresolved include: {f} -> {m.group(1)}')
            bad += 1
print(f'include_str! check: {"FAIL" if bad else "ok"}')
sys.exit(1 if bad else 0)
PY

# 2. Test harnesses must find the repo root (registry/ is the marker).
python3 - <<'PY' || status=1
import sys
from pathlib import Path
bad = 0
# .mjs: tests live in <root>/apps/<app>/tests
for f in sorted(Path('apps').rglob('tests/*.mjs')):
    if "'../../..'" in f.read_text() or "'../../../.cache" in f.read_text():
        root = (f.parent / '../../..').resolve()
        if not (root / 'registry').is_dir():
            print(f'bad root in {f}: {root}')
            bad += 1
# .py: tests live in <root>/{apps,crates}/<crate>/tests
for f in sorted(list(Path('apps').rglob('tests/*.py')) + list(Path('crates').rglob('tests/*.py'))):
    src = f.read_text()
    for n in (2, 3):
        if f'parents[{n}]' in src:
            root = f.resolve().parents[n]
            if not (root / 'registry').is_dir():
                print(f'bad root in {f}: parents[{n}] -> {root}')
                bad += 1
print(f'test-harness root check: {"FAIL" if bad else "ok"}')
sys.exit(1 if bad else 0)
PY

exit $status
