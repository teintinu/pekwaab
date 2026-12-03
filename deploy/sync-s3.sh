#!/usr/bin/env bash
# Mirrors build/release assets to an S3-compatible bucket (MEGA S4, MinIO, R2, ...).
set -euo pipefail

: "${S3_ENDPOINT:?set S3_ENDPOINT}"
: "${S3_REGION:=us-east-1}"
: "${S3_ACCESS_KEY:?set S3_ACCESS_KEY}"
: "${S3_SECRET_KEY:?set S3_SECRET_KEY}"
: "${S3_BUCKET_RELEASES:=pekwaab-releases}"
: "${S3_BUCKET_MAPS:=pekwaab-maps}"

target=${1:-web}
case "$target" in
  web) source=web/dist; bucket=$S3_BUCKET_RELEASES; prefix=web ;;
  apk) source=${2:?apk path}; bucket=$S3_BUCKET_RELEASES; prefix=android ;;
  maps) source=${2:?directory with pmtiles}; bucket=$S3_BUCKET_MAPS; prefix=maps ;;
  *) echo "usage: $0 web|apk <file>|maps <dir>" >&2; exit 2 ;;
esac

if command -v mc >/dev/null 2>&1; then
  mc alias set pekwaab "$S3_ENDPOINT" "$S3_ACCESS_KEY" "$S3_SECRET_KEY" >/dev/null
  mc mirror --overwrite "$source" "pekwaab/$bucket/$prefix"
elif command -v aws >/dev/null 2>&1; then
  AWS_ACCESS_KEY_ID=$S3_ACCESS_KEY AWS_SECRET_ACCESS_KEY=$S3_SECRET_KEY \
  AWS_DEFAULT_REGION=$S3_REGION aws --endpoint-url "$S3_ENDPOINT" s3 sync "$source" "s3://$bucket/$prefix"
else
  echo "install mc or aws cli" >&2; exit 1
fi
