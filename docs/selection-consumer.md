# Run the piano selections from a local package

Run the complete block from a clean mathscribe source root with Rust 1.95,
Python 3 and cached registry dependencies. It builds the local package and
creates an independent Cargo project outside the checkout. The temporary
directory remains available for inspection.

~~~sh
set -eu
source_root=$(pwd -P)
test -z "$(git status --porcelain)"
cargo package --offline --locked
consumer_root=$(mktemp -d /tmp/mathscribe-selection-consumer.XXXXXX)
consumer_root=$(cd "$consumer_root" && pwd -P)
case "$consumer_root/" in
  "$source_root/"*) echo "Consumer is inside source" >&2; exit 1 ;;
esac
case "$source_root/" in
  "$consumer_root/"*) echo "Source is inside consumer" >&2; exit 1 ;;
esac
tar -xzf "$source_root/target/package/mathscribe-0.1.0.crate" -C "$consumer_root"
package_root="$consumer_root/mathscribe-0.1.0"
mkdir -p "$consumer_root/consumer/src" "$consumer_root/consumer/tests/fixtures"
cat > "$consumer_root/consumer/Cargo.toml" <<MANIFEST
[package]
name = "mathscribe-selection-consumer"
version = "0.1.0"
edition = "2024"

[dependencies]
mathscribe = { path = "$package_root" }
serde_json = "=1.0.157"
MANIFEST
cp "$package_root/examples/selection.rs" "$consumer_root/consumer/src/main.rs"
cp "$package_root/tests/fixtures/chapter65-c2.json" "$consumer_root/consumer/tests/fixtures/"
cd "$consumer_root/consumer"
cargo generate-lockfile --offline
cargo metadata --offline --locked --format-version 1 | python3 -c '
import json, pathlib, sys
data = json.load(sys.stdin)
packages = [p for p in data["packages"] if p["name"] == "mathscribe"]
assert len(packages) == 1
package = packages[0]
expected = pathlib.Path(sys.argv[1]).resolve() / "Cargo.toml"
assert package["version"] == "0.1.0"
assert pathlib.Path(package["manifest_path"]).resolve() == expected
assert len(data["workspace_members"]) == 1
root = next(p for p in data["packages"] if p["id"] == data["workspace_members"][0])
assert pathlib.Path(root["manifest_path"]).resolve() == pathlib.Path.cwd() / "Cargo.toml"
assert {d["name"] for d in root["dependencies"]} == {"mathscribe", "serde_json"}
assert next(d for d in root["dependencies"] if d["name"] == "serde_json")["req"] == "=1.0.157"
print("Package:", package["name"], package["version"])
print("Manifest:", package["manifest_path"])
print("Consumer manifest:", root["manifest_path"])
' "$package_root"
printf 'Consumer: %s\nExtracted package: %s\n' "$PWD" "$package_root"
cargo run --offline --locked
~~~

The program evaluates both thresholds over the complete interval domain and
prints the selected worked rows, reductions and repeated-key result. The
supplied names are read from the corresponding original JSON rows by the
host program. The viewport is projected after selection, so it retains the
global first matches and the successor of the last visible anchor. A sensor
example uses the same selection and reduction API. The metadata check verifies
the extracted manifest and the independent consumer's dependencies.
