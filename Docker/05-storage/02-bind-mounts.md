---
title: Bind mounts
section: 05-storage
level: Beginner
docker_version: "28.0"
tags: [docker, storage, bind-mount]
status: draft
---

# Bind mounts

## 1. Summary

A bind mount puts a host file or directory inside the container. The container sees the host path directly. Changes are visible on both sides at once. Use it for source code in development and for host configuration files.

## 2. Why it matters

A bind mount gives fast edit-and-reload cycles. It also lets a container read a host file. A wrong path, a missing file, or a permission mismatch causes most mount faults.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Source path** | The host path. Must exist for `--mount`. |
| **Target path** | The path inside the container. |
| **`ro`** | Read-only mount. |
| **`z`/`Z`** | SELinux label handling. Use `z` on shared hosts. |

## 4. How it works

1. `--mount type=bind,src=/srv/app,dst=/app` checks that the source exists.
2. The daemon adds a bind entry to the container mounts.
3. The kernel exposes the host directory in the container namespace.
4. Writes appear on the host immediately.
5. `-v /srv/app:/app` creates a missing directory as root and can surprise you.

> **NOTE:** Docker Desktop shares selected host paths through a virtual machine. Performance for large file trees is lower than on native Linux.

## 5. Diagrams

```mermaid
flowchart TD
  H[Host path] --> B[Bind mount]
  B --> C[Container path]
  C --> W[Writes]
  W --> H
```

The diagram shows that both sides see the same files.

```mermaid
sequenceDiagram
  participant U as User
  participant D as Daemon
  U->>D: run --mount type=bind
  D->>D: Check source exists
  D-->>U: Mounted
```

The sequence shows the source check.

## 6. Example

```bash
docker run --rm -it \
  --mount type=bind,src="$PWD",dst=/app,readonly \
  -w /app node:22-alpine sh -c 'ls && node -v'
```

## 7. Procedure

1. Do this: create a host directory.
   ```bash
   mkdir -p /tmp/site && echo hi > /tmp/site/index.html
   ```
2. Do this: mount it read-only **(changes the host)**.
   ```bash
   docker run --rm -v /tmp/site:/usr/share/nginx/html:ro -p 8080:80 nginx:1.27
   ```
3. Do this: test it from a second terminal.
   ```bash
   curl -s http://127.0.0.1:8080
   ```
4. Do this: try to write. Expected: `Read-only file system`.
5. Do this: stop the container with `Ctrl+C`.

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `invalid mount config: bind source path does not exist` | `--mount` needs an existing path. | Create the path first. |
| Empty directory in the container | The host path is wrong. | Check `src` and `dst`. |
| `permission denied` | The container user cannot read the files. | Match the UID, or use `:ro` with readable files. |
| Changes do not appear | The editor writes to another path, or the mount is read-only. | Check the mount with `docker inspect`. |

## 9. Best practices

1. Use bind mounts for development, volumes for data.
2. Use `--mount` in scripts for a clear error on a missing path.
3. Mount read-only when the container does not need to write.
4. Keep source paths inside one project directory.
5. Do not bind-mount `/var/run/docker.sock` into an untrusted container.

## 10. Related topics

- [Volumes](01-volumes.md)
- [`docker run` flags](../04-containers/02-run-flags.md)
- [Build context](../02-building/02-build-context-dockerignore.md)

## 11. Check yourself

1. Which side owns the files in a bind mount?
2. Which flag makes the mount read-only?
3. Which form fails when the source is missing?
4. Why is a bind mount slow on Docker Desktop?

<details>
<summary>Answers</summary>

1. The host.
2. `,readonly` in `--mount`, or `:ro` in `-v`.
3. `--mount type=bind`.
4. The files cross the virtual machine boundary.

</details>

## 12. Quick reference

```bash
docker run -v /host:/ctr IMG
docker run --mount type=bind,src=/host,dst=/ctr,readonly IMG
docker inspect c --format '{{json .Mounts}}'
```
