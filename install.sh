#!/bin/sh
# Pasang biner Discordo dari rilis GitHub terbaru.
#   curl -fsSL https://raw.githubusercontent.com/vmp-00/discordo/main/install.sh | sh
#   sh install.sh discordo-server-linux-x64      # pilih aset sendiri
set -eu

repo=vmp-00/discordo
pattern=${1:-}

if [ -z "$pattern" ]; then
  case "$(uname -s)" in
    Linux) pattern='discordo-server-linux-x64' ;;
    *)
      echo "Belum ada biner desktop untuk $(uname -s). Build dari source: lihat CONTRIBUTING.md." >&2
      exit 1
      ;;
  esac
fi

urls=$(curl -fsSL "https://api.github.com/repos/$repo/releases/latest" |
  grep -o '"browser_download_url": *"[^"]*"' | cut -d'"' -f4)
url=$(printf '%s\n' "$urls" | grep -- "$pattern" | head -1)

if [ -z "$url" ]; then
  echo "Aset '$pattern' tidak ada di rilis terbaru. Yang tersedia:" >&2
  printf '%s\n' "$urls" | sed 's|.*/||' >&2
  exit 1
fi

if [ "${DRY_RUN:-0}" = 1 ]; then
  echo "$url"
  exit 0
fi

bin="$HOME/.local/bin"
mkdir -p "$bin"
name=$(basename "$url")
curl -fsSL "$url" -o "$bin/$name"
chmod +x "$bin/$name"
echo "Terpasang: $bin/$name"

case ":$PATH:" in
  *":$bin:"*) ;;
  *) echo "Tambahkan ke PATH: export PATH=\"\$HOME/.local/bin:\$PATH\"" ;;
esac
