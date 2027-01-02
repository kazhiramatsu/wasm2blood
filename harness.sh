#!/bin/sh
# Runs the harness, which is written in Blood: ./harness.sh COMMAND
# Before that, it downloads the version of Blood that harness/blood.txt names, and builds the harness, each only if needed.
set -eu
cd "$(dirname "$0")"
HARNESS_ROOT=$(pwd)
export HARNESS_ROOT

version=$(head -n 1 harness/blood.txt)
if [ "$(cat .tools/blood/version.txt 2>/dev/null)" != "$version" ]; then
  case "$(uname -s) $(uname -m)" in
    "Darwin arm64") platform=macos-arm64 ;;
    "Linux aarch64") platform=linux-arm64 ;;
    "Linux x86_64") platform=linux-x86_64 ;;
    *) echo "error: Blood $version has no build for $(uname -s) on $(uname -m)" >&2; exit 1 ;;
  esac
  echo "downloading Blood $version" >&2
  rm -rf .tools/blood .tools/blood.new
  mkdir -p .tools/bin .tools/home .tools/blood.new
  curl -fsSL --retry 2 -o .tools/blood.tar.gz \
    "https://github.com/anomalyco/blood/releases/download/v$version/blood-$version-$platform.tar.gz"
  sha=$(sed -n "s/  $platform\$//p" harness/blood.txt)
  echo "$sha  .tools/blood.tar.gz" | shasum -a 256 -c - >/dev/null || { echo "error: the archive has another SHA-256" >&2; exit 1; }
  tar xzf .tools/blood.tar.gz -C .tools/blood.new
  # The archive may or may not have a directory at the top.
  mv "$(dirname "$(find .tools/blood.new -maxdepth 2 -name blood -type f | head -n 1)")" .tools/blood
  echo "$version" >.tools/blood/version.txt
  rm -rf .tools/blood.new .tools/blood.tar.gz
  cat <<'EOF' >.tools/bin/blood
#!/bin/sh
dir=$(CDPATH= cd -P "$(dirname "$0")/.." && pwd)
HOME="$dir/home" exec "$dir/blood/blood" "$@"
EOF
  chmod +x .tools/bin/blood
fi

mkdir -p target
(cd harness && ../.tools/bin/blood build --release -o ../target/harness.exe >../target/harness.log 2>&1) || { cat target/harness.log >&2; exit 1; }
exec target/harness.exe "$@"
