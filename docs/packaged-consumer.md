# Consume the local package

Run this procedure from the clean mathscribe source root with Rust 1.95 and Python 3. The registry dependencies must already be cached. The consumer and extracted package are created in a temporary directory outside the source checkout.

```sh
set -eu
source_root=$(pwd -P)
cargo package --locked --offline
consumer_root=$(mktemp -d /tmp/mathscribe-consumer.XXXXXX)
consumer_root=$(cd "$consumer_root" && pwd -P)
case "$consumer_root/" in
  "$source_root/"*) echo "Temporary directory is inside source" >&2; exit 1 ;;
esac
tar -xzf "$source_root/target/package/mathscribe-0.1.0.crate" -C "$consumer_root"
package_root="$consumer_root/mathscribe-0.1.0"
mkdir -p "$consumer_root/consumer/src"
cat > "$consumer_root/consumer/Cargo.toml" <<MANIFEST
[package]
name = "mathscribe-consumer"
version = "0.1.0"
edition = "2024"

[dependencies]
mathscribe = { path = "$package_root" }
MANIFEST
cp "$package_root/examples/ratio.rs" "$consumer_root/consumer/src/main.rs"
cd "$consumer_root/consumer"
cargo generate-lockfile --offline
cargo metadata --offline --locked --format-version 1 | python3 -c '
import json, pathlib, sys
data = json.load(sys.stdin)
packages = [p for p in data["packages"] if p["name"] == "mathscribe"]
assert len(packages) == 1
manifest = pathlib.Path(packages[0]["manifest_path"]).resolve()
expected = pathlib.Path(sys.argv[1]).resolve() / "Cargo.toml"
assert manifest == expected, (manifest, expected)
print("Package:", packages[0]["name"], packages[0]["version"])
print("Manifest:", manifest)
' "$package_root"
printf 'Consumer: %s\nExtracted package: %s\n' "$PWD" "$package_root"
cargo run --offline --locked
```

The metadata check must identify the extracted package manifest. The program prints the named frequency interval, 98.95 cents, its reversed −98.95 result, and growth of 3 doublings. Assertions check the original snapshot and stable definitions. The temporary directory is retained for inspection and can be removed after use.
