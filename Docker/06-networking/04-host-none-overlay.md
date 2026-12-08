---
title: Host, none, overlay, macvlan
section: 06-networking
level: Intermediate
docker_version: "28.0"
tags: [docker, networking, host, overlay, macvlan]
status: draft
---

# Host, none, overlay, macvlan

## 1. Summary

Docker has five network drivers beyond the default bridge: `host`, `none`, `overlay`, `macvlan`, and `ipvlan`. Each trades isolation for performance or reach. Choose the smallest driver that meets the need.

## 2. Why it matters

`--network host` removes port isolation and can collide with host services. `overlay` needs Swarm. `macvlan` needs a promiscuous parent interface. A wrong driver gives faults that look like application faults.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`host`** | Share the host network namespace. |
| **`none`** | Loopback only. |
| **`overlay`** | VXLAN network across hosts, Swarm only. |
| **`macvlan`** | Container with a MAC on the physical LAN. |
| **`ipvlan`** | Like `macvlan` but shares the parent MAC. |

## 4. How it works

1. `host` puts the container in the host network namespace. `-p` is ignored.
2. `none` gives only `lo`. You add links by hand.
3. `overlay` encapsulates frames in VXLAN between Swarm nodes.
4. `macvlan` creates a sub-interface with its own MAC.
5. `ipvlan` uses the parent MAC with an L2 or L3 mode.

> **NOTE:** `overlay` requires Swarm mode and a key-value store for some options. Plain Docker without Swarm cannot use it.

## 5. Diagrams

```mermaid
flowchart TD
  C[Container] --> M{Driver}
  M --> H[host]
  M --> N[none]
  M --> O[overlay]
  M --> V[macvlan]
```

The diagram shows the driver choice.

```mermaid
sequenceDiagram
  participant A as Node A
  participant B as Node B
  A->>B: VXLAN packet
  B-->>A: Reply
```

The sequence shows overlay traffic between hosts.

## 6. Example

```bash
docker run --rm --network host nginx:1.27          # Uses host port 80
docker run --rm --network none alpine:3.20 ip a
docker network create -d macvlan \
  --subnet 192.168.1.0/24 --gateway 192.168.1.1 \
  -o parent=eth0 lan-net
```

## 7. Procedure

1. Do this: test `host` networking **(changes the host)**.
   ```bash
   docker run --rm --network host alpine:3.20 ip -4 addr show | head
   ```
   Expected: the host interfaces.
2. Do this: test `none`.
   ```bash
   docker run --rm --network none alpine:3.20 ip a
   ```
   Expected: only `lo`.
3. Do this: create a `macvlan` network **(changes the host)**.
   ```bash
   docker network create -d macvlan --subnet 192.168.1.0/24 --gateway 192.168.1.1 -o parent=eth0 lan-net
   ```
4. Do this: remove it **(changes the host)**.
   ```bash
   docker network rm lan-net
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Port conflict with the host | `--network host` uses host ports. | Change the app port, or use bridge. |
| `overlay` network cannot be created | Swarm is not active. | Run `docker swarm init`, or use bridge. |
| `macvlan` container cannot reach its host | The host NIC does not hairpin. | Add a `macvlan` interface on the host. |
| No DNS with `macvlan` | No embedded DNS on that driver. | Use IPs, or run a DNS service. |

## 9. Best practices

1. Stay on a user-defined bridge unless you need more.
2. Use `host` only for performance-critical, single-instance services.
3. Use `none` for batch jobs that must not reach the network.
4. Test `macvlan` on the target LAN before production.
5. Keep overlay networks inside Swarm.

## 10. Related topics

- [Network drivers](01-network-drivers.md)
- [Swarm and alternatives](../09-ecosystem/03-swarm-alternatives.md)
- [Bridge and port publishing](02-bridge-port-publishing.md)

## 11. Check yourself

1. Which driver ignores `-p`?
2. Which driver needs Swarm?
3. Which driver gives a container a LAN MAC address?

<details>
<summary>Answers</summary>

1. `host`.
2. `overlay`.
3. `macvlan`.

</details>

## 12. Quick reference

```bash
docker run --network host IMG
docker run --network none IMG
docker network create -d overlay --attachable net
docker network create -d macvlan --subnet S --gateway G -o parent=eth0 net
docker network ls --format '{{.Name}} {{.Driver}}'
```
