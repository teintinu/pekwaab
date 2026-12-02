#!/bin/sh
# XcodeGen derives `knownRegions` from localized file groups, which a String Catalog does not
# expose. This post-generation step records every language shipped in Localizable.xcstrings so
# Xcode's localization UI and "Export Localizations" see the same set as the catalog.
set -eu

project="${1:-Pekwaab.xcodeproj/project.pbxproj}"
[ -f "$project" ] || {
  echo "set-known-regions: $project not found" >&2
  exit 1
}

tmp="${project}.tmp"
awk '
  /^[[:space:]]*knownRegions = \(/ {
    print "\t\t\tknownRegions = ("
    print "\t\t\t\tBase,"
    print "\t\t\t\ten,"
    print "\t\t\t\tpt,"
    print "\t\t\t\tes,"
    print "\t\t\t\tfr,"
    print "\t\t\t\tde,"
    print "\t\t\t\tnl,"
    print "\t\t\t\tru,"
    print "\t\t\t\tzh-Hans,"
    print "\t\t\t);"
    in_regions = 1
    next
  }
  in_regions && /^[[:space:]]*\);/ { in_regions = 0; next }
  !in_regions { print }
' "$project" > "$tmp"
mv "$tmp" "$project"
