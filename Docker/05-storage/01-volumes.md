---
title: Volumes
section: 05-storage
level: Beginner
docker_version: "28.0"
tags: [docker, storage, volumes]
status: draft
---

# Volumes

## 1. Summary

A volume is storage that Docker creates and manages under `/var/lib/docker/volumes`. It survives container removal. Several containers can mount it at the same time. Use a volume for data that must persist: databases, uploads, caches that you want to keep.

## 2. Why it matters

The container writable layer is deleted with the container. A volume keeps the data. A volume also avoids the ownership and performance problems of a bind mount on Docker Desktop.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Named volume** | A volume with a name you choose. |
| **Anonymous volume** | A volume with a random name, from `VOLUME` in the image. |
| **Mount point** | The path inside the container. |
| **Driver** | The volume plugin, usually `local`. |

## 4. How it works

1. `docker volume create data` makes a directory under `/var/lib/docker/volumes`.
2. `-v data:/var/lib/db` mounts it into the container.
3. Docker copies the image content of the mount point into a new empty volume.
4. The volume stays after `docker rm`.
5. `docker volume rm` deletes the data.

> **NOTE:** The copy in step 3 happens only for a new, empty volume. A mounted non-empty volume hides the image content at that path.

## 5. Diagrams

```mermaid
flowchart TD
  V[Volume data] --> M[Mount point]
  M --> C[Container]
  C --> H[Writable layer]
```

The diagram shows the volume outside the container layer.

```mermaid
sequenceDiagram
  participant U as User
  participant D as Daemon
  U->>D: volume create
  U->>D: run with -v data:/db
  D-->>U: Volume mounted
```

The sequence shows volume creation and mount.

## 6. Example

```bash
docker volume create pgdata
docker run -d --name db \
  -e POSTGRES_PASSWORD=REDACTED \
  --mount type=volume,src=pgdata,dst=/var/lib/postgresql/data \
  postgres:16
```

## 7. Procedure

1. Do this: create a volume **(changes the host)**.
   ```bash
   docker volume create data
   ```
2. Do this: start a container with it **(changes the host)**.
   ```bash
   docker run -d --name v1 -v data:/data alpine:3.20 sleep 600
   ```
3. Do this: write a file.
   ```bash
   docker exec v1 sh -c 'echo hello > /data/f'
   ```
4. Do this: remove the container and read the data from a new one.
   ```bash
   docker rm -f v1
   docker run --rm -v data:/data alpine:3.20 cat /data/f
   ```
   Expected: `hello`.
5. Do this: remove the volume **(changes the host)**.
   ```bash
   docker volume rm data
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Data is gone after `rm` | No volume was mounted. | Mount a volume on the data path. |
| `permission denied` | The container user does not own the files. | Set the user, or fix ownership. |
| Volume name is random | The image declares `VOLUME`. | Pass a named volume. |
| Disk is full of volumes | Old anonymous volumes. | `docker volume prune`. |

## 9. Best practices

1. Use named volumes for data.
2. Back up volumes with a helper container or a snapshot.
3. Set an explicit mount point. Do not rely on `VOLUME`.
4. Label volumes with the app name.
5. Prune only after you check the list.

## 10. Related topics

- [Bind mounts](02-bind-mounts.md)
- [`tmpfs` and storage drivers](03-tmpfs-storage-drivers.md)
- [Cleanup and prune](../08-operations/03-cleanup-prune.md)

## 11. Check yourself

1. Where does Docker store volumes?
2. Does a volume survive `docker rm`?
3. When does Docker copy image content into a volume?
4. Which command deletes a volume?

<details>
<summary>Answers</summary>

1. `/var/lib/docker/volumes`.
2. Yes.
3. Only when the volume is new and empty.
4. `docker volume rm`.

</details>

## 12. Quick reference

```bash
docker volume create data
docker volume ls
docker volume inspect data
docker run -v data:/data IMG
docker volume rm data
docker volume prune
```
