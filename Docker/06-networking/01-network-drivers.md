---
title: Network drivers
section: 06-networking
level: Beginner
docker_version: "28.0"
tags: [docker, networking, bridge, drivers]
status: draft
---

# Network drivers

## 1. Summary

Docker creates a network for each driver you choose. The default is `bridge`. A container can join several networks. You create a network with `docker network create` and attach containers with `--network`.

## 2. Why it matters

Containers on the same user-defined network reach each other by name. Containers on the default bridge network do not. This one difference explains most "the host is not found" faults.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`bridge`** | A private virtual switch on one host. |
| **`host`** | Share the host network stack, no isolation. |
| **`none`** | No network, loopback only. |
| **`overlay`** | A network that spans hosts, for Swarm. |
| **`macvlan`** | Give the container a MAC address on the physical LAN. |

## 4. How it works

1. `docker network create app-net` makes a bridge and a subnet.
2. Each container gets a `veth` pair and an IP on that subnet.
3. Docker runs an embedded DNS server at `127.0.0.11`.
4. A name resolves only if both containers share a user-defined network.
5. Published ports use `iptables` rules on the host.

> **NOTE:** The default `bridge` network has no automatic DNS between containers. Use a user-defined network instead.

## 5. Diagrams

```mermaid
flowchart TD
  H[Host] --> B[bridge app-net]
  B --> C1[web]
  B --> C2[db]
  U[User] --> P[Published port]
  P --> C1
```

The diagram shows two containers on one bridge network.

```mermaid
sequenceDiagram
  participant W as web
  participant D as DNS 127.0.0.11
  W->>D: db?
  D-->>W: 172.18.0.3
  W->>D: connect
```

The sequence shows name resolution on a user-defined network.

## 6. Example

```bash
docker network create app-net
docker run -d --name db --network app-net postgres:16
docker run -d --name web --network app-net -p 8080:80 nginx:1.27
docker exec web getent hosts db
```

## 7. Procedure

1. Do this: list the networks.
   ```bash
   docker network ls
   ```
2. Do this: create a network **(changes the host)**.
   ```bash
   docker network create app-net
   ```
3. Do this: inspect the subnet.
   ```bash
   docker network inspect app-net --format '{{json .IPAM.Config}}'
   ```
4. Do this: attach a container **(changes the host)**.
   ```bash
   docker run -d --name n1 --network app-net alpine:3.20 sleep 600
   ```
5. Do this: remove a network **(changes the host)**.
   ```bash
   docker rm -f n1 && docker network rm app-net
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `Could not resolve host` | Containers are on different networks. | Put both on one user-defined network. |
| `network has active endpoints` | Containers still use it. | Remove or disconnect them first. |
| Port unreachable from outside | No published port. | Add `-p`. |
| Subnet overlaps the LAN | Default pool collision. | Set `--subnet` explicitly. |

## 9. Best practices

1. One user-defined network per application.
2. Do not use the default `bridge` for services.
3. Set an explicit subnet when you peer with a LAN.
4. Use `--internal` for a network with no outside route.
5. Name networks after the app.

## 10. Related topics

- [Bridge and port publishing](02-bridge-port-publishing.md)
- [DNS and service discovery](03-dns.md)
- [Host, none, overlay, macvlan](04-host-none-overlay.md)

## 11. Check yourself

1. Which network gives automatic name resolution?
2. Which driver shares the host network stack?
3. Which address runs the embedded DNS server?

<details>
<summary>Answers</summary>

1. A user-defined network, of any driver.
2. `host`.
3. `127.0.0.11`.

</details>

## 12. Quick reference

```bash
docker network ls
docker network create app-net
docker network inspect app-net
docker run --network app-net IMG
docker network connect app-net c
docker network rm app-net
```
