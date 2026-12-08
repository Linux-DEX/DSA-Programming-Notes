---
title: tmpfs and storage drivers
section: 05-storage
level: Intermediate
docker_version: "28.0"
tags: [docker, storage, tmpfs, overlay2]
status: draft
---

# tmpfs and storage drivers

## 1. Summary

A `tmpfs` mount lives in memory and disappears with the container. The storage driver stores image layers and the container writable layer. `overlay2` is the default on Linux.

## 2. Why it matters

A `tmpfs` keeps secrets and scratch files off the disk. The storage driver decides disk use and write speed. A full layer store stops every container start.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`tmpfs`** | A memory-backed mount. |
| **`overlay2`** | The default Linux storage driver. |
| **Snapshot** | The view of the filesystem for one container. |
| **`data-root`** | The directory for images and layers. |

## 4. How it works

1. `--tmpfs /tmp:size=64m` mounts a memory filesystem.
2. The mount counts against the memory limit if one is set.
3. `overlay2` merges read-only layers with one writable layer.
4. A write to an existing file copies it up first.
5. `docker system df` shows the space used by images, containers, and volumes.

> **NOTE:** `devicemapper` and `btrfs` are legacy. Do not change the storage driver without a full image and volume backup.

## 5. Diagrams

```mermaid
flowchart TD
  T[tmpfs] --> RAM[Host memory]
  L[image layers] --> O[overlay2]
  O --> D[Disk]
```

The diagram shows the two storage paths.

```mermaid
sequenceDiagram
  participant C as Container
  participant O as overlay2
  C->>O: Write existing file
  O->>O: Copy up to writable layer
  O-->>C: Write done
```

The sequence shows a copy-up.

## 6. Example

```bash
docker run --rm --tmpfs /tmp:size=64m,mode=1777 alpine:3.20 sh -c 'echo x > /tmp/f && ls -l /tmp/f'
docker info --format '{{.Driver}}'
```

## 7. Procedure

1. Do this: read the storage driver.
   ```bash
   docker info --format '{{.Driver}}'
   ```
2. Do this: check disk use.
   ```bash
   docker system df
   ```
3. Do this: run with a `tmpfs` **(changes the host)**.
   ```bash
   docker run --rm --tmpfs /tmp:size=32m alpine:3.20 df -h /tmp
   ```
4. Do this: compare the host disk before and after.
   ```bash
   df -h /var/lib/docker
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `no space left on device` | The layer store is full. | Prune images and build cache. |
| Data lost after restart | The path was on `tmpfs`. | Use a volume for persistent data. |
| Container hits OOM with `tmpfs` | The memory mount counts against the limit. | Raise the limit or shrink `size`. |
| Slow writes | Many copy-ups in `overlay2`. | Write to a volume, not the layer. |

## 9. Best practices

1. Use `tmpfs` for secrets and scratch data.
2. Set a `size` on every `tmpfs`.
3. Keep `data-root` on a dedicated disk.
4. Monitor the layer store with `docker system df`.
5. Never change the storage driver on a host with live containers.

## 10. Related topics

- [Volumes](01-volumes.md)
- [Docker Engine](../01-architecture/01-docker-engine.md)
- [Cleanup and prune](../08-operations/03-cleanup-prune.md)

## 11. Check yourself

1. Where does `tmpfs` data live?
2. Which driver is the Linux default?
3. What happens on the first write to an image file?

<details>
<summary>Answers</summary>

1. In host memory.
2. `overlay2`.
3. `overlay2` copies the file up into the writable layer.

</details>

## 12. Quick reference

```bash
docker info --format '{{.Driver}}'
docker system df
docker run --tmpfs /tmp:size=64m IMG
docker run --read-only --tmpfs /tmp IMG
```
