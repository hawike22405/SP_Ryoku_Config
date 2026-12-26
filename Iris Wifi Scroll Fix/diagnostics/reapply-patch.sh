#!/bin/bash
# Re-applies the IrisOptions.qml patch after Ryoku restores the original file.
# This replaces inline getter functions in ryokuRouted() with pre-computed
# plain data properties, removing the QV4 GC accessor-descriptor path that
# triggers the garbage collector segfault.
#
# Target: ryokuRouted() -> root.derive(spec, {...}) object literal
# Change: get label() {...}, get description() {...} -> label: label, description: description

set -e

TARGET="$HOME/.local/state/ryoku/store/qml/inir/modules/iris/settings/IrisOptions.qml"

if [ ! -f "$TARGET" ]; then
    echo "Target file not found: $TARGET"
    exit 1
fi

# Check if patch is already applied
if grep -q 'const label = names.length > 1 ? group : names\[0\]' "$TARGET"; then
    echo "Patch already applied"
    exit 0
fi

# Check if the original (unpatched) code is present
if ! grep -q 'get label() { return names.length > 1 ? group : names\[0\] },' "$TARGET"; then
    echo "Expected original code not found — file may already be modified differently"
    exit 1
fi

# Apply the patch using Python for precise multi-line replacement
export TARGET
python3 - <<'PYEOF'
import os
from pathlib import Path

p = Path(os.environ["TARGET"])
s = p.read_text()

old = '''            const names = [String(spec.label ?? "")]
            const group = String(spec.group ?? spec.label ?? "")
            const row = root.derive(spec, { kind: "action", button: "Open", ryokuPage: owner.page, path: undefined, fallback: undefined,
                bundle: undefined, visibleWhen: undefined, showIf: undefined, locked: undefined, note: undefined, warns: undefined, tune: false, names: names,
                keywords: Array.from(spec.keywords ?? []).concat([String(spec.label ?? "")]),
                get label() { return names.length > 1 ? group : names[0] },
                get description() { return Translation.tr("Ryoku sets this in Settings › %1: %2.").arg(Translation.tr(owner.title)).arg(names.map(name => Translation.tr(name)).join(", ")) },
                run: () => root.openRyoku(owner.page) })'''

new = '''            const names = [String(spec.label ?? "")]
            const group = String(spec.group ?? spec.label ?? "")
            const label = names.length > 1 ? group : names[0]
            const description = Translation.tr("Ryoku sets this in Settings › %1: %2.").arg(Translation.tr(owner.title)).arg(names.map(name => Translation.tr(name)).join(", "))
            const row = root.derive(spec, { kind: "action", button: "Open", ryokuPage: owner.page, path: undefined, fallback: undefined,
                bundle: undefined, visibleWhen: undefined, showIf: undefined, locked: undefined, note: undefined, warns: undefined, tune: false, names: names,
                keywords: Array.from(spec.keywords ?? []).concat([String(spec.label ?? "")]),
                label: label,
                description: description,
                run: () => root.openRyoku(owner.page) })'''

if old not in s:
    print("Original code block not found in file")
    raise SystemExit(1)

p.write_text(s.replace(old, new, 1))
print("Patch applied successfully")
PYEOF

echo "Done"
