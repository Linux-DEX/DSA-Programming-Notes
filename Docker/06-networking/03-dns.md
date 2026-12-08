---
title: DNS and service discovery
section: 06-networking
level: Intermediate
docker_version: "28.0"
tags: [docker, networking, dns]
status: draft
---

# DNS and service discovery

## 1. Summary

Docker runs an embedded DNS server at `127.0.0.11` for every user-defined network. A container name and a network alias resolve to the container IP. A Compose service name resolves to all its replicas. The default `bridge` network has no such DNS.

## 2. Why it matters

Service names decouple configuration from IPs. A hard-coded IP breaks on every restart. Most "connection refused" faults are DNS faults or a wrong network.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Embedded DNS** | The resolver at `127.0.0.11`. |
| **Network alias** | An extra name in `--network-alias`. |
| **`resolv.conf`** | The container resolver file. |
| **`dns` option** | An external resolver for the container. |

## 4. How it works

1. The daemon gives the container `/etc/resolv.conf` with `nameserver 127.0.0.11`.
2. A query goes to the embedded server.
3. The server looks up names in the container networks.
4. An unknown name goes to the host resolver.
5. Compose adds a network alias for each service.

> **NOTE:** A container on the default `bridge` network can reach another container by IP, not by name.

## 5. Diagrams

```mermaid
flowchart TD
  W[web] --> DNS[127.0.0.11]
  DNS --> D[db IP]
  DNS --> EXT[External DNS]
```

The diagram shows local names before external names.

```mermaid
sequenceDiagram
  participant W as web
  participant R as 127.0.0.11
  W->>R: api.service?
  R-->>W: 172.20.0.4
```

The sequence shows one lookup.

## 6. Example

```bash
docker network create app-net
docker run -d --name db --network app-net --network-alias database postgres:16
docker run --rm --network app-net alpine:3.20 sh -c 'getent hosts db; getent hosts database'
```

## 7. Procedure

1. Do this: read the resolver file.
   ```bash
   docker run --rm alpine:3.20 cat /etc/resolv.conf
   ```
2. Do this: resolve a name from another container.
   ```bash
   docker exec web getent hosts db
   ```
3. Do this: test with a tool that is present.
   ```bash
   docker run --rm --network app-net busybox:1.36 nslookup db
   ```
4. Do this: set an external resolver **(changes the host)**.
   ```bash
   docker run --rm --dns 1.1.1.1 alpine:3.20 nslookup example.com
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `bad address` | Containers are on different networks. | Join one network. |
| Name resolves, port refused | The app listens on loopback only. | Bind to `0.0.0.0` inside the container. |
| Slow lookup | External DNS is unreachable. | Set `--dns` or fix the host resolver. |
| `Temporary failure in name resolution` | No network, or `--network none`. | Attach a network. |

## 9. Best practices

1. Use service names, never IPs.
2. Use one network per application stack.
3. Add aliases for stable names.
4. Keep the app resolver simple. Do not hard-code `8.8.8.8`.
5. Test name resolution before you test the port.

## 10. Related topics

- [Network drivers](01-network-drivers.md)
- [Bridge and port publishing](02-bridge-port-publishing.md)
- [Compose file](../07-compose/01-compose-file.md)

## 11. Check yourself

1. Which address is the embedded DNS server?
2. Does the default bridge network resolve names?
3. Which flag adds another name for a container?

<details>
<summary>Answers</summary>

1. `127.0.0.11`.
2. No.
3. `--network-alias`.

</details>

## 12. Quick reference

```bash
docker exec c cat /etc/resolv.conf
docker exec c getent hosts db
docker run --network-alias api --network app-net IMG
docker run --dns 1.1.1.1 IMG
```
