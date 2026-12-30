# Publish the packaged chapter

From a clean Mathscribe source root, run the complete Bash block below.
It builds the actual crate archive, checks its contents against the committed
source, and copies the packaged example and fixtures into a fresh consumer
outside the checkout. The printed directory retains the archive, consumer and
offline HTML for inspection. Rust, Cargo, Git, Python 3 and tar are required.
The build uses the locally cached dependencies.

```bash
set -euo pipefail
source_root=$(pwd -P)
test -z "$(git status --porcelain)"
source_commit=$(git rev-parse HEAD)
cargo package --offline --locked
archive="$source_root/target/package/mathscribe-0.1.0.crate"
witness=$(mktemp -d "${TMPDIR:-/tmp}/mathscribe-publishing.XXXXXX")
witness=$(cd "$witness" && pwd -P)
case "$witness/" in "$source_root/"*) echo "Consumer inside source" >&2; exit 1;; esac
cp "$archive" "$witness/mathscribe-0.1.0.crate"
tar -xzf "$witness/mathscribe-0.1.0.crate" -C "$witness"
package="$witness/mathscribe-0.1.0"
python3 - "$source_root" "$package" "$source_commit" "$witness/mathscribe-0.1.0.crate" <<'PY'
import hashlib, json, pathlib, subprocess, sys
root, package = map(pathlib.Path, sys.argv[1:3])
commit, archive = sys.argv[3:]
vcs = json.loads((package / ".cargo_vcs_info.json").read_text())
assert vcs["git"]["sha1"] == commit and not vcs["git"].get("dirty", False), vcs
def committed(name):
    return subprocess.check_output(["git", "-C", str(root), "show", f"{commit}:{name}"])
assert (package / "Cargo.toml.orig").read_bytes() == committed("Cargo.toml")
checked = 0
for path in package.rglob("*"):
    if not path.is_file():
        continue
    name = path.relative_to(package).as_posix()
    if name in {"Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json"}:
        continue
    assert path.read_bytes() == committed(name), name
    checked += 1
assert (package / "Cargo.toml").is_file() and (package / "Cargo.lock").is_file()
assert (package / "Cargo.lock").read_bytes() == committed("Cargo.lock")
print("Archive SHA-256:", hashlib.sha256(pathlib.Path(archive).read_bytes()).hexdigest())
print("VCS commit:", commit, "tracked files checked:", checked)
print("Normalized manifest:", package / "Cargo.toml")
print("Original manifest:", package / "Cargo.toml.orig")
print("Packaged lockfile:", package / "Cargo.lock")
PY
consumer="$witness/consumer"
mkdir -p "$consumer/src" "$consumer/tests"
cp "$package/examples/publishing.rs" "$consumer/src/main.rs"
cp -R "$package/tests/fixtures" "$consumer/tests/fixtures"
cat > "$consumer/Cargo.toml" <<MANIFEST
[package]
name = "chapter-publication-consumer"
version = "0.1.0"
edition = "2024"

[dependencies]
mathscribe = { path = "$package" }
MANIFEST
cd "$consumer"
cargo generate-lockfile --offline
cargo metadata --offline --locked --format-version 1 > "$witness/metadata.json"
python3 - "$witness/metadata.json" "$package" <<'PY'
import json, pathlib, sys
metadata = json.loads(pathlib.Path(sys.argv[1]).read_text())
expected = (pathlib.Path(sys.argv[2]) / "Cargo.toml").resolve()
matches = [p for p in metadata["packages"] if p["name"] == "mathscribe"]
assert len(matches) == 1 and pathlib.Path(matches[0]["manifest_path"]).resolve() == expected
root = next(p for p in metadata["packages"] if p["id"] == metadata["resolve"]["root"])
assert [d["name"] for d in root["dependencies"]] == ["mathscribe"]
print("Resolved package:", expected)
PY
cmp "$package/examples/publishing.rs" "$consumer/src/main.rs"
cargo run --offline --locked -- "$witness/publication.html"
printf 'Package: %s\nConsumer: %s\nHTML: %s\n' "$package" "$consumer" "$witness/publication.html"
```

Open the HTML locally in a browser. Its native MathML, SVG and tables need
no network resources. The complete source table and provenance are expandable.
The chart's narrow view retains the global match and the actual successor
outside its window. The source edit and replay share effective parameters
while retaining their distinct source identities.
