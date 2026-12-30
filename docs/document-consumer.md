# Reproduce documents from the local package

Run the complete block from a clean mathscribe source root with Rust 1.95,
Python 3 and cached registry dependencies. It builds the local package and
creates a separate consumer outside the checkout. The temporary directory
remains available for inspection.

~~~sh
set -eu
source_root=$(pwd -P)
test -z "$(git status --porcelain)"
cargo package --offline --locked
consumer_root=$(mktemp -d /tmp/mathscribe-document-consumer.XXXXXX)
consumer_root=$(cd "$consumer_root" && pwd -P)
case "$consumer_root/" in
  "$source_root/"*) echo "Consumer is inside source" >&2; exit 1 ;;
esac
case "$source_root/" in
  "$consumer_root/"*) echo "Source is inside consumer" >&2; exit 1 ;;
esac
tar -xzf "$source_root/target/package/mathscribe-0.1.0.crate" -C "$consumer_root"
package_root="$consumer_root/mathscribe-0.1.0"
mkdir -p "$consumer_root/consumer/src" "$consumer_root/consumer/tests/fixtures/chapter65"
cat > "$consumer_root/consumer/Cargo.toml" <<MANIFEST
[package]
name = "mathscribe-document-consumer"
version = "0.1.0"
edition = "2024"

[dependencies]
mathscribe = { path = "$package_root" }
serde_json = "=1.0.157"
MANIFEST
cp "$package_root/examples/document_reproduction.rs" "$consumer_root/consumer/src/main.rs"
cp -R "$package_root/tests/fixtures/chapter65/." "$consumer_root/consumer/tests/fixtures/chapter65/"
cp "$package_root/tests/fixtures/ideal.toml" "$package_root/tests/fixtures/population.toml" \
  "$package_root/tests/fixtures/population.json" "$consumer_root/consumer/tests/fixtures/"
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
resolved = next(n for n in data["resolve"]["nodes"] if n["id"] == root["id"])
assert package["id"] in resolved["dependencies"]
print("Package:", package["name"], package["version"])
print("Manifest:", expected)
print("Consumer manifest:", root["manifest_path"])
' "$package_root"
printf 'Consumer: %s\nExtracted package: %s\n' "$PWD" "$package_root"
cargo run --offline --locked
~~~

The program reads the original chapter data, evaluates both authored thresholds
and a captured replay, and prints full values, origins and worked notation.
It checks all 128 ideal intervals against the formula and all 32 physical
intervals within 1e-9 cents. The population example shows the same dependency
and replay mechanism with a changed scale. The host supplies source labels and
reads supplied note names from the actual JSON. The library has no music policy.
