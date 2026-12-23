#!/usr/bin/env bash
# One teigeodata engine in a consumer on a later 1.x (SR-185).
#
# A patch the adapter's requirement does not admit is left unused without an
# error, and the consumer then holds two engines: teigeodata's store fills
# one and the adapter reads the other. This resolves such a consumer, over a
# copy of the pinned teigeodata renumbered to a later 1.x, and counts the
# engines in its lock. Nothing is compiled, which is why it is a script: the
# task runner builds the whole SDK first.
#
#   xtask/geo-one-engine.sh [ADAPTER_DIR]
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
adapter=$(cd "${1:-$root/adapters/geo-teigeodata/rust}" && pwd)
url=https://github.com/teispace/teigeodata
later=1.999.0

tag=$(sed -n 's/^teigeodata-engine = .*tag = "\([^"]*\)".*/\1/p' "$adapter/Cargo.toml")
[ -n "$tag" ] || { echo "FAIL  no teigeodata-engine tag in $adapter/Cargo.toml"; exit 1; }

work=$(mktemp -d)
trap 'rm -rf "${work:?}"' EXIT
git -c advice.detachedHead=false clone --quiet --depth 1 --branch "$tag" "$url" "$work/teigeodata"

# Every statement of the pinned version, the workspace's and each crate's.
find "$work/teigeodata" -name Cargo.toml -exec \
  perl -pi -e "s/\"\Q${tag#v}\E\"/\"$later\"/g" {} +

mkdir -p "$work/app/src"
echo 'fn main() {}' > "$work/app/src/main.rs"
crates=$work/teigeodata/crates
cat > "$work/app/Cargo.toml" <<EOF
[package]
name = "consumer"
version = "0.0.0"
edition = "2021"

[workspace]

[dependencies]
teistro-geo-teigeodata = { path = "$adapter" }
teigeodata-engine = { path = "$crates/teigeodata-engine" }
teigeodata-sync = { path = "$crates/teigeodata-sync" }

[patch."$url"]
teigeodata-engine = { path = "$crates/teigeodata-engine" }
teigeodata-core = { path = "$crates/teigeodata-core" }
teigeodata-format = { path = "$crates/teigeodata-format" }
EOF
cargo generate-lockfile --quiet --manifest-path "$work/app/Cargo.toml"

# Every teigeodata crate once, and at the later version.
found=$(awk -F'"' '/^name = "teigeodata-/ { n = $2; getline; print n, $2 }' "$work/app/Cargo.lock")
echo "$found"
if ! grep -q '^teigeodata-engine ' <<< "$found" || grep -qv " $later\$" <<< "$found"; then
  echo "FAIL  a consumer on teigeodata $later does not hold that version alone:"
  echo "      the requirements in $adapter/Cargo.toml must admit any later 1.x"
  exit 1
fi
echo "OK    one engine for a consumer on teigeodata $later"
