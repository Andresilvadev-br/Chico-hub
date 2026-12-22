#!/usr/bin/env bash
# Assina o rascunho deixado pelo GitHub e publica. Uso: tools/publicar.sh <versão> <arquivo da chave>
# A chave fica só na máquina de quem publica; nada dela vai para o repositório nem para a versão.
set -euo pipefail
V=$1; KEY=$(realpath "$2"); REPO=${REPO:-Andresilvadev-br/Chico-hub}; RAIZ=$(cd "$(dirname "$0")/.." && pwd)
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
ID=$(gh api "repos/$REPO/releases?per_page=20" --jq "[.[]|select(.tag_name==\"v$V\" and .draft)][0].id // empty")
[ -n "$ID" ] || { echo "Não há rascunho da versão $V."; exit 1; }
N="CHICO-HUB_${V}_x64-setup.exe"; M="CHICO-HUB_${V}_x64.msi"
for f in "$N" "$M"; do
  A=$(gh api "repos/$REPO/releases/$ID/assets" --jq ".[]|select(.name==\"$f\").id")
  gh api -H "Accept: application/octet-stream" "repos/$REPO/releases/assets/$A" > "$T/$f"
  (cd "$RAIZ/apps/desktop" && TAURI_SIGNING_PRIVATE_KEY_PASSWORD="${SENHA:-}" npx tauri signer sign -f "$KEY" "$T/$f" > /dev/null)
done
python3 - "$T" "$V" "$REPO" "$RAIZ" <<'P'
import json, os, sys, datetime
t, v, repo, raiz = sys.argv[1:]
n, m = f'CHICO-HUB_{v}_x64-setup.exe', f'CHICO-HUB_{v}_x64.msi'
sig = lambda f: open(f'{t}/{f}.sig').read().strip()
url = lambda f: f'https://github.com/{repo}/releases/download/v{v}/{f}'
notas = f'{raiz}/docs/versoes/{v}.md'
par = lambda f: dict(signature=sig(f), url=url(f))
json.dump(dict(version=v, notes=open(notas).read() if os.path.exists(notas) else f'CHICO HUB {v}', pub_date=datetime.datetime.now(datetime.timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ'),
               platforms={'windows-x86_64': par(n), 'windows-x86_64-nsis': par(n), 'windows-x86_64-msi': par(m)}), open(f'{t}/latest.json', 'w'), ensure_ascii=False, indent=1)
P
gh api -X POST -H "Content-Type: application/json" "https://uploads.github.com/repos/$REPO/releases/$ID/assets?name=latest.json" --input "$T/latest.json" --jq .name
gh api -X PATCH "repos/$REPO/releases/$ID" -F draft=false -f make_latest=true --jq .html_url
