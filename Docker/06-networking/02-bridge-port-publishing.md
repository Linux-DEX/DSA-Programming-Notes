---
title: Bridge and port publishing
section: 06-networking
level: Beginner
docker_version: "28.0"
tags: [docker, networking, bridge, ports]
status: draft
---

# Bridge and port publishing

## 1. Summary

A bridge network is a virtual switch on one host. Containers on it get private IPs. To reach a container from outside, publish a port with `-p`. Docker writes a DNAT rule that forwards host traffic to the container IP.

## 2. Why it matters

A container can listen on a port and still be unreachable. The image `EXPOSE` only documents a port. You must publish it. A wrong host binding exposes a service to the wrong network.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`EXPOSE`** | Image metadata only, no host rule. |
| **`-p 8080:80`** | Host port to container port. |
| **`-P`** | Publish every `EXPOSE` port on a random host port. |
| **DNAT** | The `iptables` rule that rewrites the destination. |

## 4. How it works

1. The container gets an IP on the bridge, for example `172.17.0.2`.
2. `-p 8080:80` adds a DNAT rule for host port 8080.
3. Inbound packets go to the container IP and port 80.
4. The container reply is tracked, so no extra rule is needed.
5. `-p 127.0.0.1:8080:80` limits the rule to the loopback address.

> **NOTE:** `-p` and `EXPOSE` do not open a firewall. The host firewall must also allow the port.

## 5. Diagrams

```mermaid
flowchart TD
  U[Client] --> H[Host :8080]
  H --> R[iptables DNAT]
  R --> C[Container :80]
```

The diagram shows the forwarding path.

```mermaid
sequenceDiagram
  participant C as Client
  participant H as Host
  participant K as Container
  C->>H: GET :8080
  H->>K: DNAT to :80
  K-->>C: 200 OK
```

The sequence shows one published request.

## 6. Example

```bash
docker run -d --name web -p 127.0.0.1:8080:80 nginx:1.27
docker port web
docker inspect web --format '{{json .NetworkSettings.Ports}}'
```

## 7. Procedure

1. Do this: run with a published port **(changes the host)**.
   ```bash
   docker run -d --name web -p 8080:80 nginx:1.27
   ```
2. Do this: test from the host.
   ```bash
   curl -I http://127.0.0.1:8080
   ```
3. Do this: test from outside the host. Use the host IP.
4. Do this: show the mappings.
   ```bash
   docker port web
   ```
5. Do this: remove it **(changes the host)**.
   ```bash
   docker rm -f web
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `port is already allocated` | Another process holds the port. | `lsof -i :8080`, then change the port. |
| Connection refused on the host IP | Bound to `127.0.0.1` only. | Publish on `0.0.0.0` if it must be public. |
| Service is public by accident | Default binding is all interfaces. | Bind to `127.0.0.1`. |
| Works on the host, not from outside | Host firewall blocks the port. | Open the port in the firewall. |

## 9. Best practices

1. Bind to `127.0.0.1` unless the service must be public.
2. Use a reverse proxy, not many published ports.
3. Keep one port mapping per service.
4. Check `docker port` after a change.
5. Use `--network host` only when you accept no isolation.

## 10. Related topics

- [Network drivers](01-network-drivers.md)
- [DNS and service discovery](03-dns.md)
- [`docker run` flags](../04-containers/02-run-flags.md)

## 11. Check yourself

1. Does `EXPOSE` publish a port?
2. Which flag publishes all exposed ports?
3. Which binding keeps a port local?

<details>
<summary>Answers</summary>

1. No, it only documents the port.
2. `-P`.
3. `-p 127.0.0.1:8080:80`.

</details>

## 12. Quick reference

```bash
docker run -p 8080:80 IMG
docker run -p 127.0.0.1:8080:80 IMG
docker port c
docker inspect c --format '{{json .NetworkSettings.Ports}}'
sudo iptables -t nat -L DOCKER -n
```
