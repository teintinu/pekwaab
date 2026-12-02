#!/usr/bin/env bash
# Fails when Portuguese prose appears outside the localization catalogs and the speech vocabulary.
set -euo pipefail
cd "$(dirname "$0")/.."

PATTERN='\b(não|você|configurações|relatório|usuário|arquivo|tela|carregador|perigo|estrada|viagem|roteiro|baixar|conexão|armazenamento|excluir|apagar)\b'

matches=$(grep -rnIiE "$PATTERN" . \
  --exclude-dir=target --exclude-dir=node_modules --exclude-dir=.git \
  --exclude-dir=build --exclude-dir=.build --exclude-dir=dist \
  --exclude-dir=locales --exclude-dir=i18n \
  --exclude-dir=values-pt --exclude-dir=values-es --exclude-dir=values-fr \
  --exclude-dir=values-de --exclude-dir=values-nl --exclude-dir=values-ru \
  --exclude-dir=values-zh \
  --exclude="*.xcstrings" \
  --exclude="VoiceCommandParser.kt" \
  --exclude="VoiceCommandParserTest.kt" \
  --exclude="README.md" \
  --exclude="check-language.sh" || true)

if [[ -n "$matches" ]]; then
  echo "Portuguese text found outside localization catalogs:" >&2
  echo "$matches" >&2
  exit 1
fi
echo "language check passed"
