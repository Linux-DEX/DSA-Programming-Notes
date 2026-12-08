---
title: Cleanup and prune
section: 08-operations
level: Beginner
docker_version: "28.0"
tags: [docker, operations, prune, disk]
status: draft
---

# Cleanup and prune

## 1. Summary

`docker system prune` removes stopped containers, unused networks, dangling images, and unused build cache. It keeps volumes unless you add `--volumes`. `prune -a` also removes images that no container uses.

## 2. Why it matters

The Docker data directory grows with every build. A full disk stops pulls, builds, and container starts. A prune removes the waste. A wrong prune deletes images and data you still need.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Dangling image** | An image with no tag. |
| **`-a`** | Include all unused images, not only dangling ones. |
| **`--volumes`** | Also remove unused volumes. |
| **`--filter`** | Limit the prune, for example `until=24h`. |

## 4. How it works

1. `docker system df` shows what uses the space.
2. `docker system df -v` shows per object detail.
3. `prune` removes objects that nothing references.
4. A running container protects its image.
5. A named volume is never removed without `--volumes`.

> **NOTE:** `--volumes` deletes database data that no running container uses. Check `docker volume ls` before you add it.

## 5. Diagrams

```mermaid
flowchart TD
  DF[system df] --> P{What is unused}
  P --> I[Images]
  P --> C[Containers]
  P --> V[Volumes]
  P --> B[Build cache]
```

The diagram shows what a prune can remove.

```mermaid
sequenceDiagram
  participant U as User
  participant D as Daemon
  U->>D: system df
  D-->>U: Usage
  U->>D: system prune -a
  D-->>U: Space freed
```

The sequence shows measure then prune.

## 6. Example

```bash
docker system df
docker container prune --filter until=24h
docker image prune -a --filter until=168h
docker builder prune --filter until=48h
docker system prune -a
```

## 7. Procedure

1. Do this: measure the use.
   ```bash
   docker system df
   ```
2. Do this: list the unused volumes.
   ```bash
   docker volume ls -f dangling=true
   ```
3. Do this: remove the stopped containers **(changes the host)**.
   ```bash
   docker container prune
   ```
4. Do this: remove the unused images **(changes the host)**.
   ```bash
   docker image prune -a
   ```
5. Do this: clear the build cache **(changes the host)**.
   ```bash
   docker builder prune
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Space is not freed | Running containers hold the images. | Stop them, then prune. |
| Volume data is gone | `--volumes` was used. | Restore from backup. |
| Build is slow after a prune | The cache was removed. | Build again and keep the cache. |
| Prune removes a needed image | No container referenced it. | Pull it again, or pin it with a tag. |

## 9. Best practices

1. Measure with `system df` first.
2. Prune containers and cache often. Prune images with care.
3. Never add `--volumes` in a script that runs without a check.
4. Use `--filter until=` to keep recent objects.
5. Run the cleanup on a schedule in CI builders.

## 10. Related topics

- [`docker` CLI essentials](01-cli-essentials.md)
- [Volumes](../05-storage/01-volumes.md)
- [`tmpfs` and storage drivers](../05-storage/03-tmpfs-storage-drivers.md)

## 11. Check yourself

1. Which prune keeps volumes by default?
2. Which flag removes unused images as well?
3. Which command shows per-object disk use?

<details>
<summary>Answers</summary>

1. `docker system prune` keeps them unless `--volumes` is given.
2. `-a`.
3. `docker system df -v`.

</details>

## 12. Quick reference

```bash
docker system df
docker system df -v
docker container prune
docker image prune -a
docker volume prune
docker builder prune
```
