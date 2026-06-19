#!/bin/bash
# gen-ra.sh -- Manage the unified rust-project.json for all ldd-rs modules
#
# Usage:
#   Add/update a module:  ./gen-ra.sh add 02_scull
#   Remove a module:      ./gen-ra.sh remove 02_scull
#   List all modules:     ./gen-ra.sh list
#   Init kernel crates:   ./gen-ra.sh init

set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
source "$SCRIPT_DIR/ldd-config.sh"

ROOT_RA="$SCRIPT_DIR/rust-project.json"
ACTION="${1:-add}"
MODULE_DIR="$(realpath "${2:-.}")"

# ── Initialize root rust-project.json with kernel crates ─────────────
init_root_ra() {
    python3 - "$ROOT_RA" "$KERNEL_DIR" "$SYSROOT_SRC" <<'PYEOF'
import json, sys
out_file, kdir, sysroot = sys.argv[1], sys.argv[2], sys.argv[3]
data = {
    "sysroot_src": sysroot,
    "crates": [
        {
            "display_name": "macros",
            "root_module": f"{kdir}/rust/macros/lib.rs",
            "edition": "2021",
            "deps": [],
            "is_proc_macro": True
        },
        {
            "display_name": "bindings",
            "root_module": f"{kdir}/rust/bindings/lib.rs",
            "edition": "2021",
            "deps": [],
            "cfg": ["CONFIG_RUST"]
        },
        {
            "display_name": "kernel",
            "root_module": f"{kdir}/rust/kernel/lib.rs",
            "edition": "2021",
            "deps": [
                {"crate": 0, "name": "macros"},
                {"crate": 1, "name": "bindings"}
            ],
            "cfg": ["CONFIG_RUST", "CONFIG_MISC_DEVICES"]
        }
    ]
}
with open(out_file, "w") as f:
    json.dump(data, f, indent=4)
print(f"Initialized: {out_file}")
PYEOF
}

# ── Add or update a module crate ──────────────────────────────────────
add_module() {
    [ ! -f "$ROOT_RA" ] && init_root_ra

    # Auto-detect the entry .rs file
    ENTRY_RS=$(find "$MODULE_DIR" -maxdepth 1 -name "*.rs" | sort | head -1)
    if [ -z "$ENTRY_RS" ]; then
        echo "ERROR: No .rs file found in $MODULE_DIR"
        exit 1
    fi

    MODULE_NAME=$(basename "$ENTRY_RS" .rs)

    python3 - "$ROOT_RA" "$MODULE_NAME" "$ENTRY_RS" <<'PYEOF'
import json, sys
ra_file, name, entry = sys.argv[1], sys.argv[2], sys.argv[3]

with open(ra_file) as f:
    data = json.load(f)

crates = data["crates"]

# Find the index of the kernel crate
kernel_idx = next(i for i, c in enumerate(crates) if c["display_name"] == "kernel")

# Update if exists, otherwise append
existing_idx = next((i for i, c in enumerate(crates) if c["display_name"] == name), None)
entry_crate = {
    "display_name": name,
    "root_module": entry,
    "edition": "2021",
    "deps": [{"crate": kernel_idx, "name": "kernel"}],
    "cfg": ["CONFIG_RUST"]
}

if existing_idx is not None:
    crates[existing_idx] = entry_crate
    action = "Updated"
else:
    crates.append(entry_crate)
    action = "Added"

with open(ra_file, "w") as f:
    json.dump(data, f, indent=4)

print(f"{action}: {name}")
print(f"  entry:  {entry}")
print(f"  config: {ra_file}")
PYEOF
}

# ── Remove a module crate ─────────────────────────────────────────────
remove_module() {
    MODULE_NAME="$(basename "$MODULE_DIR")"
    python3 - "$ROOT_RA" "$MODULE_NAME" <<'PYEOF'
import json, sys
ra_file, name = sys.argv[1], sys.argv[2]
with open(ra_file) as f:
    data = json.load(f)
before = len(data["crates"])
data["crates"] = [c for c in data["crates"] if c["display_name"] != name]
with open(ra_file, "w") as f:
    json.dump(data, f, indent=4)
if len(data["crates"]) < before:
    print(f"Removed: {name}")
else:
    print(f"WARNING: crate not found: {name}")
PYEOF
}

# ── List all registered crates ────────────────────────────────────────
list_modules() {
    if [ ! -f "$ROOT_RA" ]; then
        echo "WARNING: rust-project.json not found. Run './gen-ra.sh init' first."
        exit 0
    fi
    python3 - "$ROOT_RA" <<'PYEOF'
import json, sys
with open(sys.argv[1]) as f:
    data = json.load(f)
print("Registered crates:")
for i, c in enumerate(data["crates"]):
    marker = "[kernel]" if c["display_name"] in ("macros", "bindings", "kernel") else "[module]"
    print(f"  [{i}] {marker} {c['display_name']}")
    print(f"        {c['root_module']}")
PYEOF
}

# ── Main ──────────────────────────────────────────────────────────────
case "$ACTION" in
    add)
        add_module
        echo ""
        echo "================================================="
        echo "  Restart rust-analyzer to apply changes:"
        echo "  Ctrl+Shift+P -> rust-analyzer: Restart Server"
        echo "================================================="
        ;;
    remove)
        remove_module
        echo ""
        echo "================================================="
        echo "  Restart rust-analyzer to apply changes:"
        echo "  Ctrl+Shift+P -> rust-analyzer: Restart Server"
        echo "================================================="
        ;;
    list)   list_modules ;;
    init)
        init_root_ra
        echo ""
        echo "================================================="
        echo "  Restart rust-analyzer to apply changes:"
        echo "  Ctrl+Shift+P -> rust-analyzer: Restart Server"
        echo "================================================="
        ;;
    *)
        echo "Usage: $0 [add|remove|list|init] [module_dir]"
        echo "  add 02_scull    Add or update a module"
        echo "  remove 02_scull Remove a module"
        echo "  list            List all registered crates"
        echo "  init            Initialize kernel crates only (no module)"
        ;;
esac
