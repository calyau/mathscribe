# Consume ordered calculations from the local package

Run this block from the clean mathscribe source root with Rust 1.95 and Python 3.
The registry dependencies must be cached. It creates a separate temporary
consumer and extracts the package outside the source checkout. The temporary
directory remains available for inspection.

~~~sh
set -eu
source_root=$(pwd -P)
test -z "$(git status --porcelain)"
cargo package --locked --offline
consumer_root=$(mktemp -d /tmp/mathscribe-ordered-consumer.XXXXXX)
consumer_root=$(cd "$consumer_root" && pwd -P)
case "$consumer_root/" in
  "$source_root/"*) echo "Consumer is inside source" >&2; exit 1 ;;
esac
case "$source_root/" in
  "$consumer_root/"*) echo "Source is inside consumer" >&2; exit 1 ;;
esac
tar -xzf "$source_root/target/package/mathscribe-0.1.0.crate" -C "$consumer_root"
package_root="$consumer_root/mathscribe-0.1.0"
mkdir -p "$consumer_root/consumer/src/bin" "$consumer_root/consumer/tests/fixtures"
cat > "$consumer_root/consumer/Cargo.toml" <<MANIFEST
[package]
name = "mathscribe-ordered-consumer"
version = "0.1.0"
edition = "2024"

[dependencies]
mathscribe = { path = "$package_root" }
MANIFEST
cp "$package_root/examples/harmonics.rs" "$consumer_root/consumer/src/main.rs"
cp "$package_root/examples/ordered.rs" "$consumer_root/consumer/src/bin/ordered.rs"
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
assert len(root["dependencies"]) == 1
assert root["dependencies"][0]["name"] == "mathscribe"
assert pathlib.Path(root["manifest_path"]).resolve() == pathlib.Path.cwd() / "Cargo.toml"
print("Package:", package["name"], package["version"])
print("Manifest:", expected)
' "$package_root"
printf 'Consumer: %s\nExtracted package: %s\n' "$PWD" "$package_root"
cargo run --offline --locked --bin mathscribe-ordered-consumer
cargo run --offline --locked --bin ordered
~~~

The harmonic program prints 33 raw/current rows and 32 adjacent intervals.
Every interval is checked against the independent ideal ratio. Coordinate 17
shows the worked 98.95 cents with operands from coordinates 17 and 18.
The unrelated measurement program prints ratios of 1.80 and 1.44 with their
actual operand values and positions.

The source digest identifies the exact input bytes, while the version and
schema labels identify the caller's declared source metadata. The software
version identifies the library evaluating the series. Original positions refer
to the supplied array and ordered positions refer to sorted coordinates.
The metadata check verifies the dependency resolves to the extracted package.
