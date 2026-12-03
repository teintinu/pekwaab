#!/usr/bin/env bash
# Renders beta.yaml: same services as production, beta image, beta hosts and TLS secret.
set -euo pipefail
cd "$(dirname "$0")"

ruby <<'RUBY'
require 'yaml'

def deep_replace(value)
  case value
  when String
    value
      .gsub('/srv/pekwaab/', '/srv/pekwaab-beta/')
      .gsub(/pekwaab-backend:v[0-9]+/, 'pekwaab-backend:beta')
      .gsub('pekwaab-redirect-https', 'pekwaab-beta-redirect-https')
      .gsub('pekwaab-tls', 'pekwaab-beta-tls')
  when Array
    value.map { |item| deep_replace(item) }
  when Hash
    value.transform_values { |item| deep_replace(item) }
  else
    value
  end
end

docs = YAML.load_stream(File.read('app.yaml')).flat_map { |item| item.is_a?(Array) ? item : [item] }
out = docs.map do |doc|
  next doc unless doc.is_a?(Hash)
  doc = deep_replace(doc)
  if doc.dig('metadata', 'namespace') == 'pekwaab'
    doc['metadata']['namespace'] = 'pekwaab-beta'
  end
  kind = doc['kind']
  name = doc.dig('metadata', 'name')
  doc['metadata']['name'] = 'pekwaab-beta' if kind == 'Namespace' || (kind == 'Ingress' && name == 'pekwaab')
  if kind == 'Ingress'
    rules = doc['spec']['rules'].select do |rule|
      ['app.pekwaab.com', 'pekwaab.com'].include?(rule['host'])
    end
    rules.each do |rule|
      rule['host'] = rule['host'] == 'app.pekwaab.com' ? 'beta.app.pekwaab.com' : 'beta.pekwaab.com'
    end
    doc['spec']['rules'] = rules
    doc['spec']['tls'] = [{
      'hosts' => ['beta.app.pekwaab.com', 'beta.pekwaab.com'],
      'secretName' => 'pekwaab-beta-tls'
    }]
  end
  doc
end
File.write('beta.yaml', out.map(&:to_yaml).join)
RUBY
echo "rendered beta.yaml"
