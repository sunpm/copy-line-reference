#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
version=${1:-$(sed -n 's/^version = "\(.*\)"/\1/p' openidea/plugin.toml)}
package=build/openidea
mkdir -p "$package" build/distributions
cargo build --manifest-path openidea/Cargo.toml --locked --release --target wasm32-wasip2
cp openidea/target/wasm32-wasip2/release/copy_line_reference.wasm "$package/plugin.wasm"
cp openidea/settings.schema.json src/main/resources/META-INF/{LICENSE,pluginIcon.svg} "$package/"
sed "s/^version = .*/version = \"$version\"/" openidea/plugin.toml > "$package/plugin.toml"
zip -jq "build/distributions/sunpm.copy-line-reference-$version.oiplugin" \
  "$package"/{plugin.toml,plugin.wasm,settings.schema.json,LICENSE,pluginIcon.svg}
