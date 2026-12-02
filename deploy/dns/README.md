# DNS for pekwaab.com/.org/.net/.info

The four domains are delegated at the registrar to `ns1.hoda5.com` and `ns2.hoda5.com`, which are the
authoritative BIND servers managed by the `teintinu-net` stack:

| Role | Host | Address |
| --- | --- | --- |
| Primary (`type primary`, DNSSEC inline signing) | worker | `187.41.110.244` |
| Secondary (`type secondary`, AXFR with `dns-transfer` key) | control | `187.124.248.88` |

Each zone publishes apex, `www`, `app`, `alpha` and `alpha.app` records for both ingress nodes, so a
single node can be unavailable without losing the site.

## Recreate a zone

On the **primary** (`/etc/bind/zones/db.<zone>`):

```zone
$TTL 300
@ IN SOA ns1.hoda5.com. hostmaster.hoda5.com. ( 2026120201 3600 900 604800 300 )
@ IN NS ns1.hoda5.com.
@ IN NS ns2.hoda5.com.
@ IN A 187.124.248.88
@ IN A 187.41.110.244
www IN A 187.124.248.88
www IN A 187.41.110.244
app IN A 187.124.248.88
app IN A 187.41.110.244
alpha IN A 187.124.248.88
alpha IN A 187.41.110.244
alpha.app IN A 187.124.248.88
alpha.app IN A 187.41.110.244
```

and in `/etc/bind/named.conf.local`:

```bind
zone "<zone>" {
  type primary;
  file "/etc/bind/zones/db.<zone>";
  allow-transfer { key "dns-transfer"; };
  also-notify { 187.124.248.88; };
  notify explicit;
  dnssec-policy default;
  inline-signing yes;
};
```

On the **secondary**:

```bind
zone "<zone>" {
  type secondary;
  primaries { 187.41.110.244 key "dns-transfer"; };
  file "/var/cache/bind/db.<zone>.secondary";
  allow-notify { key "dns-transfer"; };
  notify no;
};
```

Validate and reload with `named-checkzone <zone> <file>`, `named-checkconf`, `rndc reload`.

## TLS

cert-manager uses HTTP-01 through the Traefik ingress. Once the records resolve, the
`pekwaab-tls` and `pekwaab-alpha-tls` certificates become `True`; deleting the Certificate and its
Challenges forces a retry. Public resolution can lag behind the authoritative servers by the old
record TTL, so a resolver cache may show the previous parking IP for up to the old TTL.
